use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use aquilum_core::Core;
pub use aquilum_core::files::entries::first_free;
use aquilum_core::files::error::FileCommandError;
use aquilum_core::files::gate;
use aquilum_core::history::Source;

pub use aquilum_core::files::names::{rename_target, sanitize_file_name, title_target};

/// Default name for a new note or folder, localized in the active UI language.
pub fn untitled_note() -> String {
    crate::i18n::t("editor.untitled")
}

/// User-facing text for a file command error, localizing the variants that
/// `aquilum-core` formats without access to the interface language.
pub fn error_text(error: &FileCommandError) -> String {
    match error {
        FileCommandError::Conflict { .. } => crate::i18n::t("error.fileConflict"),
        FileCommandError::AlreadyExists { path } => {
            crate::i18n::t_with("error.alreadyExists", &[("path", path)])
        }
        FileCommandError::Io { .. }
        | FileCommandError::InvalidUtf8 { .. }
        | FileCommandError::Task { .. } => error.to_string(),
    }
}

pub(crate) fn numbered(path: &Path, index: usize) -> PathBuf {
    if index == 0 {
        return path.to_path_buf();
    }
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let (stem, extension) = match name.rfind('.') {
        Some(dot) => name.split_at(dot),
        None => (name.as_str(), ""),
    };
    path.with_file_name(format!("{stem} ({index}){extension}"))
}

pub enum Step {
    Moved(PathBuf, PathBuf),
    Made(PathBuf),
    Removed(PathBuf),
    Trashed(PathBuf),
    Replaced(PathBuf, String),
}

#[derive(Clone, Default)]
pub struct Journal(Arc<Mutex<Vec<Vec<Step>>>>, Arc<AtomicU64>);

const KEPT: usize = 50;

impl Journal {
    pub fn record(&self, steps: Vec<Step>) {
        let journal = self.clone();
        crate::disk::run(move || journal.push(steps));
    }

    fn push(&self, steps: Vec<Step>) {
        let mut groups = self.0.lock().expect("журнал отмены");
        if !steps.is_empty() {
            if groups.len() == KEPT {
                groups.remove(0);
            }
            groups.push(steps);
            self.1.fetch_add(1, Ordering::SeqCst);
        }
    }

    pub fn any(&self) -> bool {
        !self.0.lock().expect("журнал отмены").is_empty()
    }

    /// Monotonic counter for completed file operation groups.
    pub fn version(&self) -> u64 {
        self.1.load(Ordering::SeqCst)
    }

    pub fn undo(&self, core: &Arc<Core>, workspace: PathBuf) {
        crate::disk::wait();
        let (journal, core) = (self.clone(), Arc::clone(core));
        crate::disk::run(move || {
            let Some(steps) = journal.0.lock().expect("журнал отмены").pop() else { return };
            for step in steps.iter().rev() {
                if let Err(error) = revert(&core, &workspace, step) {
                    report!("действие с файлами не отменено: {error}");
                }
            }
        });
    }
}

fn revert(core: &Core, workspace: &Path, step: &Step) -> Result<(), FileCommandError> {
    match step {
        Step::Moved(from, to) => gate::rename(core, to, from).map(drop),
        Step::Made(path) if path.is_dir() => gate::remove_folder(core, path),
        Step::Made(path) => gate::trash(core, workspace, path).map(drop),
        Step::Removed(path) => gate::make_folder(core, path),
        Step::Trashed(trashed) => gate::restore(core, workspace, trashed).map(drop),
        Step::Replaced(path, before) => gate::write(core, path, before, None, Source::Me, Some("Replace")).map(drop),
    }
}

fn background(core: &Arc<Core>, journal: Option<&Journal>, targets: Vec<PathBuf>, failure: &'static str, op: impl Fn(&Core, &Path) -> Result<Step, FileCommandError> + Send + 'static) {
    let (core, journal) = (Arc::clone(core), journal.cloned());
    crate::disk::run(move || {
        let steps = targets.iter().filter_map(|target| op(&core, target).inspect_err(|error| report!("{} {failure}: {error}", target.display())).ok()).collect();
        journal.inspect(|journal| journal.push(steps));
    });
}

pub fn duplicate(core: &Core, path: &Path) -> Result<PathBuf, FileCommandError> {
    first_free(|i| numbered(path, i + 1), |copy| gate::copy(core, path, copy))
}

pub fn duplicate_all(core: &Arc<Core>, journal: &Journal, targets: Vec<PathBuf>) {
    background(core, Some(journal), targets, "не продублирован", |core, path| duplicate(core, path).map(Step::Made));
}

pub fn rename(core: &Arc<Core>, journal: &Journal, from: PathBuf, to: PathBuf, failed: impl FnOnce() + Send + 'static) {
    let (core, journal) = (Arc::clone(core), journal.clone());
    crate::disk::run(move || match gate::rename(&core, &from, &to) {
        Ok(_) => journal.push(vec![Step::Moved(from, to)]),
        Err(error) => {
            report!("{} не переименован: {error}", from.display());
            failed();
        }
    });
}

/// Сначала дожидается начатых сохранений: иначе заметка (в том числе фоновая, с диктовкой) допишется по старому пути после переноса.
pub fn move_all(core: &Arc<Core>, journal: &Journal, sources: Vec<PathBuf>, target: PathBuf, made: Option<PathBuf>) {
    crate::disk::wait();
    let (core, journal) = (Arc::clone(core), journal.clone());
    crate::disk::run(move || {
        let moved = sources.iter().filter_map(|source| move_into(&core, source, &target).inspect_err(|error| report!("{} не перенесён: {error}", source.display())).ok());
        journal.push(made.map(Step::Made).into_iter().chain(moved).collect());
    });
}

pub fn dissolve(core: &Arc<Core>, journal: &Journal, folders: Vec<PathBuf>) {
    crate::disk::wait();
    let (core, journal) = (Arc::clone(core), journal.clone());
    crate::disk::run(move || {
        let mut steps = Vec::new();
        for folder in folders {
            let (Some(parent), Ok(entries)) = (folder.parent(), std::fs::read_dir(&folder)) else { continue };
            for source in entries.flatten().map(|entry| entry.path()) {
                match move_into(&core, &source, parent) {
                    Ok(step) => steps.push(step),
                    Err(error) => report!("{} не вынут из папки: {error}", source.display()),
                }
            }
            match gate::remove_folder(&core, &folder) {
                Ok(()) => steps.push(Step::Removed(folder)),
                Err(error) => report!("{} не расформирована: {error}", folder.display()),
            }
        }
        journal.push(steps);
    });
}

fn move_into(core: &Core, source: &Path, target: &Path) -> Result<Step, FileCommandError> {
    let destination = target.join(source.file_name().unwrap_or_default());
    first_free(|i| numbered(&destination, i), |candidate| gate::rename(core, source, candidate)).map(|to| Step::Moved(source.to_path_buf(), to))
}

pub fn create_note(core: &Core, folder: &Path, title: Option<&str>, content: &str) -> Result<PathBuf, FileCommandError> {
    std::fs::create_dir_all(folder)?;
    let sanitized = title.map(sanitize_file_name).filter(|t| !t.is_empty());
    let untitled = untitled_note();
    let base = sanitized.as_deref().unwrap_or(&untitled);
    first_free(|i| folder.join(format!("{}.md", counted(base, i))), |path| gate::create(core, path, &content, Source::Me, None))
}

fn counted(base: &str, index: usize) -> String {
    if index == 0 { base.to_owned() } else { format!("{base} {index}") }
}

pub fn create_folder(parent: &Path, base: &str, first: usize) -> Result<PathBuf, FileCommandError> {
    first_free(
        |i| parent.join(counted(base, i + first)),
        |path| match std::fs::create_dir(path) {
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Err(FileCommandError::AlreadyExists { path: path.to_string_lossy().into_owned() }),
            result => result.map_err(FileCommandError::from),
        },
    )
}

pub fn trash_all(core: &Arc<Core>, journal: Option<&Journal>, workspace: PathBuf, targets: Vec<PathBuf>) {
    background(core, journal, targets, "не удалён", move |core, target| gate::trash(core, &workspace, target).map(Step::Trashed));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_folders_are_numbered_from_the_requested_index() {
        let parent = crate::test_dir::tempdir();
        let made = |base: &str, first| create_folder(parent.path(), base, first).unwrap().file_name().unwrap().to_string_lossy().into_owned();
        assert_eq!([made("База знаний", 1), made("База знаний", 1), made("База знаний", 0)], ["База знаний 1", "База знаний 2", "База знаний"]);
        std::fs::create_dir(parent.path().join("папка 1")).unwrap();
        assert_eq!(made("Папка", 1), if cfg!(any(windows, target_os = "macos")) { "Папка 2" } else { "Папка 1" });
    }

    #[test]
    fn numbered_names() {
        assert_eq!(numbered(Path::new("/база/Заметка.md"), 1), Path::new("/база/Заметка (1).md"));
        assert_eq!(numbered(Path::new("/база/папка"), 2), Path::new("/база/папка (2)"));
        assert_eq!(numbered(Path::new("/база/.скрытый"), 1), Path::new("/база/ (1).скрытый"));
    }

    #[test]
    fn untitled_names_follow_the_interface_language() {
        let _lock = crate::i18n::locked("en");
        assert_eq!(untitled_note(), "Untitled");
        crate::i18n::set_language("ru");
        assert_eq!(untitled_note(), "Без названия");
    }

    #[test]
    fn core_file_errors_follow_the_interface_language() {
        let _lock = crate::i18n::locked("en");
        let conflict = FileCommandError::Conflict {
            expected_hash: "a".into(),
            actual_hash: None,
        };
        let exists = FileCommandError::AlreadyExists {
            path: "Notes/a.md".into(),
        };
        assert_eq!(error_text(&conflict), "the file changed on disk");
        assert_eq!(error_text(&exists), "already exists: Notes/a.md");
        crate::i18n::set_language("ru");
        assert_eq!(error_text(&conflict), "файл изменился на диске");
        assert_eq!(error_text(&exists), "уже существует: Notes/a.md");
    }
}

use crate::files::trash::TRASH_FOLDER;
use crate::history::store::{AQUILUM_FOLDER, HISTORY_FOLDER};
use crate::progress::PROGRESS_FOLDER;
use crate::search::paths::is_visible_entry;
use crate::settings::models::SyncSettings;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};
use walkdir::{DirEntry, WalkDir};

pub use milly_sync::scan::{absolute, key, relative, stat, LocalFile, UNKNOWN};
pub use milly_sync::scope::service;

impl SyncSettings {
    pub fn included(self, relative: &str) -> bool {
        milly_sync::scope::included(self.trash, self.history, relative)
    }

    pub fn fingerprint(self) -> String {
        milly_sync::scope::fingerprint(self.trash, self.history)
    }

    fn areas(self, root: &Path) -> Vec<PathBuf> {
        let trash = self.trash.then(|| root.join(TRASH_FOLDER));
        let history = self.history.then(|| root.join(AQUILUM_FOLDER).join(HISTORY_FOLDER));
        trash.into_iter().chain(history).chain([root.join(AQUILUM_FOLDER).join(PROGRESS_FOLDER)]).collect()
    }
}

pub fn scan(root: &Path, scope: SyncSettings) -> io::Result<Vec<LocalFile>> {
    let mut files = Vec::new();
    walk(root, root, is_visible_entry, |_| true, &mut files)?;
    for area in scope.areas(root).iter().filter(|area| area.is_dir()) {
        walk(root, area, |_| true, |relative| scope.included(relative), &mut files)?;
    }
    Ok(files)
}

fn walk(
    root: &Path,
    from: &Path,
    enter: impl FnMut(&DirEntry) -> bool,
    keep: impl Fn(&str) -> bool,
    files: &mut Vec<LocalFile>,
) -> io::Result<()> {
    for entry in WalkDir::new(from).into_iter().filter_entry(enter) {
        let entry = entry?;
        if entry.file_type().is_file() {
            let relative = relative(root, entry.path());
            if keep(&relative) {
                let mut file = stat(&entry.metadata()?)?;
                file.path = relative;
                files.push(file);
            }
        }
    }
    Ok(())
}

pub fn stamp(path: &Path, modified: u64) -> io::Result<()> {
    if modified == 0 {
        return Ok(());
    }
    fs::File::options().write(true).open(path)?.set_modified(UNIX_EPOCH + Duration::from_millis(modified))
}

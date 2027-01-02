use crate::app_core::Core;
use crate::search::paths::{
    markdown_files, relative_components, relative_slash_path, resolve_inside,
    with_markdown_extension,
};
use crate::search::wiki::target::notes_titled;
use std::path::{Path, PathBuf};

const SIMILAR_LIMIT: usize = 5;

#[derive(Clone)]
pub struct Vault {
    pub root: PathBuf,
    pub visible: bool,
}

impl Vault {
    pub fn active(core: &Core) -> Result<Self, String> {
        core.search
            .active_root()
            .map(|root| Self {
                root,
                visible: true,
            })
            .ok_or_else(|| "База знаний не открыта — выберите её в приложении".to_owned())
    }

    pub fn note(&self, input: &str) -> Result<PathBuf, String> {
        let direct = self.note_path(input)?;
        if direct.is_file() {
            return Ok(direct);
        }
        let mut matches = notes_titled(&self.root, input);
        match matches.len() {
            0 => Err(self.not_found(input)),
            1 => Ok(matches.remove(0)),
            _ => Err(format!(
                "Несколько заметок с таким названием, укажите путь: {}",
                matches
                    .iter()
                    .map(|path| self.relative(path))
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
        }
    }

    fn not_found(&self, input: &str) -> String {
        let similar = self.similar_titles(input);
        if similar.is_empty() {
            return format!("Заметка не найдена: {input}");
        }
        format!(
            "Заметка не найдена: {input}. Похожие: {}",
            similar.join(", ")
        )
    }

    fn similar_titles(&self, input: &str) -> Vec<String> {
        let name = crate::search::paths::title(input.trim()).to_lowercase();
        let words = name
            .split(|symbol: char| !symbol.is_alphanumeric())
            .filter(|word| word.chars().count() >= 3)
            .collect::<Vec<_>>();
        if words.is_empty() {
            return Vec::new();
        }
        let mut scored = self
            .markdown_files()
            .filter_map(|path| {
                let title = crate::search::paths::title(&path).to_lowercase();
                let score = words.iter().filter(|word| title.contains(*word)).count();
                (score > 0).then(|| (score, self.relative(&path)))
            })
            .collect::<Vec<_>>();
        scored.sort_by(|left, right| right.0.cmp(&left.0).then_with(|| left.1.cmp(&right.1)));
        scored
            .into_iter()
            .take(SIMILAR_LIMIT)
            .map(|(_, path)| path)
            .collect()
    }

    pub fn note_path(&self, input: &str) -> Result<PathBuf, String> {
        let path = with_markdown_extension(self.any_path(input)?);
        // The extension names another file, which may be a link to the outside.
        resolve_inside(&self.root, &path)
            .map_err(|_| format!("Путь должен быть внутри базы знаний: {input}"))
    }

    pub fn folder(&self, input: &str) -> Result<PathBuf, String> {
        if input.trim().is_empty() {
            return Ok(self.root.clone());
        }
        self.any_path(input)
    }

    /// Resolve an existing vault file by its path (without appending `.md`).
    pub fn file_path(&self, input: &str) -> Result<PathBuf, String> {
        let path = self.any_path(input)?;
        if path.is_file() {
            Ok(path)
        } else {
            Err(format!("Файл не найден: {}", self.relative(&path)))
        }
    }

    pub fn relative(&self, path: &Path) -> String {
        relative_slash_path(&self.root, path)
    }

    pub fn markdown_files(&self) -> impl Iterator<Item = PathBuf> + '_ {
        markdown_files(&self.root)
    }

    fn any_path(&self, input: &str) -> Result<PathBuf, String> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err("Пустой путь".to_owned());
        }
        if !cfg!(windows) && is_windows_absolute_path(trimmed) {
            return Err(format!("Путь должен быть внутри базы знаний: {input}"));
        }
        if Path::new(trimmed).is_absolute() {
            return resolve_inside(&self.root, Path::new(trimmed))
                .map_err(|_| format!("Путь вне базы знаний: {trimmed}"));
        }
        let relative = relative_components(trimmed)
            .ok_or_else(|| format!("Путь должен быть внутри базы знаний: {input}"))?;
        resolve_inside(&self.root, &relative)
            .map_err(|_| format!("Путь должен быть внутри базы знаний: {input}"))
    }
}

fn is_windows_absolute_path(value: &str) -> bool {
    let bytes = value.as_bytes();
    let has_drive_prefix = bytes.len() >= 3
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && matches!(bytes[2], b'/' | b'\\');
    let has_rooted_separator = value.starts_with('\\');

    has_drive_prefix || has_rooted_separator
}

#[cfg(test)]
mod tests {
    use super::Vault;
    use std::fs;

    fn vault() -> (tempfile::TempDir, Vault) {
        let directory = tempfile::tempdir().unwrap();
        let root = crate::search::paths::canonical_path(directory.path()).join("vault");
        fs::create_dir_all(root.join("Проекты")).unwrap();
        fs::write(root.join("Проекты/Aquilum.md"), "заметка").unwrap();
        fs::write(root.join("Идея.md"), "другая").unwrap();
        (
            directory,
            Vault {
                root,
                visible: true,
            },
        )
    }

    #[test]
    fn resolves_relative_path_with_and_without_extension() {
        let (_guard, vault) = vault();
        assert_eq!(
            vault.relative(&vault.note("Проекты/Aquilum.md").unwrap()),
            "Проекты/Aquilum.md"
        );
        assert_eq!(
            vault.relative(&vault.note("Проекты\\Aquilum").unwrap()),
            "Проекты/Aquilum.md"
        );
    }

    #[test]
    fn resolves_note_by_title() {
        let (_guard, vault) = vault();
        assert_eq!(
            vault.relative(&vault.note("aquilum").unwrap()),
            "Проекты/Aquilum.md"
        );
    }

    #[test]
    fn rejects_paths_that_escape_the_vault() {
        let (_guard, vault) = vault();
        assert!(vault.note_path("../secrets.md").is_err());
        assert!(vault.note_path("Проекты/../../secrets.md").is_err());
        assert!(vault.note_path("C:/Windows/system.ini").is_err());
        assert!(vault.note_path(r"C:\Windows\system.ini").is_err());
        assert!(vault.note_path(r"\\server\share\secrets.md").is_err());
        assert!(vault.note_path(r"\Windows\system.ini").is_err());
        assert!(vault.note_path("/etc/passwd").is_err());
    }

    #[test]
    fn rejects_a_sibling_folder_whose_name_starts_with_the_vault_name() {
        let (_guard, vault) = vault();
        let sibling = vault.root.parent().unwrap().join(format!(
            "{}-private",
            crate::search::paths::title(&vault.root)
        ));
        fs::create_dir_all(&sibling).unwrap();
        fs::write(sibling.join("secrets.md"), "чужое").unwrap();
        assert!(vault
            .note_path(&sibling.join("secrets.md").to_string_lossy())
            .is_err());
    }

    #[test]
    fn a_foreign_vault_keeps_its_own_boundary() {
        let (_guard, vault) = vault();
        let other = tempfile::tempdir().unwrap();
        let foreign = Vault {
            root: crate::search::paths::canonical_path(other.path()),
            visible: false,
        };

        assert!(
            foreign
                .note_path(&vault.root.join("Идея.md").to_string_lossy())
                .is_err(),
            "чужая база не пускает пути из другой базы"
        );
        assert_eq!(foreign.relative(&foreign.root.join("Новая.md")), "Новая.md");
    }

    #[cfg(unix)]
    fn make_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
        std::os::unix::fs::symlink(target, link).is_ok()
    }

    #[cfg(windows)]
    fn make_file_symlink(target: &std::path::Path, link: &std::path::Path) -> bool {
        std::os::windows::fs::symlink_file(target, link).is_ok()
    }

    #[cfg(not(any(unix, windows)))]
    fn make_file_symlink(_target: &std::path::Path, _link: &std::path::Path) -> bool {
        false
    }

    #[test]
    fn rejects_paths_through_symlinks_outside_the_vault() {
        let (directory, vault) = vault();
        let outside = directory.path().join("outside.md");
        fs::write(&outside, "secret").unwrap();
        let escape = vault.root.join("escape.md");
        if !make_file_symlink(&outside, &escape) {
            return;
        }
        let good = vault.root.join("good.md");
        let _ = make_file_symlink(&vault.root.join("Идея.md"), &good);

        assert!(vault.note_path("escape.md").is_err());
        assert!(vault.note("escape.md").is_err());
        assert!(vault.file_path("escape.md").is_err());
        assert!(vault
            .note_path(&escape.to_string_lossy())
            .is_err());
        assert!(vault.note_path("escape").is_err());
        assert!(vault.note("escape").is_err());
        assert!(vault.note_path("good.md").is_ok());
        assert!(vault.note_path("good").is_ok());
        assert!(vault.note_path("new note").is_ok());
    }

    #[test]
    fn reports_missing_and_ambiguous_notes() {
        let (_guard, vault) = vault();
        assert!(vault.note("Нет такой").is_err());
        let similar = vault.note("Идея старая").unwrap_err();
        assert!(similar.contains("Похожие: Идея.md"), "{similar}");

        fs::create_dir_all(vault.root.join("Архив")).unwrap();
        fs::write(vault.root.join("Архив/Aquilum.md"), "копия").unwrap();
        assert!(
            vault.note("Проекты/Aquilum.md").is_ok(),
            "точный путь остаётся однозначным"
        );
        assert!(vault.note("Aquilum").is_err(), "по названию два кандидата");
    }

    #[test]
    fn skips_hidden_folders_such_as_trash() {
        let (_guard, vault) = vault();
        let trash = vault.root.join(crate::files::trash::TRASH_FOLDER);
        fs::create_dir_all(&trash).unwrap();
        fs::write(trash.join("Удалённая.md"), "мусор").unwrap();
        assert!(!vault
            .markdown_files()
            .any(|path| crate::search::paths::title(&path) == "Удалённая"));
    }
}

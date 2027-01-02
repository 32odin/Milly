//! Pure vault sync scope rules: service folders, hidden names and the
//! trash/history inclusion toggles.

use std::ffi::OsStr;
use std::path::{Component, Path};

pub const AQUILUM_FOLDER: &str = ".aquilum";
pub const TRASH_FOLDER: &str = ".trash";
pub const QUANTUM_FOLDER: &str = ".quantum";
pub const HISTORY_FOLDER: &str = "history";
pub const PROGRESS_FOLDER: &str = "progress";

const HIDDEN_NAMES: [&str; 7] = [
    AQUILUM_FOLDER,
    TRASH_FOLDER,
    QUANTUM_FOLDER,
    ".git",
    ".obsidian",
    ".milly",
    ".DS_Store",
];

/// Windows and macOS open `.git` as `.GIT`, and Windows also as `.git.` or
/// `.git `, so every such spelling is hidden on every system.
pub fn is_hidden_name(name: &OsStr) -> bool {
    let bytes = name.as_encoded_bytes();
    let end = bytes
        .iter()
        .rposition(|byte| !matches!(byte, b'.' | b' '))
        .map_or(0, |last| last + 1);
    HIDDEN_NAMES
        .iter()
        .any(|hidden| bytes[..end].eq_ignore_ascii_case(hidden.as_bytes()))
        || bytes.starts_with(b"._")
}

pub fn is_hidden(root: &Path, path: &Path) -> bool {
    path.strip_prefix(root).is_ok_and(|relative| {
        relative
            .components()
            .any(|component| matches!(component, Component::Normal(name) if is_hidden_name(name)))
    })
}

pub fn progress(relative: &str) -> bool {
    let mut parts = relative.split('/');
    matches!(
        (parts.next(), parts.next(), parts.next(), parts.next()),
        (Some(AQUILUM_FOLDER), Some(PROGRESS_FOLDER), Some(name), None) if !name.starts_with('.')
    )
}

pub fn service(relative: &str) -> bool {
    matches!(
        relative.split('/').next(),
        Some(TRASH_FOLDER | AQUILUM_FOLDER)
    )
}

pub fn safe_relative(relative: &str) -> bool {
    !relative.is_empty()
        && !relative.starts_with('/')
        && !relative.contains(['\\', '\0'])
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

pub fn included(trash_enabled: bool, history_enabled: bool, relative: &str) -> bool {
    if !safe_relative(relative) {
        return false;
    }
    let mut parts = relative.split('/').peekable();
    let trash = parts.next_if_eq(&TRASH_FOLDER).is_some();
    let history =
        parts.next_if_eq(&AQUILUM_FOLDER).is_some() && parts.next_if_eq(&HISTORY_FOLDER).is_some();
    (!trash || trash_enabled)
        && (!history || history_enabled)
        && (trash || history || progress(relative) || !hidden_relative(relative))
}

pub fn fingerprint(trash_enabled: bool, history_enabled: bool) -> String {
    format!("trash={trash_enabled};history={history_enabled};progress=true")
}

fn hidden_relative(relative: &str) -> bool {
    relative
        .split('/')
        .any(|part| is_hidden_name(OsStr::new(part)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_escaping_the_vault_are_never_included() {
        for path in ["../escape.md", "notes/../../escape.md", "/etc/passwd", "notes//a.md", "notes\\a.md", ""] {
            assert!(is_hidden(Path::new("vault"), &Path::new(path)) || !included(true, true, path), "{path}");
        }
        assert!(!included(true, true, "../escape.md"));
        assert!(!included(true, true, "notes/../escape.md"));
        assert!(included(true, true, "notes/ok.md"));
    }

    #[test]
    fn service_folders_and_system_names_are_hidden() {
        let root = Path::new("vault");
        for hidden in [
            ".trash/note.md",
            ".aquilum/history/note.md",
            ".quantum/history/note.md",
            ".git/HEAD",
            ".obsidian/app.json",
            ".milly/vault.toml",
            "notes/.git/config",
            ".DS_Store",
            "notes/._note.md",
        ] {
            assert!(is_hidden(root, &root.join(hidden)), "{hidden}");
        }
        for visible in [
            "notes/note.md",
            ".themes/dark.md",
            "notes/.calc.md",
            ".note.md",
        ] {
            assert!(!is_hidden(root, &root.join(visible)), "{visible}");
        }
        for spelling in [".GIT/config", ".Milly/vault.toml", "notes/.Git/HEAD", ".git./config", ".milly /x"] {
            assert!(is_hidden(root, &root.join(spelling)), "{spelling}");
            assert!(!included(true, true, spelling), "{spelling}");
        }
        for other in [".github/a.md", ".gitignore", "git/a.md", "...", " "] {
            assert!(!is_hidden(root, &root.join(other)), "{other}");
        }
        assert!(is_hidden_name(OsStr::new(".aquilum")));
        assert!(!is_hidden_name(OsStr::new("notes")));
    }

    #[test]
    fn inclusion_honours_trash_history_and_progress_rules() {
        assert!(included(true, true, "notes/note.md"));
        assert!(!included(true, true, ".git/config"));
        assert!(included(true, true, ".trash/note.md"));
        assert!(!included(false, true, ".trash/note.md"));
        assert!(!included(false, false, ".aquilum/history/note.md"));
        assert!(included(true, true, ".aquilum/history/note.md"));
        assert!(!included(true, false, ".aquilum/history/note.md"));
        assert!(!included(true, true, ".aquilum/other/note.md"));
        assert!(included(false, false, ".aquilum/progress/abc.json"));
        assert!(!included(false, false, ".aquilum/progress/.hidden.json"));
        assert!(service(".trash/note.md"));
        assert!(service(".aquilum/history/note.md"));
        assert!(!service("notes/note.md"));
        assert_eq!(
            fingerprint(true, false),
            "trash=true;history=false;progress=true"
        );
    }
}

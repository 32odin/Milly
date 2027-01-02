//! Cross-platform file and folder naming helpers for vault entries.

use std::path::{Path, PathBuf};

use crate::paths::{absolute, join};
use crate::search::paths::is_markdown;

/// Normalize a settings folder value into a clean `/`-separated relative path,
/// dropping empty/`.`/`..`/drive-colon segments and falling back when empty.
pub fn normalize_folder(folder: &str, fallback: &str) -> String {
    let segments: Vec<&str> = folder
        .split(['/', '\\'])
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "." && *s != ".." && !s.contains(':'))
        .collect();
    if segments.is_empty() { fallback.to_owned() } else { segments.join("/") }
}

/// Resolve the attachment folder setting; a leading `.` folder lives beside
/// the note when the note is inside the workspace.
pub fn attachments_dir(folder: &str, workspace: &Path, beside: Option<&Path>) -> PathBuf {
    let local = folder.trim().split(['/', '\\']).next() == Some(".");
    let base = beside.filter(|beside| local && beside.starts_with(workspace)).unwrap_or(workspace);
    absolute(base, &normalize_folder(folder, if local { "" } else { "Files" }))
}

/// Parts of a Syncthing conflict copy name, e.g.
/// `Note.sync-conflict-20261227-123456-ABCDEFG.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyncthingConflict {
    pub original: String,
    pub date: String,
    pub time: String,
    pub device: String,
}

/// Parse a Syncthing conflict copy file name. Returns `None` for ordinary
/// names and malformed markers.
pub fn syncthing_conflict(name: &str) -> Option<SyncthingConflict> {
    const MARKER: &str = ".sync-conflict-";
    let at = name.rfind(MARKER)?;
    let base = &name[..at];
    if base.is_empty() {
        return None;
    }
    let rest = &name[at + MARKER.len()..];
    let (suffix, extension) = match rest.rfind('.') {
        Some(dot) if dot > 0 && rest[dot + 1..].chars().all(|c| c.is_ascii_alphanumeric()) => (&rest[..dot], &rest[dot..]),
        _ => (rest, ""),
    };
    let mut parts = suffix.split('-');
    let (date, time, device) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some()
        || date.len() != 8
        || time.len() != 6
        || !date.chars().all(|c| c.is_ascii_digit())
        || !time.chars().all(|c| c.is_ascii_digit())
        || device.is_empty()
        || device.len() > 16
        || !device.chars().all(|c| c.is_ascii_alphanumeric())
    {
        return None;
    }
    Some(SyncthingConflict {
        original: format!("{base}{extension}"),
        date: date.to_owned(),
        time: time.to_owned(),
        device: device.to_owned(),
    })
}

/// Original path for a Syncthing conflict copy, in the same folder.
pub fn syncthing_original(path: &Path) -> Option<PathBuf> {
    let name = path.file_name()?.to_str()?;
    let conflict = syncthing_conflict(name)?;
    Some(path.with_file_name(conflict.original))
}

/// Split a file name into stem and lowercased extension, keeping a fallback
/// extension for names without one.
pub fn split_name(name: &str, fallback_ext: &str) -> (String, String) {
    match name.rfind('.') {
        Some(dot) if dot > 0 => {
            let ext = name[dot + 1..].to_lowercase();
            (name[..dot].to_owned(), if ext.is_empty() { fallback_ext.to_owned() } else { ext })
        }
        _ => (name.to_owned(), fallback_ext.to_owned()),
    }
}

/// Resolve a local attachment reference relative to the workspace; URLs and
/// `data:`/`blob:` links have no local path, and a path to another computer is
/// refused before anything touches it.
pub fn resolve(workspace: Option<&Path>, value: &str) -> Option<PathBuf> {
    let value = value.trim();
    if value.is_empty() || value.starts_with("http") || value.starts_with("data:") || value.starts_with("blob:") {
        return None;
    }
    let value = value.strip_prefix("file:///").or_else(|| value.strip_prefix("file://")).unwrap_or(value);
    if crate::paths::is_network(value) {
        return None;
    }
    let path = Path::new(value);
    if path.is_absolute() {
        return Some(path.to_path_buf());
    }
    Some(join(workspace?, value))
}

/// Replace characters forbidden in file names, collapse whitespace, trim
/// trailing dots/spaces, limit the length and avoid Windows reserved names.
pub fn sanitize_file_name(value: &str) -> String {
    let replaced: String = value
        .chars()
        .map(|c| if r#"<>:"/\|?*"#.contains(c) || u32::from(c) < 0x20 { ' ' } else { c })
        .collect();
    let collapsed = replaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed = collapsed.trim_end_matches(['.', ' ']);
    let limited: String = trimmed.chars().take(120).collect::<String>().trim().to_owned();
    let lower = limited.to_lowercase();
    let reserved = ["con", "prn", "aux", "nul"].contains(&lower.as_str())
        || (lower.chars().count() == 4
            && (lower.starts_with("com") || lower.starts_with("lpt"))
            && lower.chars().last().is_some_and(|c| ('1'..='9').contains(&c)));
    if reserved { format!("{limited} note") } else { limited }
}

/// Target path and display name when renaming `from` to `input`, keeping the
/// existing extension for non-Markdown files.
pub fn title_target(from: &Path, input: &str) -> Option<(PathBuf, String)> {
    if is_markdown(from) {
        return rename_target(from, input);
    }
    let extension = from.extension()?.to_string_lossy().into_owned();
    rename_target(from, &format!("{}.{extension}", sanitize_file_name(input)))
}

/// Target path and name for renaming a note or folder; returns `None` when
/// the sanitized name is empty or unchanged.
pub fn rename_target(from: &Path, input: &str) -> Option<(PathBuf, String)> {
    let note = is_markdown(from);
    let current = if note { from.file_stem() } else { from.file_name() }.map(|n| n.to_string_lossy().into_owned());
    let name = sanitize_file_name(input);
    if name.is_empty() || Some(&name) == current.as_ref() {
        return None;
    }
    let to = from.with_file_name(if note { format!("{name}.md") } else { name.clone() });
    Some((to, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitized_names() {
        assert_eq!(sanitize_file_name("  Новая:  заметка?. "), "Новая заметка");
        assert_eq!(sanitize_file_name("con"), "con note");
        assert_eq!(sanitize_file_name("COM3"), "COM3 note");
        assert_eq!(sanitize_file_name("com0"), "com0");
        assert_eq!(sanitize_file_name("ёё"), "ёё");
        assert_eq!(sanitize_file_name("a\tb"), "a b");
    }

    #[test]
    fn folder_renames_drop_path_separators() {
        let (to, name) = rename_target(Path::new("/база/Проекты"), " Новые/старые: ").unwrap();
        assert_eq!((to, name.as_str()), (PathBuf::from("/база/Новые старые"), "Новые старые"));
        assert_eq!(rename_target(Path::new("/база/Проекты"), " Проекты "), None);
    }

    #[test]
    fn folder_and_names() {
        assert_eq!(normalize_folder(" a / ../b\\c: /", "Files"), "a/b");
        assert_eq!((normalize_folder("", "Files"), normalize_folder(" / ", "")), ("Files".into(), String::new()));
        assert_eq!(split_name("Обложка.PNG", "jpg"), ("Обложка".into(), "png".into()));
        assert_eq!(split_name(".hidden", "jpg"), (".hidden".into(), "jpg".into()));
        let root = Path::new("C:/vault");
        assert_eq!(resolve(Some(root), "Files/a b.png").unwrap(), root.join("Files").join("a b.png"));
        assert_eq!(resolve(Some(root), "pattern:x").unwrap(), root.join("pattern:x"));
        assert!(resolve(Some(root), "https://x").is_none());
    }

    #[test]
    fn syncthing_conflict_names_parse_and_reject_ordinary_names() {
        let conflict = syncthing_conflict("Идея.sync-conflict-20261227-123456-ABCDEFG.md").unwrap();
        assert_eq!(conflict.original, "Идея.md");
        assert_eq!((conflict.date.as_str(), conflict.time.as_str(), conflict.device.as_str()), ("20261227", "123456", "ABCDEFG"));
        let path = Path::new("/vault/Notes/Идея.sync-conflict-20261227-123456-ABCDEFG.md");
        assert_eq!(syncthing_original(path), Some(PathBuf::from("/vault/Notes/Идея.md")));
        let dotted = syncthing_conflict("plan.v2.sync-conflict-20260101-010203-1234abc.txt").unwrap();
        assert_eq!(dotted.original, "plan.v2.txt");
        assert!(syncthing_conflict("Идея.md").is_none());
        assert!(syncthing_conflict("Идея.sync-conflict-2026-123456-ABCDEFG.md").is_none());
        assert!(syncthing_conflict("Идея.sync-conflict-20261227-123456-.md").is_none());
        assert!(syncthing_conflict(".sync-conflict-20261227-123456-ABCDEFG.md").is_none());
        assert_eq!(syncthing_original(Path::new("/vault/Идея.md")), None);
    }

    #[test]
    fn a_folder_starting_with_a_dot_lives_next_to_the_note() {
        let (root, note) = (Path::new("C:/vault"), Path::new("C:/vault/Flet"));
        assert_eq!(attachments_dir("./attachments", root, Some(note)), note.join("attachments"));
        assert_eq!(attachments_dir("./", root, Some(note)), note.join(""));
        assert_eq!(attachments_dir("./attachments", root, None), root.join("attachments"));
        assert_eq!(attachments_dir("./attachments", root, Some(Path::new("D:/elsewhere"))), root.join("attachments"));
        assert_eq!(attachments_dir("attachments", root, Some(note)), root.join("attachments"));
        assert_eq!(attachments_dir(".attachments", root, Some(note)), root.join(".attachments"));
        assert_eq!(attachments_dir("", root, Some(note)), root.join("Files"));
    }
}

//! Cross-platform file and folder naming helpers for vault entries.

use std::path::{Path, PathBuf};

use crate::search::paths::is_markdown;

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
}

use crate::search::paths::{markdown_files, relative_slash_path, strip_markdown_extension};
use std::path::{Path, PathBuf};

pub use milly_content::wiki::{base_part, base_ranges, is_attachment, parts, split, trimmed, Parts, Target};

pub fn target_key(target: &str) -> (String, &'static str) {
    let note = split(target).note.replace('\\', "/");
    let note = strip_markdown_extension(&note);
    (
        note.to_lowercase(),
        if note.contains('/') { "path" } else { "name" },
    )
}

pub fn relative_key(root: &Path, path: &Path) -> String {
    strip_markdown_extension(&relative_slash_path(root, path)).to_lowercase()
}

pub fn title_key(path: &Path) -> String {
    crate::search::paths::title(path).to_lowercase()
}

pub fn notes_titled(root: &Path, title: &str) -> Vec<PathBuf> {
    let key = strip_markdown_extension(title.trim()).to_lowercase();
    if key.is_empty() {
        return Vec::new();
    }
    markdown_files(root).filter(|path| title_key(path) == key).collect()
}

pub fn relative_target(root: &Path, path: &Path, path_style: bool) -> String {
    if !path_style {
        return crate::search::paths::title(path);
    }
    strip_markdown_extension(&relative_slash_path(root, path)).to_owned()
}

pub fn select_candidate(root: &Path, source: &Path, paths: &[String]) -> Option<PathBuf> {
    let borrowed = paths.iter().map(String::as_str).collect::<Vec<_>>();
    pick_candidate(root, source, &borrowed).map(PathBuf::from)
}

pub fn pick_candidate<'a>(
    root: &Path,
    source: &Path,
    paths: &[&'a str],
) -> Option<&'a str> {
    let parent = source.parent();
    paths.iter().copied().min_by(|left, right| {
        candidate_rank(root, parent, left)
            .cmp(&candidate_rank(root, parent, right))
            .then_with(|| left.cmp(right))
    })
}

fn candidate_rank(root: &Path, parent: Option<&Path>, value: &str) -> (bool, usize) {
    let path = Path::new(value);
    (
        path.parent() != parent,
        path.strip_prefix(root).unwrap_or(path).components().count(),
    )
}

#[cfg(test)]
mod tests {
    use super::target_key;

    #[test]
    fn keys_ignore_anchor_label_and_markdown_extension() {
        assert_eq!(target_key("Заметка#Заголовок"), ("заметка".to_owned(), "name"));
        assert_eq!(target_key(r"Папка\Заметка.MD#h|x"), ("папка/заметка".to_owned(), "path"));
        assert_eq!(target_key("#Заголовок"), (String::new(), "name"));
    }
}
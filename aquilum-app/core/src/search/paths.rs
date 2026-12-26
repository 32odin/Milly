use super::error::SearchError;
use std::fs;
use std::path::{Component, Path, PathBuf};
use unicode_normalization::{is_nfc, UnicodeNormalization};
use walkdir::{DirEntry, WalkDir};

pub use milly_sync::scope::{is_hidden, is_hidden_name};

pub fn title(path: impl AsRef<Path>) -> String {
    path.as_ref()
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub fn identity(path: &Path) -> String {
    let mut normalized = slash_path(&normalize_extended_prefix(path.to_path_buf()));
    if !is_nfc(&normalized) {
        normalized = normalized.nfc().collect();
    }
    let trimmed = normalized.trim_end_matches('/');
    if cfg!(any(windows, target_os = "macos")) {
        trimmed.to_lowercase()
    } else {
        trimmed.to_owned()
    }
}

pub fn canonical_workspace(workspace: &str) -> Result<PathBuf, SearchError> {
    let canonical = fs::canonicalize(workspace).map_err(|error| SearchError::InvalidWorkspace {
        message: error.to_string(),
    })?;
    Ok(normalize_extended_prefix(canonical))
}

pub fn same_workspace(root: &Path, workspace: &str) -> bool {
    canonical_workspace(workspace).is_ok_and(|workspace| same_path(root, &workspace))
}

pub fn same_path(left: &Path, right: &Path) -> bool {
    identity(left) == identity(right)
}

pub fn strip_root<'a>(root: &Path, path: &'a Path) -> Option<&'a Path> {
    let mut rest = path.components();
    let inside = root.components().all(|part| {
        rest.next()
            .is_some_and(|other| same_path(Path::new(&part), Path::new(&other)))
    });
    inside.then_some(rest.as_path())
}

pub fn root_of<'a>(roots: &'a [PathBuf], path: &Path) -> Option<&'a PathBuf> {
    roots
        .iter()
        .filter(|root| strip_root(root, path).is_some())
        .max_by_key(|root| root.components().count())
}

pub fn roots_ending_with<'a>(roots: &'a [PathBuf], tail: &str) -> Vec<&'a PathBuf> {
    let wanted = tail
        .split(['/', '\\'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(fold)
        .collect::<Vec<_>>();
    roots
        .iter()
        .filter(|root| {
            let parts = folders(root);
            !wanted.is_empty()
                && parts.len() >= wanted.len()
                && parts[parts.len() - wanted.len()..]
                    .iter()
                    .zip(&wanted)
                    .all(|(part, wanted)| fold(part) == *wanted)
        })
        .collect()
}

pub fn base_name(roots: &[PathBuf], root: &Path) -> Option<String> {
    let parts = folders(root);
    (1..=parts.len())
        .map(|length| parts[parts.len() - length..].join("/"))
        .find(|tail| roots_ending_with(roots, tail).len() == 1)
}

pub fn folders(root: &Path) -> Vec<String> {
    root.components()
        .filter_map(|component| match component {
            Component::Normal(part) => Some(part.to_string_lossy().into_owned()),
            _ => None,
        })
        .collect()
}

fn fold(text: &str) -> String {
    text.nfc().collect::<String>().to_lowercase()
}

pub fn slash_path(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

pub fn relative_slash_path(root: &Path, path: &Path) -> String {
    slash_path(path.strip_prefix(root).unwrap_or(path))
}

pub fn strip_markdown_extension(value: &str) -> &str {
    milly_content::wiki::strip_markdown_extension(value)
}

pub fn inside(root: &Path, path: &str) -> Result<PathBuf, SearchError> {
    let path = canonical_path(Path::new(path));
    match path.starts_with(root) {
        true => Ok(path),
        false => Err(SearchError::invalid_workspace(
            "Document is outside workspace",
        )),
    }
}

pub fn cache_key(root: &Path) -> String {
    crate::files::document::hash_bytes(root.to_string_lossy().as_bytes())
}

pub fn canonical_path(path: &Path) -> PathBuf {
    let resolved =
        fs::canonicalize(path).or_else(|error| match (path.parent(), path.file_name()) {
            (Some(parent), Some(name)) => fs::canonicalize(parent).map(|parent| parent.join(name)),
            _ => Err(error),
        });
    normalize_extended_prefix(resolved.unwrap_or_else(|_| path.to_path_buf()))
}

/// Resolve a relative or absolute path inside `root`, following existing
/// symlinks/junctions only when the final target stays under the canonical
/// root. Missing trailing components are appended to the canonical nearest
/// existing ancestor. A path whose nearest existing component cannot be
/// canonicalized (for example a dangling symlink) is rejected.
pub fn resolve_inside(root: &Path, path: &Path) -> Result<PathBuf, String> {
    let canonical_root = normalize_extended_prefix(
        fs::canonicalize(root)
            .map_err(|error| format!("cannot resolve workspace root: {error}"))?,
    );
    let candidate = if path.is_absolute() {
        if path
            .components()
            .any(|part| matches!(part, Component::ParentDir))
        {
            return Err(format!("path escapes the workspace: {}", path.display()));
        }
        path.to_path_buf()
    } else {
        let mut relative = PathBuf::new();
        for part in path.components() {
            match part {
                Component::Normal(value) => relative.push(value),
                Component::CurDir => {}
                _ => return Err(format!("path escapes the workspace: {}", path.display())),
            }
        }
        if relative.as_os_str().is_empty() {
            return Err("empty path".into());
        }
        canonical_root.join(relative)
    };
    let mut ancestor = candidate.as_path();
    let mut tail: Vec<std::ffi::OsString> = Vec::new();
    loop {
        match fs::canonicalize(ancestor) {
            Ok(found) => {
                let mut resolved = normalize_extended_prefix(found);
                for part in tail.iter().rev() {
                    resolved.push(part);
                }
                if strip_root(&canonical_root, &resolved).is_none() {
                    return Err(format!("path escapes the workspace: {}", path.display()));
                }
                return Ok(resolved);
            }
            Err(_) => {
                if fs::symlink_metadata(ancestor).is_ok() {
                    return Err(format!("cannot resolve path safely: {}", path.display()));
                }
                let Some(name) = ancestor.file_name() else {
                    return Err(format!("cannot resolve path: {}", path.display()));
                };
                tail.push(name.to_os_string());
                let Some(parent) = ancestor.parent() else {
                    return Err(format!("cannot resolve path: {}", path.display()));
                };
                if parent == ancestor {
                    return Err(format!("cannot resolve path: {}", path.display()));
                }
                ancestor = parent;
            }
        }
    }
}

pub fn normalize_extended_prefix(path: PathBuf) -> PathBuf {
    {
        let value = path.to_string_lossy();
        if let Some(path) = value.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{path}"));
        }
        if let Some(path) = value.strip_prefix(r"\\?\") {
            return PathBuf::from(path);
        }
    }
    path
}

pub fn is_visible_entry(entry: &DirEntry) -> bool {
    entry.depth() == 0 || !is_hidden_name(entry.file_name())
}

pub fn markdown_files(root: &Path) -> impl Iterator<Item = PathBuf> {
    WalkDir::new(root)
        .into_iter()
        .filter_entry(is_visible_entry)
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_file() && is_markdown(entry.path()))
        .map(DirEntry::into_path)
}

pub fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extension.eq_ignore_ascii_case("md") || extension.eq_ignore_ascii_case("markdown")
        })
}

pub fn is_note(path: &Path) -> bool {
    is_markdown(path) || is_plain_text(path)
}

pub fn is_plain_text(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("txt"))
}

/// Normalize a relative note path into safe components, rejecting absolute or
/// parent-escaping paths. Returns `None` for empty/invalid input.
pub fn relative_components(input: &str) -> Option<PathBuf> {
    let mut relative = PathBuf::new();
    for component in Path::new(&input.replace('\\', "/")).components() {
        match component {
            Component::Normal(value) => relative.push(value),
            Component::CurDir => {}
            _ => return None,
        }
    }
    (!relative.as_os_str().is_empty()).then_some(relative)
}

/// Append the `.md` extension unless the path already ends with `.md`.
pub fn with_markdown_extension(path: PathBuf) -> PathBuf {
    match path.extension() {
        Some(extension) if extension.eq_ignore_ascii_case("md") => path,
        _ => {
            let mut value = path.into_os_string();
            value.push(".md");
            PathBuf::from(value)
        }
    }
}

#[cfg(test)]
#[path = "paths_tests.rs"]
mod tests;

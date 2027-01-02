use super::attachments::MEDIA_EXTENSIONS;
use super::error::FileCommandError;
use super::models::{FileItem, FileItemType};
use crate::search::paths::is_hidden_name;
use crate::text::collate;
use std::fs;
use std::path::{Path, PathBuf};

const DOCUMENT_EXTENSIONS: &[&str] = &["pdf", "epub", "mobi", "azw3", "azw", "prc", "fb2", "txt"];
/// Vault files rendered by built-in plugins as interactive preview tabs.
const VIEW_EXTENSIONS: &[&str] = &["base", "canvas"];

fn is_attachment(extension: &str) -> bool {
    MEDIA_EXTENSIONS.contains(&extension) || DOCUMENT_EXTENSIONS.contains(&extension)
}

pub fn read_directory_impl(path: &Path) -> Result<Vec<FileItem>, FileCommandError> {
    let mut items = Vec::new();

    for entry in fs::read_dir(path)? {
        let entry = match entry {
            Ok(entry) => entry,
            Err(_) => continue,
        };
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(_) => continue,
        };

        if is_hidden_name(&entry.file_name()) || file_type.is_symlink() {
            continue;
        }

        let id = path.to_string_lossy().into_owned();
        if file_type.is_dir() {
            items.push(FileItem {
                id,
                name,
                item_type: FileItemType::Folder,
            });
            continue;
        }

        if !file_type.is_file() {
            continue;
        }

        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.to_ascii_lowercase());
        let Some(extension) = extension else {
            continue;
        };

        let markdown = crate::search::paths::is_markdown(&path);
        if !markdown && !is_attachment(extension.as_str()) && !VIEW_EXTENSIONS.contains(&extension.as_str()) {
            continue;
        }

        let display_name = if markdown {
            path.file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or(name)
        } else {
            name
        };
        items.push(FileItem {
            id,
            name: display_name,
            item_type: FileItemType::File,
        });
    }

    items.sort_by_cached_key(by_name);

    Ok(items)
}

pub fn by_name(item: &FileItem) -> (bool, collate::Key) {
    (item.item_type == FileItemType::File, collate::key(&item.name))
}

/// Every file visible in the vault tree, recursively: notes, media, documents
/// and plugin-rendered `.base`/`.canvas` files. Hidden folders stay skipped.
pub fn visible_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(items) = read_directory_impl(&dir) else {
            continue;
        };
        for item in items {
            let path = PathBuf::from(item.id);
            match item.item_type {
                FileItemType::Folder => pending.push(path),
                FileItemType::File => files.push(path),
            }
        }
    }
    files
}

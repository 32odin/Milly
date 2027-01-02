use super::error::FileCommandError;
use super::models::{FileItem, FileItemType};
use super::vault::{FileClass, VaultFiles};
use crate::search::paths::is_hidden_name;
use crate::text::collate;
use std::fs;
use std::path::{Path, PathBuf};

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

        let class = FileClass::of(&path);
        if !class.is_visible() {
            continue;
        }

        items.push(FileItem {
            id,
            name: class.display_name(&path),
            item_type: FileItemType::File,
        });
    }

    items.sort_by_cached_key(by_name);

    Ok(items)
}

pub fn by_name(item: &FileItem) -> (bool, collate::Key) {
    (item.item_type == FileItemType::File, collate::key(&item.name))
}

/// Every file visible in the vault tree and Go-to Anything, recursively.
pub fn visible_files(root: &Path) -> Vec<PathBuf> {
    VaultFiles::visible(root)
}

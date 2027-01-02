//! One classification and walk layer for vault files.
//!
//! The file tree, Go-to Anything, attachment index, watcher and search indexer
//! share this module so their format whitelists cannot drift apart.

use std::path::{Path, PathBuf};

use milly_content::media::{self, ViewKind};
use milly_sync::scope::is_hidden_name;
use walkdir::{DirEntry, WalkDir};

use super::models::FileItemType;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileClass {
    Markdown,
    PlainText,
    Media,
    Book,
    Base,
    Canvas,
    Other,
}

impl FileClass {
    pub fn of(path: &Path) -> Self {
        path.file_name()
            .and_then(|name| name.to_str())
            .map_or(Self::Other, Self::of_name)
    }

    fn of_name(name: &str) -> Self {
        if media::has_extension(name, &["md", "markdown"]) {
            return Self::Markdown;
        }
        if media::has_extension(name, &["txt"]) {
            return Self::PlainText;
        }
        if let Some(view) = media::view(name) {
            return match view {
                ViewKind::Base => Self::Base,
                ViewKind::Canvas => Self::Canvas,
            };
        }
        if media::is_media(name) {
            return Self::Media;
        }
        if media::is_book(name) {
            return Self::Book;
        }
        Self::Other
    }

    pub fn is_markdown(self) -> bool {
        self == Self::Markdown
    }

    pub fn is_note(self) -> bool {
        matches!(self, Self::Markdown | Self::PlainText)
    }

    pub fn is_visible(self) -> bool {
        self != Self::Other
    }

    pub fn display_name(self, path: &Path) -> String {
        let name = path
            .file_name()
            .map(|value| value.to_string_lossy().into_owned())
            .unwrap_or_default();
        if self.is_markdown() {
            path.file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or(name)
        } else {
            name
        }
    }
}

/// Vault-level file walks built on [`FileClass`].
pub struct VaultFiles;

impl VaultFiles {
    pub fn classify(path: &Path) -> FileClass {
        FileClass::of(path)
    }

    /// Every file visible in the vault tree, recursively: notes, media,
    /// documents and plugin-rendered `.base`/`.canvas` files. The same list
    /// feeds Go-to Anything. Hidden folders stay skipped.
    pub fn visible(root: &Path) -> Vec<PathBuf> {
        let mut files = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            let Ok(items) = super::workspace::read_directory_impl(&dir) else {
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

    /// Markdown notes indexed for search and wiki links.
    pub fn markdown(root: &Path) -> impl Iterator<Item = PathBuf> + '_ {
        WalkDir::new(root)
            .into_iter()
            .filter_entry(is_visible_entry)
            .filter_map(Result::ok)
            .filter(|entry| {
                entry.file_type().is_file() && Self::classify(entry.path()).is_markdown()
            })
            .map(DirEntry::into_path)
    }
}

pub fn is_visible_entry(entry: &DirEntry) -> bool {
    entry.depth() == 0 || !is_hidden_name(entry.file_name())
}

#[cfg(test)]
mod tests {
    use super::{FileClass, VaultFiles};
    use std::fs;
    use std::path::Path;

    #[test]
    fn file_class_covers_every_visible_vault_format() {
        for (path, class) in [
            ("Note.md", FileClass::Markdown),
            ("Folder/Note.MARKDOWN", FileClass::Markdown),
            ("notes.txt", FileClass::PlainText),
            ("photo.png", FileClass::Media),
            ("vector.SVG", FileClass::Media),
            ("clip.mkv", FileClass::Media),
            ("book.epub", FileClass::Book),
            ("scan.pdf", FileClass::Book),
            ("Projects.base", FileClass::Base),
            ("Board.CANVAS", FileClass::Canvas),
            ("script.rs", FileClass::Other),
            ("Makefile", FileClass::Other),
        ] {
            let class_of = FileClass::of(Path::new(path));
            assert_eq!(class_of, class, "{path}");
            assert_eq!(class_of.is_visible(), class != FileClass::Other, "{path}");
        }
        assert_eq!(
            FileClass::of(Path::new("Folder/Guide.markdown"))
                .display_name(Path::new("Folder/Guide.markdown")),
            "Guide"
        );
        assert_eq!(
            FileClass::of(Path::new("photo.png")).display_name(Path::new("photo.png")),
            "photo.png"
        );
    }

    #[test]
    fn tree_goto_indexer_and_attachments_share_the_visible_set() {
        let directory = tempfile::tempdir().expect("temporary vault");
        let root = directory.path();
        fs::create_dir_all(root.join("Folder")).unwrap();
        fs::create_dir_all(root.join(".milly")).unwrap();
        for name in [
            "Note.md",
            "Folder/Guide.markdown",
            "Cover.png",
            "book.pdf",
            "Projects.base",
            "Board.canvas",
            "notes.txt",
        ] {
            fs::write(root.join(name), "x").unwrap();
        }
        fs::write(root.join("script.rs"), "x").unwrap();
        fs::write(root.join("._alpha.md"), "x").unwrap();
        fs::write(root.join(".milly/secret.md"), "x").unwrap();

        let visible: Vec<String> = VaultFiles::visible(root)
            .iter()
            .map(|path| crate::search::paths::relative_slash_path(root, path))
            .collect();
        for expected in [
            "Note.md",
            "Folder/Guide.markdown",
            "Cover.png",
            "book.pdf",
            "Projects.base",
            "Board.canvas",
            "notes.txt",
        ] {
            assert!(
                visible.iter().any(|path| path == expected),
                "{expected}: {visible:?}"
            );
        }
        for hidden in ["script.rs", "._alpha.md", ".milly/secret.md"] {
            assert!(
                !visible.iter().any(|path| path == hidden),
                "{hidden}: {visible:?}"
            );
        }

        let mut markdown: Vec<String> = VaultFiles::markdown(root)
            .map(|path| crate::search::paths::relative_slash_path(root, &path))
            .collect();
        markdown.sort();
        assert_eq!(markdown, ["Folder/Guide.markdown", "Note.md"]);
        assert_eq!(markdown.len(), 2, "the indexer keeps markdown notes only");

        let resolved = crate::files::attachments::resolve_attachments_impl(
            root,
            root,
            vec![
                "Cover.png".to_owned(),
                "book.pdf".to_owned(),
                "Note.md".to_owned(),
            ],
        );
        assert_eq!(
            resolved,
            [
                Some("Cover.png".to_owned()),
                Some("book.pdf".to_owned()),
                None
            ]
        );
        crate::files::attachments::forget_attachments();
    }
}

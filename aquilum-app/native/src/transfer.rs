//! Transfer a standalone note and the attachments it references into a vault.
//!
//! Milly can open a single `.md` file outside any vault (see `Workspace::SingleFile`).
//! This module implements the "move/copy into a vault" step: it collects the
//! attachments the note references, copies or moves them into `<vault>/attachments`,
//! and rewrites *path-based* image references so they keep resolving inside the
//! vault. Bare names and wiki embeds like `![[image.png]]` are resolved by file
//! name, so they keep working without a rewrite.

use std::path::{Path, PathBuf};

use aquilum_core::search::paths::{canonical_path, strip_root};
use aquilum_core::search::wiki::parser;

/// Folder inside the vault where transferred attachments are collected.
const ATTACHMENTS_DIR: &str = "attachments";

/// How files are brought into the vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferMode {
    /// Move: the originals are removed after the transfer.
    Move,
    /// Copy: the originals stay where they are.
    Copy,
}

/// An attachment referenced by a note, resolved to a file on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Referenced {
    /// The reference exactly as written in the note (`image.png`, `Files/a.png`).
    pub reference: String,
    /// Absolute path of the attachment on disk.
    pub path: PathBuf,
}

/// What a successful transfer produced.
#[derive(Clone, Debug)]
pub struct TransferReport {
    /// Path of the note inside the vault.
    pub note: PathBuf,
    /// Paths of the attachments now inside the vault.
    pub attachments: Vec<PathBuf>,
}

/// Collect the attachments a note references, resolved against `note_folder`.
///
/// The shared parser picks up both wiki embeds (`![[...]]`) and markdown images
/// (`![](...)` without a URL scheme). Only files that actually exist are returned.
pub fn referenced_attachments(source: &str, note_folder: &Path) -> Vec<Referenced> {
    let names = parser::attachments(source);
    let resolved = aquilum_core::files::attachments::resolve_attachments_impl(note_folder, note_folder, names.clone());
    names
        .into_iter()
        .zip(resolved)
        .filter_map(|(reference, relative)| {
            // `relative` is a path inside the note's scope, or `None` if not found.
            let path = note_folder.join(relative?);
            path.is_file().then_some(Referenced { reference, path })
        })
        .collect()
}

/// A free file name inside `folder`: `name`, then `name (1)`, `name (2)`, ...
fn unique(folder: &Path, name: &std::ffi::OsStr) -> PathBuf {
    let candidate = folder.join(name);
    if !candidate.exists() {
        return candidate;
    }
    let name = name.to_string_lossy();
    let (stem, extension) = match name.rfind('.') {
        Some(dot) => name.split_at(dot),
        None => (name.as_ref(), ""),
    };
    (1..)
        .map(|index| folder.join(format!("{stem} ({index}){extension}")))
        .find(|candidate| !candidate.exists())
        .expect("a free name always exists")
}

/// Rewrite a path-based image reference to its new home under `attachments/`.
///
/// `replacement` is the link from the note's folder to the attachment. References
/// that contain a path separator are rewritten; bare names and wiki embeds are
/// left as-is because they resolve by file name inside the vault.
fn rewrite(source: &str, reference: &str, replacement: &str) -> String {
    let path_based = reference.contains('/') || reference.contains('\\');
    if path_based {
        source.replace(reference, replacement)
    } else {
        source.to_owned()
    }
}

/// A `/`-separated path from `from` to `to` (both absolute and sharing a prefix).
fn relative(from: &Path, to: &Path) -> Option<String> {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    if common == 0 {
        return None;
    }
    let mut parts = vec!["..".to_owned(); from.len() - common];
    parts.extend(to[common..].iter().map(|part| part.as_os_str().to_string_lossy().into_owned()));
    Some(parts.join("/"))
}

/// The canonical vault and destination folder; the folder must be inside the vault.
fn destination(vault: &Path, folder: &Path) -> Result<(PathBuf, PathBuf), String> {
    let vault = canonical_path(vault);
    let folder = canonical_path(folder);
    if !vault.is_dir() {
        return Err(format!("{}: not a folder", vault.display()));
    }
    if !folder.is_dir() {
        return Err(format!("{}: not a folder", folder.display()));
    }
    if strip_root(&vault, &folder).is_none() {
        return Err(format!("{}: not inside the vault {}", folder.display(), vault.display()));
    }
    Ok((vault, folder))
}

/// Transfer `note` and the attachments it references into `folder` inside `vault`.
///
/// The note is written into `folder`; its attachments go to `<vault>/attachments`.
/// Path-based references are rewritten relative to `folder`, so they keep resolving.
/// Everything is copied first and the originals are removed last ([`TransferMode::Move`]),
/// so a failure part-way through never leaves the note pointing at missing files.
pub fn transfer_note(note: &Path, vault: &Path, folder: &Path, mode: TransferMode) -> Result<TransferReport, String> {
    let source = std::fs::read_to_string(note).map_err(|error| format!("{}: {error}", note.display()))?;
    let note_folder = note.parent().ok_or_else(|| format!("{}: no parent folder", note.display()))?;
    let attachments = referenced_attachments(&source, note_folder);
    let (vault, folder) = destination(vault, folder)?;

    let attachments_dir = vault.join(ATTACHMENTS_DIR);
    std::fs::create_dir_all(&attachments_dir).map_err(|error| format!("{}: {error}", attachments_dir.display()))?;

    let mut rewritten = source;
    let mut placed = Vec::new();
    for attachment in &attachments {
        let name = attachment.path.file_name().ok_or_else(|| format!("{}: no file name", attachment.path.display()))?;
        let destination = unique(&attachments_dir, name);
        std::fs::copy(&attachment.path, &destination).map_err(|error| format!("{}: {error}", attachment.path.display()))?;
        let link = relative(&folder, &destination).ok_or_else(|| format!("{}: cannot link from {}", destination.display(), folder.display()))?;
        rewritten = rewrite(&rewritten, &attachment.reference, &link);
        placed.push(destination);
    }

    let note_name = note.file_name().ok_or_else(|| format!("{}: no file name", note.display()))?;
    let destination = unique(&folder, note_name);
    aquilum_core::files::document::write_content_atomic(&destination, &rewritten, None)
        .map_err(|error| format!("{}: {error}", destination.display()))?;
    if mode == TransferMode::Move {
        // The note is safe in the vault; a failed cleanup only leaves a duplicate behind.
        if let Err(error) = std::fs::remove_file(note) {
            report!("прежнее расположение не удалено {}: {error}", note.display());
        }
        for attachment in &attachments {
            if let Err(error) = std::fs::remove_file(&attachment.path) {
                report!("прежнее расположение не удалено {}: {error}", attachment.path.display());
            }
        }
    }
    Ok(TransferReport { note: destination, attachments: placed })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_only_attachments_that_exist() {
        let directory = crate::test_dir::tempdir();
        let folder = directory.path();
        std::fs::create_dir(folder.join("Files")).unwrap();
        std::fs::write(folder.join("Files").join("pic.png"), b"x").unwrap();
        std::fs::write(folder.join("clip.mp4"), b"x").unwrap();

        let source = "Text ![[Files/pic.png]] and ![alt](clip.mp4) and ![[missing.png]]";
        let found = referenced_attachments(source, folder);
        let names: Vec<&str> = found.iter().map(|attachment| attachment.reference.as_str()).collect();
        assert!(names.contains(&"Files/pic.png"));
        assert!(names.contains(&"clip.mp4"));
        assert!(!names.contains(&"missing.png"), "missing attachments are skipped");
    }

    #[test]
    fn path_references_are_rewritten_and_bare_names_are_kept() {
        // A path-based reference moves under attachments/; a bare name stays a name.
        let source = "![a](Files/pic.png) and ![[pic.png]]";
        assert_eq!(rewrite(source, "Files/pic.png", "attachments/pic.png"), "![a](attachments/pic.png) and ![[pic.png]]");
        assert_eq!(rewrite(source, "pic.png", "pic.png"), source);
    }

    #[test]
    fn duplicate_names_are_numbered() {
        let directory = crate::test_dir::tempdir();
        std::fs::write(directory.path().join("a.png"), b"x").unwrap();
        assert_eq!(unique(directory.path(), std::ffi::OsStr::new("a.png")), directory.path().join("a (1).png"));
    }

    #[test]
    fn transfer_copies_note_and_attachments() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

        let report = transfer_note(&source_dir.path().join("Note.md"), vault.path(), vault.path(), TransferMode::Copy).unwrap();

        assert!(report.note.is_file(), "note copied into the vault");
        assert_eq!(report.attachments.len(), 1);
        assert!(report.attachments[0].is_file(), "attachment copied into the vault");
        let copied = std::fs::read_to_string(&report.note).unwrap();
        assert_eq!(copied, "See ![p](attachments/pic.png)");
        assert!(source_dir.path().join("Note.md").is_file(), "copy keeps the original");
    }

    #[test]
    fn a_note_in_a_subfolder_links_back_to_the_attachments() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        let sub = vault.path().join("Заметки");
        std::fs::create_dir(&sub).unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

        let report = transfer_note(&source_dir.path().join("Note.md"), vault.path(), &sub, TransferMode::Copy).unwrap();

        assert!(report.note.is_file());
        assert!(aquilum_core::search::paths::same_path(&report.note, &sub.join("Note.md")), "the note keeps its name in the chosen folder");
        assert_eq!(std::fs::read_to_string(&report.note).unwrap(), "See ![p](../attachments/pic.png)");
        assert!(report.attachments[0].ends_with("attachments/pic.png"), "attachments stay in the vault root");
    }

    #[test]
    fn a_folder_outside_the_vault_is_rejected_and_the_source_stays() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        let outside = crate::test_dir::tempdir();
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "text").unwrap();

        let result = transfer_note(&note, vault.path(), outside.path(), TransferMode::Move);

        assert!(result.is_err(), "a folder outside the vault is refused");
        assert!(note.is_file(), "the note is not moved out of its folder");
        assert!(std::fs::read_dir(vault.path()).unwrap().next().is_none(), "the vault is untouched");
    }

    #[test]
    fn transfer_move_removes_the_originals() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

        let report = transfer_note(&source_dir.path().join("Note.md"), vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert!(report.note.is_file());
        assert!(!source_dir.path().join("Note.md").exists(), "the note left its old folder");
        assert!(!source_dir.path().join("Files").join("pic.png").exists(), "the attachment left its old folder");
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_write_to_the_vault_keeps_the_originals() {
        use std::os::unix::fs::PermissionsExt;

        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        let folder = vault.path().join("locked");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        let attachment = source_dir.path().join("Files").join("pic.png");
        let note = source_dir.path().join("Note.md");
        std::fs::write(&attachment, b"px").unwrap();
        std::fs::write(&note, "See ![p](Files/pic.png)").unwrap();
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();

        let result = transfer_note(&note, vault.path(), &folder, TransferMode::Move);

        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        assert!(result.is_err(), "a read-only folder refuses the note");
        assert!(note.is_file(), "the note is still in its old folder");
        assert!(attachment.is_file(), "the attachment was copied, not moved away");
    }
}

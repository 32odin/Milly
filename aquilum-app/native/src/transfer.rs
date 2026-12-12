//! Transfer a standalone note and the attachments it references into a vault.
//!
//! Milly can open a single `.md` file outside any vault (see `Workspace::SingleFile`).
//! This module implements the "move/copy into a vault" step: the shared plan in
//! `aquilum_core::files::transfer` finds the files the note references (body
//! embeds and frontmatter fields) and rewrites path-based links; here the plan is
//! executed on the filesystem. Bare names and wiki embeds like `![[image.png]]`
//! resolve by file name inside the vault, so they keep working without a rewrite.

use std::path::{Path, PathBuf};

use aquilum_core::files::document::write_content_atomic;
use aquilum_core::files::transfer::{self, TransferPlan};

/// How files are brought into the vault.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferMode {
    /// Move: the originals are removed after the transfer.
    Move,
    /// Copy: the originals stay where they are.
    Copy,
}

/// What a successful transfer produced.
#[derive(Clone, Debug)]
pub struct TransferReport {
    /// Path of the note inside the vault.
    pub note: PathBuf,
    /// Paths of the attachments now inside the vault.
    pub attachments: Vec<PathBuf>,
}

/// Transfer `note` and the files it references into `folder` inside `vault`.
///
/// The plan is computed by the shared core module. Everything is copied first and
/// the originals are removed last ([`TransferMode::Move`]), so a failure part-way
/// through never leaves the note pointing at missing files.
pub fn transfer_note(
    note: &Path,
    vault: &Path,
    folder: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    let source =
        std::fs::read_to_string(note).map_err(|error| format!("{}: {error}", note.display()))?;
    let plan = transfer::plan(note, &source, vault, folder)?;
    execute(&plan, note, mode)
}

fn execute(
    plan: &TransferPlan,
    source_note: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    std::fs::create_dir_all(&plan.attachments_dir)
        .map_err(|error| format!("{}: {error}", plan.attachments_dir.display()))?;

    let mut placed = Vec::with_capacity(plan.files.len());
    for file in &plan.files {
        std::fs::copy(&file.from, &file.to)
            .map_err(|error| format!("{}: {error}", file.from.display()))?;
        placed.push(file.to.clone());
    }

    write_content_atomic(&plan.note, &plan.text, None)
        .map_err(|error| format!("{}: {error}", plan.note.display()))?;

    if mode == TransferMode::Move {
        // The note is safe in the vault; a failed cleanup only leaves a duplicate behind.
        if let Err(error) = std::fs::remove_file(source_note) {
            report!(
                "прежнее расположение не удалено {}: {error}",
                source_note.display()
            );
        }
        for file in &plan.files {
            if let Err(error) = std::fs::remove_file(&file.from) {
                report!(
                    "прежнее расположение не удалено {}: {error}",
                    file.from.display()
                );
            }
        }
    }
    Ok(TransferReport {
        note: plan.note.clone(),
        attachments: placed,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transfer_copies_note_and_attachments() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            vault.path(),
            TransferMode::Copy,
        )
        .unwrap();

        assert!(report.note.is_file(), "note copied into the vault");
        assert_eq!(report.attachments.len(), 1);
        assert!(
            report.attachments[0].is_file(),
            "attachment copied into the vault"
        );
        let copied = std::fs::read_to_string(&report.note).unwrap();
        assert_eq!(copied, "See ![p](attachments/pic.png)");
        assert!(
            source_dir.path().join("Note.md").is_file(),
            "copy keeps the original"
        );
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

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            &sub,
            TransferMode::Copy,
        )
        .unwrap();

        assert!(report.note.is_file());
        assert!(
            aquilum_core::search::paths::same_path(&report.note, &sub.join("Note.md")),
            "the note keeps its name in the chosen folder"
        );
        assert_eq!(
            std::fs::read_to_string(&report.note).unwrap(),
            "See ![p](../attachments/pic.png)"
        );
        assert!(
            report.attachments[0].ends_with("attachments/pic.png"),
            "attachments stay in the vault root"
        );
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
        assert!(
            std::fs::read_dir(vault.path()).unwrap().next().is_none(),
            "the vault is untouched"
        );
    }

    #[test]
    fn transfer_move_removes_the_originals() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            vault.path(),
            TransferMode::Move,
        )
        .unwrap();

        assert!(report.note.is_file());
        assert!(
            !source_dir.path().join("Note.md").exists(),
            "the note left its old folder"
        );
        assert!(
            !source_dir.path().join("Files").join("pic.png").exists(),
            "the attachment left its old folder"
        );
    }

    #[test]
    fn a_book_from_the_frontmatter_travels_with_the_note() {
        let source_dir = crate::test_dir::tempdir();
        let vault = crate::test_dir::tempdir();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(
            source_dir.path().join("Files").join("Война и мир.epub"),
            b"book",
        )
        .unwrap();
        let note = source_dir.path().join("Война и мир.md");
        std::fs::write(
            &note,
            "---\nПуть к файлу: Files/Война и мир.epub\n---\nТекст\n",
        )
        .unwrap();

        let report = transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert_eq!(
            report.attachments,
            [vault.path().join("attachments").join("Война и мир.epub")]
        );
        assert_eq!(
            std::fs::read_to_string(&report.note).unwrap(),
            "---\nПуть к файлу: attachments/Война и мир.epub\n---\nТекст\n"
        );
        assert!(
            !source_dir
                .path()
                .join("Files")
                .join("Война и мир.epub")
                .exists(),
            "the book left its old folder"
        );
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
        assert!(
            attachment.is_file(),
            "the attachment was copied, not moved away"
        );
    }
}

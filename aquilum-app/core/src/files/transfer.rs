//! Shared planning for bringing a note (and the files it references) into a vault.
//!
//! Two callers transfer notes: the app's "Move/Copy to vault…" for a loose note
//! opened outside every vault, and the MCP `move_note` tool for a note moving
//! between two vaults. Their execution differs — the app writes files directly,
//! MCP goes through `gate` so the index, history and links follow — but *what
//! counts as a referenced file* and *how a reference becomes a link* must not
//! drift apart. That shared part lives here.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::files::attachments::resolve_attachments_impl;
use crate::search::fields::{FieldKind, note_fields};
use crate::search::paths::{canonical_path, is_note, strip_root};
use crate::search::wiki::parser;

/// Folder inside the vault where transferred attachments are collected.
pub const ATTACHMENTS_DIR: &str = "attachments";

/// A file referenced by a note, resolved to its path on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Referenced {
    /// The reference exactly as written in the note (`image.png`, `Files/a.png`).
    pub reference: String,
    /// Absolute path of the referenced file.
    pub path: PathBuf,
}

/// Files the note embeds in its body: `![[...]]` and local `![](...)`.
///
/// `root` scopes resolution (a vault root or the loose note's folder) and `near`
/// is the note's folder, used to prefer the closest candidate when a bare name
/// matches several files. Only files that exist are returned. The same file may
/// appear once per reference, because every reference has to be rewritten; a
/// caller that only needs the files can de-duplicate them.
pub fn referenced_attachments(root: &Path, near: &Path, source: &str) -> Vec<Referenced> {
    let names = parser::attachments(source);
    let resolved = resolve_attachments_impl(root, near, names.clone());
    names
        .into_iter()
        .zip(resolved)
        .filter_map(|(reference, relative)| {
            let path = relative
                .map(|relative| root.join(relative))
                .filter(|path| path.is_file())
                .or_else(|| {
                    let direct = root.join(&reference);
                    direct.is_file().then_some(direct)
                })?;
            Some(Referenced { reference, path })
        })
        .collect()
}

/// Files named by text frontmatter fields (`Путь к файлу: Files/book.epub`).
///
/// A field pointing at another note is not an attachment and is skipped.
pub fn frontmatter_files(root: &Path, source: &str) -> Vec<Referenced> {
    note_fields(source)
        .into_iter()
        .filter(|field| field.kind == FieldKind::Text)
        .filter_map(|field| {
            let reference = field.text.trim().to_owned();
            if reference.is_empty() {
                return None;
            }
            let path = root.join(&reference);
            (path.is_file() && !is_note(&path)).then_some(Referenced { reference, path })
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

/// A `/`-separated path from `from` to `to` (both absolute and sharing a prefix).
fn relative_link(from: &Path, to: &Path) -> Option<String> {
    let from: Vec<_> = from.components().collect();
    let to: Vec<_> = to.components().collect();
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    if common == 0 {
        return None;
    }
    let mut parts = vec!["..".to_owned(); from.len() - common];
    parts.extend(
        to[common..]
            .iter()
            .map(|part| part.as_os_str().to_string_lossy().into_owned()),
    );
    Some(parts.join("/"))
}

/// Rewrite path-based references to their new home under `attachments/`.
///
/// Bare names and wiki embeds that have no path are left as-is: inside the vault
/// they resolve by file name.
fn rewrite(source: &str, reference: &str, replacement: &str) -> String {
    let path_based = reference.contains('/') || reference.contains('\\');
    if path_based {
        source.replace(reference, replacement)
    } else {
        source.to_owned()
    }
}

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
        return Err(format!(
            "{}: not inside the vault {}",
            folder.display(),
            vault.display()
        ));
    }
    Ok((vault, folder))
}

/// One file to bring into the vault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferFile {
    /// Where the file lives now.
    pub from: PathBuf,
    /// Where it must be copied to.
    pub to: PathBuf,
}

/// Everything needed to transfer a note, computed without touching the disk.
///
/// The caller copies `files`, writes `text` to `note`, and — for a move — removes
/// the originals only after the note is written. Doing it in that order means a
/// failure never leaves the note pointing at files that are gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TransferPlan {
    /// Destination path of the note inside the vault.
    pub note: PathBuf,
    /// The note's text with path-based references rewritten.
    pub text: String,
    /// Referenced files, each mapped to a free name under `attachments_dir`.
    pub files: Vec<TransferFile>,
    /// `<vault>/attachments`; the caller creates it before copying.
    pub attachments_dir: PathBuf,
}

/// Plan a transfer of `note` and the files it references into `folder` in `vault`.
///
/// The note is placed in `folder`; referenced files are collected in
/// `<vault>/attachments`, numbered when a name is taken. The source note's text
/// and its frontmatter are only read, never written.
pub fn plan(
    note: &Path,
    source: &str,
    vault: &Path,
    folder: &Path,
) -> Result<TransferPlan, String> {
    let note_folder = note
        .parent()
        .ok_or_else(|| format!("{}: no parent folder", note.display()))?;
    let (vault, folder) = destination(vault, folder)?;
    let attachments_dir = vault.join(ATTACHMENTS_DIR);

    let found = referenced_attachments(note_folder, note_folder, source)
        .into_iter()
        .chain(frontmatter_files(note_folder, source));

    let mut text = source.to_owned();
    let mut files: Vec<TransferFile> = Vec::new();
    let mut placed: HashMap<PathBuf, PathBuf> = HashMap::new();
    for attachment in found {
        let to = match placed.get(&attachment.path) {
            Some(to) => to.clone(),
            None => {
                let name = attachment
                    .path
                    .file_name()
                    .ok_or_else(|| format!("{}: no file name", attachment.path.display()))?;
                let to = unique(&attachments_dir, name);
                placed.insert(attachment.path.clone(), to.clone());
                files.push(TransferFile {
                    from: attachment.path.clone(),
                    to: to.clone(),
                });
                to
            }
        };
        let link = relative_link(&folder, &to)
            .ok_or_else(|| format!("{}: cannot link from {}", to.display(), folder.display()))?;
        text = rewrite(&text, &attachment.reference, &link);
    }

    let note_name = note
        .file_name()
        .ok_or_else(|| format!("{}: no file name", note.display()))?;
    let note = unique(&folder, note_name);
    Ok(TransferPlan {
        note,
        text,
        files,
        attachments_dir,
    })
}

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
    /// Non-fatal cleanup failures (for example a source file that could not
    /// be removed after a move); the note is already safe in the vault.
    pub warnings: Vec<String>,
}

/// Transfer `note` and the files it references into `folder` inside `vault`.
///
/// The plan is computed by [`plan`]. Everything is copied first and the
/// originals are removed last ([`TransferMode::Move`]), so a failure part-way
/// through never leaves the note pointing at missing files.
pub fn transfer_note(
    note: &Path,
    vault: &Path,
    folder: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    let source =
        std::fs::read_to_string(note).map_err(|error| format!("{}: {error}", note.display()))?;
    let plan = plan(note, &source, vault, folder)?;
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

    crate::files::document::write_content_atomic(&plan.note, &plan.text, None)
        .map_err(|error| format!("{}: {error}", plan.note.display()))?;

    let mut warnings = Vec::new();
    if mode == TransferMode::Move {
        // The note is safe in the vault; a failed cleanup only leaves a duplicate behind.
        if let Err(error) = std::fs::remove_file(source_note) {
            warnings.push(format!(
                "прежнее расположение не удалено {}: {error}",
                source_note.display()
            ));
        }
        for file in &plan.files {
            if let Err(error) = std::fs::remove_file(&file.from) {
                warnings.push(format!(
                    "прежнее расположение не удалено {}: {error}",
                    file.from.display()
                ));
            }
        }
    }
    Ok(TransferReport {
        note: plan.note.clone(),
        attachments: placed,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_only_attachments_that_exist() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path();
        std::fs::create_dir(folder.join("Files")).unwrap();
        std::fs::write(folder.join("Files").join("pic.png"), b"x").unwrap();
        std::fs::write(folder.join("clip.mp4"), b"x").unwrap();

        let source = "Text ![[Files/pic.png]] and ![alt](clip.mp4) and ![[missing.png]]";
        let found = referenced_attachments(folder, folder, source);
        let names: Vec<&str> = found
            .iter()
            .map(|attachment| attachment.reference.as_str())
            .collect();
        assert!(names.contains(&"Files/pic.png"));
        assert!(names.contains(&"clip.mp4"));
        assert!(
            !names.contains(&"missing.png"),
            "missing attachments are skipped"
        );
    }

    #[test]
    fn two_references_to_one_file_get_one_copy_and_both_links_are_rewritten() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"x").unwrap();
        let note = source_dir.path().join("Note.md");

        let plan = plan(
            &note,
            "![[pic.png]] and ![p](Files/pic.png)",
            vault.path(),
            vault.path(),
        )
        .unwrap();

        assert_eq!(plan.files.len(), 1, "the file is copied once");
        assert_eq!(
            plan.text, "![[pic.png]] and ![p](attachments/pic.png)",
            "both references point at the single copy"
        );
    }

    #[test]
    fn a_frontmatter_field_pointing_at_a_file_is_collected_but_a_note_is_not() {
        let directory = tempfile::tempdir().unwrap();
        let folder = directory.path();
        std::fs::create_dir(folder.join("Files")).unwrap();
        std::fs::write(folder.join("Files").join("book.epub"), b"x").unwrap();
        std::fs::write(folder.join("Другая.md"), b"x").unwrap();

        let source = "---\nПуть к файлу: Files/book.epub\nrelated: Другая.md\ncover: https://example.com/a.png\n---\n";
        let found = frontmatter_files(folder, source);

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].reference, "Files/book.epub");
    }

    #[test]
    fn path_references_are_rewritten_and_bare_names_are_kept() {
        let source = "![a](Files/pic.png) and ![[pic.png]]";
        assert_eq!(
            rewrite(source, "Files/pic.png", "attachments/pic.png"),
            "![a](attachments/pic.png) and ![[pic.png]]"
        );
        assert_eq!(rewrite(source, "pic.png", "pic.png"), source);
    }

    #[test]
    fn duplicate_names_are_numbered() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.png"), b"x").unwrap();
        assert_eq!(
            unique(directory.path(), std::ffi::OsStr::new("a.png")),
            directory.path().join("a (1).png")
        );
    }

    #[test]
    fn a_plan_takes_frontmatter_files_too_and_rewrites_their_path() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("book.epub"), b"x").unwrap();
        let note = source_dir.path().join("Книга.md");
        let source = "---\nПуть к файлу: Files/book.epub\n---\nТекст\n";

        let plan = plan(&note, source, vault.path(), vault.path()).unwrap();

        assert_eq!(
            plan.text,
            "---\nПуть к файлу: attachments/book.epub\n---\nТекст\n"
        );
        assert_eq!(plan.files.len(), 1);
        assert_eq!(
            plan.files[0].from,
            source_dir.path().join("Files").join("book.epub")
        );
        assert_eq!(
            plan.files[0].to,
            vault.path().join("attachments").join("book.epub")
        );
    }

    #[test]
    fn transfer_copy_copies_note_and_attachments() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(
            source_dir.path().join("Note.md"),
            "See ![p](Files/pic.png)",
        )
        .unwrap();

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            vault.path(),
            TransferMode::Copy,
        )
        .unwrap();

        assert!(report.note.is_file(), "note copied into the vault");
        assert_eq!(report.attachments.len(), 1);
        assert!(report.attachments[0].is_file());
        assert!(report.warnings.is_empty());
        assert_eq!(
            std::fs::read_to_string(&report.note).unwrap(),
            "See ![p](attachments/pic.png)"
        );
        assert!(source_dir.path().join("Note.md").is_file());
    }

    #[test]
    fn transfer_note_in_subfolder_links_back_to_attachments() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        let sub = vault.path().join("Notes");
        std::fs::create_dir(&sub).unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(
            source_dir.path().join("Note.md"),
            "See ![p](Files/pic.png)",
        )
        .unwrap();

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            &sub,
            TransferMode::Copy,
        )
        .unwrap();

        assert!(crate::search::paths::same_path(
            &report.note,
            &sub.join("Note.md")
        ));
        assert_eq!(
            std::fs::read_to_string(&report.note).unwrap(),
            "See ![p](../attachments/pic.png)"
        );
        assert!(report.attachments[0].ends_with("attachments/pic.png"));
    }

    #[test]
    fn transfer_folder_outside_vault_is_rejected_and_source_stays() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "text").unwrap();

        let result = transfer_note(&note, vault.path(), outside.path(), TransferMode::Move);

        assert!(result.is_err(), "a folder outside the vault is refused");
        assert!(note.is_file());
        assert!(
            std::fs::read_dir(vault.path()).unwrap().next().is_none(),
            "the vault is untouched"
        );
    }

    #[test]
    fn transfer_move_removes_originals() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"px").unwrap();
        std::fs::write(
            source_dir.path().join("Note.md"),
            "See ![p](Files/pic.png)",
        )
        .unwrap();

        let report = transfer_note(
            &source_dir.path().join("Note.md"),
            vault.path(),
            vault.path(),
            TransferMode::Move,
        )
        .unwrap();

        assert!(report.note.is_file());
        assert!(report.warnings.is_empty());
        assert!(!source_dir.path().join("Note.md").exists());
        assert!(!source_dir.path().join("Files").join("pic.png").exists());
    }

    #[test]
    fn transfer_book_from_frontmatter_travels_with_note() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(
            source_dir.path().join("Files").join("book.epub"),
            b"book",
        )
        .unwrap();
        let note = source_dir.path().join("Book.md");
        std::fs::write(
            &note,
            "---\nbook_file: Files/book.epub\n---\nnotes\n",
        )
        .unwrap();

        let report = transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert_eq!(
            report.attachments,
            [vault.path().join("attachments").join("book.epub")]
        );
        assert_eq!(
            std::fs::read_to_string(&report.note).unwrap(),
            "---\nbook_file: attachments/book.epub\n---\nnotes\n"
        );
        assert!(!source_dir.path().join("Files").join("book.epub").exists());
    }

    #[cfg(unix)]
    #[test]
    fn transfer_failed_write_keeps_originals() {
        use std::os::unix::fs::PermissionsExt;

        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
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
        assert!(note.is_file());
        assert!(attachment.is_file());
    }
}

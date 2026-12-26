//! Shared planning for bringing a note (and the files it references) into a vault.
//!
//! Two callers transfer notes: the app's "Move/Copy to vault…" for a loose note
//! opened outside every vault, and the MCP `move_note` tool for a note moving
//! between two vaults. Their execution differs — the app writes files directly,
//! MCP goes through `gate` so the index, history and links follow — but *what
//! counts as a referenced file* and *how a reference becomes a link* must not
//! drift apart. That shared part lives here.

use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};

use crate::files::attachments::resolve_attachments_impl;
use crate::frontmatter::{BOOK_COVER, BOOK_FILE, PAGE_COVER};
use crate::search::analyzer::frontmatter::bounds;
use crate::search::paths::{
    canonical_path, is_note, is_visible_entry, resolve_inside, same_path, strip_root,
};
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

fn is_explicit_file_field(key: &str) -> bool {
    [BOOK_FILE, BOOK_COVER, PAGE_COVER]
        .iter()
        .any(|known| crate::frontmatter::is_key(key, known))
}

/// Resolve a reference inside the canonical note folder. Missing files are
/// skipped; an existing path that escapes the folder (via `..`, an absolute
/// path or a symlink) is rejected instead of moving or copying foreign files.
fn check_attachment(
    root: &Path,
    candidate: &Path,
    reference: &str,
) -> Result<Option<PathBuf>, String> {
    match resolve_inside(root, candidate) {
        Ok(path) if path.is_file() && !is_note(&path) => Ok(Some(path)),
        Ok(_) => Ok(None),
        Err(error) => {
            if candidate.symlink_metadata().is_ok() {
                Err(format!("вложение вне папки заметки: {reference} ({error})"))
            } else {
                Ok(None)
            }
        }
    }
}

fn resolve_attachment(root: &Path, reference: &str) -> Result<Option<PathBuf>, String> {
    let reference = reference.trim();
    if reference.is_empty() {
        return Ok(None);
    }
    check_attachment(root, &root.join(reference), reference)
}

fn body_attachments(
    root: &Path,
    near: &Path,
    source: &str,
) -> Result<Vec<(String, PathBuf, Range<usize>)>, String> {
    let refs = parser::attachment_refs(source);
    if refs.is_empty() {
        return Ok(Vec::new());
    }
    let names = refs.iter().map(|found| found.reference.clone()).collect();
    let resolved = resolve_attachments_impl(root, near, names);
    let mut found = Vec::new();
    for (reference, relative) in refs.into_iter().zip(resolved) {
        let candidate = relative
            .map(|relative| root.join(relative))
            .unwrap_or_else(|| root.join(&reference.reference));
        let Some(path) = check_attachment(root, &candidate, &reference.reference)? else {
            continue;
        };
        found.push((reference.reference, path, reference.range));
    }
    Ok(found)
}

fn frontmatter_attachments(
    root: &Path,
    source: &str,
) -> Result<Vec<(String, PathBuf, Range<usize>)>, String> {
    let Some(block) = bounds(source) else {
        return Ok(Vec::new());
    };
    let mut found = Vec::new();
    let mut at = block.yaml.start;
    for line in source[block.yaml].split_inclusive('\n') {
        let start = at;
        at += line.len();
        if line.starts_with([' ', '\t']) {
            continue;
        }
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        let Some(colon) = content.find(':') else {
            continue;
        };
        let raw_key = content[..colon].trim();
        let key = raw_key
            .strip_prefix('"')
            .and_then(|key| key.strip_suffix('"'))
            .or_else(|| {
                raw_key
                    .strip_prefix('\'')
                    .and_then(|key| key.strip_suffix('\''))
            })
            .unwrap_or(raw_key);
        if !is_explicit_file_field(key) {
            continue;
        }
        let rest = &content[colon + 1..];
        let trimmed = rest.trim();
        if trimmed.is_empty() {
            continue;
        }
        let lead = rest.len() - rest.trim_start().len();
        let quoted = trimmed.len() >= 2
            && matches!(trimmed.as_bytes()[0], b'"' | b'\'')
            && trimmed.as_bytes().last() == Some(&trimmed.as_bytes()[0]);
        let (inner_start, inner_end) = if quoted {
            (colon + 1 + lead + 1, colon + 1 + lead + trimmed.len() - 1)
        } else {
            (colon + 1 + lead, colon + 1 + lead + trimmed.len())
        };
        let range = start + inner_start..start + inner_end;
        let reference = source[range.clone()].trim().to_owned();
        if reference.is_empty() {
            continue;
        }
        if let Some(path) = resolve_attachment(root, &reference)? {
            found.push((reference, path, range));
        }
    }
    Ok(found)
}

/// Files the note embeds in its body: `![[...]]` and local `![](...)`.
///
/// `root` scopes resolution (a vault root or the loose note's folder) and `near`
/// is the note's folder, used to prefer the closest candidate when a bare name
/// matches several files. Only existing non-note files inside `root` are
/// returned. The same file may appear once per reference, because every
/// reference has to be rewritten; a caller that only needs the files can
/// de-duplicate them.
pub fn referenced_attachments(root: &Path, near: &Path, source: &str) -> Vec<Referenced> {
    let root = canonical_path(root);
    let near = canonical_path(near);
    body_attachments(&root, &near, source)
        .unwrap_or_default()
        .into_iter()
        .map(|(reference, path, _)| Referenced { reference, path })
        .collect()
}

/// Files named by explicit file fields in frontmatter (`Путь к файлу`,
/// `Book_cover`, `Page_cover`).
///
/// Arbitrary text fields are not treated as attachments, and a field pointing
/// at a note or outside the note folder is skipped.
pub fn frontmatter_files(root: &Path, source: &str) -> Vec<Referenced> {
    let root = canonical_path(root);
    frontmatter_attachments(&root, source)
        .unwrap_or_default()
        .into_iter()
        .map(|(reference, path, _)| Referenced { reference, path })
        .collect()
}

fn reservation(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

/// A free file name inside `folder`: `name`, then `name (1)`, `name (2)`, ...
/// Names already assigned in the same plan are reserved as well as names on disk.
fn unique(folder: &Path, name: &std::ffi::OsStr, reserved: &mut HashSet<String>) -> PathBuf {
    let candidate = folder.join(name);
    if !candidate.exists() && !reserved.contains(&reservation(&candidate)) {
        reserved.insert(reservation(&candidate));
        return candidate;
    }
    let name = name.to_string_lossy();
    let (stem, extension) = match name.rfind('.') {
        Some(dot) => name.split_at(dot),
        None => (name.as_ref(), ""),
    };
    let candidate = (1..)
        .map(|index| folder.join(format!("{stem} ({index}){extension}")))
        .find(|candidate| !candidate.exists() && !reserved.contains(&reservation(candidate)))
        .expect("a free name always exists");
    reserved.insert(reservation(&candidate));
    candidate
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
    /// A move leaves this source in place because another note also uses it.
    pub keep_source: bool,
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
    /// Referenced files, each mapped to a distinct free name under `attachments_dir`.
    pub files: Vec<TransferFile>,
    /// `<vault>/attachments`; the caller creates it before copying.
    pub attachments_dir: PathBuf,
}

fn shared_attachments(root: &Path, note: &Path, files: &[TransferFile]) -> HashSet<PathBuf> {
    let candidates: HashSet<&PathBuf> = files.iter().map(|file| &file.from).collect();
    let mut shared = HashSet::new();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(is_visible_entry)
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_file() || !is_note(entry.path()) {
            continue;
        }
        if same_path(entry.path(), note) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            return files.iter().map(|file| file.from.clone()).collect();
        };
        let near = entry.path().parent().unwrap_or(root);
        let Ok(body) = body_attachments(root, near, &text) else {
            return files.iter().map(|file| file.from.clone()).collect();
        };
        let Ok(fields) = frontmatter_attachments(root, &text) else {
            return files.iter().map(|file| file.from.clone()).collect();
        };
        for (_, path, _) in body.into_iter().chain(fields) {
            if candidates.contains(&path) {
                shared.insert(path);
            }
        }
    }
    shared
}

/// Plan a transfer of `note` and the files it references into `folder` in `vault`.
///
/// The note is placed in `folder`; referenced files are collected in
/// `<vault>/attachments`, numbered when a name is taken or already reserved by
/// another file in this plan. Only recognized references inside the source note
/// folder are rewritten; ordinary prose and code are left untouched. The source
/// note's text and its frontmatter are only read, never written.
pub fn plan(
    note: &Path,
    source: &str,
    vault: &Path,
    folder: &Path,
) -> Result<TransferPlan, String> {
    let note_folder = note
        .parent()
        .ok_or_else(|| format!("{}: no parent folder", note.display()))?;
    let note_folder = canonical_path(note_folder);
    let (vault, folder) = destination(vault, folder)?;
    let attachments_dir = vault.join(ATTACHMENTS_DIR);

    let references = body_attachments(&note_folder, &note_folder, source)?
        .into_iter()
        .chain(frontmatter_attachments(&note_folder, source)?)
        .collect::<Vec<_>>();

    let mut reserved = HashSet::new();
    let mut files: Vec<TransferFile> = Vec::new();
    let mut placed: HashMap<PathBuf, PathBuf> = HashMap::new();
    let mut changes: Vec<(Range<usize>, String)> = Vec::new();
    for (reference, path, range) in references {
        let to = match placed.get(&path) {
            Some(to) => to.clone(),
            None => {
                let name = path
                    .file_name()
                    .ok_or_else(|| format!("{}: no file name", path.display()))?;
                let to = unique(&attachments_dir, name, &mut reserved);
                placed.insert(path.clone(), to.clone());
                files.push(TransferFile {
                    from: path.clone(),
                    to: to.clone(),
                    keep_source: false,
                });
                to
            }
        };
        let path_based = reference.contains('/') || reference.contains('\\');
        let same_name = path.file_name() == to.file_name();
        if path_based || !same_name {
            let link = relative_link(&folder, &to).ok_or_else(|| {
                format!("{}: cannot link from {}", to.display(), folder.display())
            })?;
            if link != reference {
                changes.push((range, link));
            }
        }
    }
    changes.sort_by_key(|(range, _)| range.start);
    if changes
        .windows(2)
        .any(|pair| pair[0].0.end > pair[1].0.start)
    {
        return Err("перекрывающиеся ссылки на вложения в заметке".to_owned());
    }
    let mut text = source.to_owned();
    for (range, replacement) in changes.into_iter().rev() {
        text.replace_range(range, &replacement);
    }

    let shared = shared_attachments(&note_folder, note, &files);
    for file in &mut files {
        file.keep_source = shared.contains(&file.from);
    }

    let note_name = note
        .file_name()
        .ok_or_else(|| format!("{}: no file name", note.display()))?;
    let note = unique(&folder, note_name, &mut reserved);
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

/// Read the source note and compute its transfer plan without touching the disk.
///
/// Callers that show a confirmation (the desktop Move flow) preview the plan
/// first and later pass the same plan to [`execute_plan`], so the user confirms
/// exactly the files that will be moved.
pub fn preview(note: &Path, vault: &Path, folder: &Path) -> Result<TransferPlan, String> {
    let source =
        std::fs::read_to_string(note).map_err(|error| format!("{}: {error}", note.display()))?;
    plan(note, &source, vault, folder)
}

/// Execute a plan produced by [`preview`] or [`plan`].
pub fn execute_plan(
    plan: &TransferPlan,
    source_note: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    execute(plan, source_note, mode)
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
    let plan = preview(note, vault, folder)?;
    execute(&plan, note, mode)
}

fn copy_new(from: &Path, to: &Path) -> Result<u64, String> {
    let mut source = File::open(from).map_err(|error| format!("{}: {error}", from.display()))?;
    let mut destination = match OpenOptions::new().write(true).create_new(true).open(to) {
        Ok(file) => file,
        Err(error) => return Err(format!("{}: {error}", to.display())),
    };
    match io::copy(&mut source, &mut destination) {
        Ok(bytes) => {
            destination
                .flush()
                .map_err(|error| format!("{}: {error}", to.display()))?;
            Ok(bytes)
        }
        Err(error) => {
            drop(destination);
            let _ = std::fs::remove_file(to);
            Err(format!("{}: {error}", to.display()))
        }
    }
}

fn execute(
    plan: &TransferPlan,
    source_note: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    std::fs::create_dir_all(&plan.attachments_dir)
        .map_err(|error| format!("{}: {error}", plan.attachments_dir.display()))?;

    let mut created: Vec<PathBuf> = Vec::with_capacity(plan.files.len());
    let result = (|| -> Result<Vec<PathBuf>, String> {
        for file in &plan.files {
            let copied = copy_new(&file.from, &file.to)?;
            created.push(file.to.clone());
            let stored = std::fs::metadata(&file.to)
                .map_err(|error| format!("{}: {error}", file.to.display()))?
                .len();
            if stored != copied {
                return Err(format!(
                    "{}: сохранённая копия не совпадает по размеру",
                    file.to.display()
                ));
            }
        }
        let mut destinations = HashSet::new();
        for file in &plan.files {
            if !destinations.insert(reservation(&file.to)) {
                return Err(format!(
                    "несколько вложений получили один путь назначения: {}",
                    file.to.display()
                ));
            }
        }
        if plan.note.exists() {
            return Err(format!("{}: файл уже существует", plan.note.display()));
        }
        crate::files::document::write_content_atomic(&plan.note, &plan.text, None)
            .map_err(|error| format!("{}: {error}", plan.note.display()))?;
        Ok(created.clone())
    })();

    let placed = match result {
        Ok(placed) => placed,
        Err(error) => {
            for path in created {
                let _ = std::fs::remove_file(path);
            }
            return Err(error);
        }
    };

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
            if file.keep_source {
                continue;
            }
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
    fn only_parsed_references_are_rewritten_and_bare_names_are_kept() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("pic.png"), b"x").unwrap();
        let note = source_dir.path().join("Note.md");
        let source =
            "Files/pic.png in prose\n\n![a](Files/pic.png) ![[Files/pic.png]] ![[pic.png]]";
        let planned = plan(&note, source, vault.path(), vault.path()).unwrap();
        assert_eq!(
            planned.text,
            "Files/pic.png in prose\n\n![a](attachments/pic.png) ![[attachments/pic.png]] ![[pic.png]]"
        );
        assert_eq!(planned.files.len(), 1);
    }

    #[test]
    fn duplicate_names_are_numbered_and_reserved_within_a_plan() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join("a.png"), b"x").unwrap();
        let mut reserved = HashSet::new();
        assert_eq!(
            unique(
                directory.path(),
                std::ffi::OsStr::new("a.png"),
                &mut reserved
            ),
            directory.path().join("a (1).png")
        );
        assert_eq!(
            unique(
                directory.path(),
                std::ffi::OsStr::new("a.png"),
                &mut reserved
            ),
            directory.path().join("a (2).png")
        );
    }

    #[test]
    fn two_different_attachments_with_the_same_name_get_separate_copies_and_sources() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        for (folder, bytes) in [("A", b"red".as_slice()), ("B", b"blue".as_slice())] {
            std::fs::create_dir(source_dir.path().join(folder)).unwrap();
            std::fs::write(source_dir.path().join(folder).join("pic.png"), bytes).unwrap();
        }
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "![[A/pic.png]] ![[B/pic.png]]").unwrap();

        let report = transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert_eq!(report.attachments.len(), 2);
        assert_ne!(report.attachments[0], report.attachments[1]);
        assert_eq!(std::fs::read(&report.attachments[0]).unwrap(), b"red");
        assert_eq!(std::fs::read(&report.attachments[1]).unwrap(), b"blue");
        let saved = std::fs::read_to_string(&report.note).unwrap();
        assert!(saved.contains("attachments/pic.png"), "{saved}");
        assert!(saved.contains("attachments/pic (1).png"), "{saved}");
        assert!(!note.exists());
        assert!(!source_dir.path().join("A").join("pic.png").exists());
        assert!(!source_dir.path().join("B").join("pic.png").exists());
    }

    #[test]
    fn a_collision_rewrites_a_bare_reference_to_the_numbered_copy() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(source_dir.path().join("pic.png"), b"new").unwrap();
        std::fs::create_dir(vault.path().join("attachments")).unwrap();
        std::fs::write(vault.path().join("attachments").join("pic.png"), b"old").unwrap();
        let note = source_dir.path().join("Note.md");

        let planned = plan(
            &note,
            "Files/pic.png in text, ![[pic.png|300]] and ![a](pic.png)",
            vault.path(),
            vault.path(),
        )
        .unwrap();

        assert_eq!(
            planned.text,
            "Files/pic.png in text, ![[attachments/pic (1).png|300]] and ![a](attachments/pic (1).png)"
        );
        assert_eq!(
            std::fs::read(vault.path().join("attachments").join("pic.png")).unwrap(),
            b"old"
        );
    }

    #[test]
    fn an_ordinary_frontmatter_field_pointing_at_a_file_does_not_move_it() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(source_dir.path().join("draft.png"), b"draft").unwrap();
        std::fs::write(source_dir.path().join("draft.txt"), b"text").unwrap();
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "---\nstatus: draft.png\nrelated: draft.txt\n---\nтекст\n")
            .unwrap();

        let report = transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert!(report.attachments.is_empty());
        assert_eq!(
            std::fs::read(source_dir.path().join("draft.png")).unwrap(),
            b"draft"
        );
        assert_eq!(
            std::fs::read(source_dir.path().join("draft.txt")).unwrap(),
            b"text"
        );
        let attachments = vault.path().join("attachments");
        assert!(!attachments.exists() || std::fs::read_dir(attachments).unwrap().next().is_none());
    }

    #[test]
    fn preview_reports_the_attachments_before_execute_touches_anything() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(source_dir.path().join("pic.png"), b"pic").unwrap();
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "![[pic.png]]").unwrap();

        let preview = preview(&note, vault.path(), vault.path()).unwrap();
        assert_eq!(preview.files.len(), 1);
        assert_eq!(preview.files[0].from, source_dir.path().join("pic.png"));
        assert!(note.is_file());
        assert!(source_dir.path().join("pic.png").is_file());

        let report = execute_plan(&preview, &note, TransferMode::Move).unwrap();
        assert_eq!(report.attachments.len(), 1);
        assert!(!note.exists());
        assert!(!source_dir.path().join("pic.png").exists());
    }

    #[test]
    fn a_shared_attachment_is_copied_but_kept_for_the_other_note() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(source_dir.path().join("draft.png"), b"shared").unwrap();
        let first = source_dir.path().join("First.md");
        std::fs::write(&first, "![[draft.png]]").unwrap();
        std::fs::write(source_dir.path().join("Second.md"), "![[draft.png]]").unwrap();

        let report = transfer_note(&first, vault.path(), vault.path(), TransferMode::Move).unwrap();

        assert_eq!(report.attachments.len(), 1);
        assert_eq!(std::fs::read(&report.attachments[0]).unwrap(), b"shared");
        assert_eq!(
            std::fs::read(source_dir.path().join("draft.png")).unwrap(),
            b"shared"
        );
        assert!(!first.exists());
        assert!(source_dir.path().join("Second.md").is_file());
    }

    #[test]
    fn an_attachment_outside_the_note_folder_is_rejected_without_changes() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::write(source_dir.path().join("outside.png"), b"outside").unwrap();
        std::fs::create_dir(source_dir.path().join("inner")).unwrap();
        let note = source_dir.path().join("inner").join("Note.md");
        std::fs::write(&note, "![[../outside.png]]").unwrap();

        let error =
            transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap_err();

        assert!(error.contains("вне папки заметки"), "{error}");
        assert!(note.is_file());
        assert_eq!(
            std::fs::read(source_dir.path().join("outside.png")).unwrap(),
            b"outside"
        );
        assert!(std::fs::read_dir(vault.path()).unwrap().next().is_none());
    }

    #[test]
    fn a_write_failure_does_not_leave_partial_attachment_copies() {
        let source_dir = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        std::fs::create_dir(source_dir.path().join("Files")).unwrap();
        std::fs::write(source_dir.path().join("Files").join("one.png"), b"one").unwrap();
        std::fs::write(source_dir.path().join("Files").join("two.png"), b"two").unwrap();
        let note = source_dir.path().join("Note.md");
        std::fs::write(&note, "![[Files/one.png]] ![[Files/two.png]]").unwrap();
        let planned = plan(
            &note,
            "![[Files/one.png]] ![[Files/two.png]]",
            vault.path(),
            vault.path(),
        )
        .unwrap();
        std::fs::create_dir_all(&planned.attachments_dir).unwrap();
        std::fs::write(&planned.files[1].to, b"existing").unwrap();

        let error = execute(&planned, &note, TransferMode::Move).unwrap_err();

        assert!(!error.is_empty());
        assert!(!planned.files[0].to.exists(), "first copy is cleaned up");
        assert_eq!(std::fs::read(&planned.files[1].to).unwrap(), b"existing");
        assert!(note.is_file());
        assert!(source_dir.path().join("Files").join("one.png").is_file());
        assert!(source_dir.path().join("Files").join("two.png").is_file());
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
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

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
        std::fs::write(source_dir.path().join("Note.md"), "See ![p](Files/pic.png)").unwrap();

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
        std::fs::write(source_dir.path().join("Files").join("book.epub"), b"book").unwrap();
        let note = source_dir.path().join("Book.md");
        std::fs::write(&note, "---\nbook_file: Files/book.epub\n---\nnotes\n").unwrap();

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

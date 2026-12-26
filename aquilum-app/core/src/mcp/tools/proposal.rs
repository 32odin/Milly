//! Proposed file changes shown before a dangerous MCP call is confirmed.
//!
//! Tools build a proposal from the current file contents without writing;
//! the host displays its fragments and may accept only a subset. Full
//! approval still runs the tool normally (preserving its merge-safe path),
//! while partial approval applies the selected fragments with a hash check.

use crate::app_core::Core;
use crate::files::error::FileCommandError;
use crate::files::gate;
use crate::history::diff::{self, Change};
use crate::history::Source;
use crate::mcp::diff::{McpDiffFragment, McpFileChangeKind, McpFileDiff};
use crate::mcp::journal::McpRollbackFile;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub(crate) struct FileProposal {
    pub path: PathBuf,
    pub display: String,
    pub kind: McpFileChangeKind,
    pub before: String,
    pub after: String,
    pub base_hash: Option<String>,
    pub fragments: Vec<McpDiffFragment>,
    pub root: PathBuf,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Proposal {
    pub files: Vec<FileProposal>,
}

/// Pre-action file snapshot held between confirmation and dispatch.
#[derive(Clone, Debug)]
pub(crate) struct RollbackCapture {
    pub root: String,
    pub path: String,
    pub before: Option<String>,
}

fn empty_fragment(old_start: usize, new_start: usize) -> McpDiffFragment {
    McpDiffFragment {
        id: 0,
        old_start,
        old_lines: 0,
        new_start,
        new_lines: 0,
        removed: Vec::new(),
        added: Vec::new(),
    }
}

/// Build a single-file modification proposal and record the hash of the exact
/// bytes the diff was built from.
pub(crate) fn modified_file(
    root: &Path,
    path: PathBuf,
    display: String,
    before: String,
    after: String,
) -> Result<Proposal, String> {
    let base_hash = crate::files::document::hash_bytes(before.as_bytes());
    Ok(modified_file_with_hash(
        root, path, display, before, after, base_hash,
    ))
}

/// Build a modification proposal whose diff is expressed in normalized text
/// while `base_hash` still identifies the original bytes on disk.
pub(crate) fn modified_file_with_hash(
    root: &Path,
    path: PathBuf,
    display: String,
    before: String,
    after: String,
    base_hash: String,
) -> Proposal {
    let mut builder = ProposalBuilder::new();
    builder.modified(root, path, display, before, after, Some(base_hash));
    builder.finish()
}

#[derive(Default)]
pub(crate) struct ProposalBuilder {
    next_id: u64,
    files: Vec<FileProposal>,
}

impl ProposalBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    fn take_id(&mut self) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Add a modification; unchanged files produce no entry.
    pub fn modified(
        &mut self,
        root: &Path,
        path: PathBuf,
        display: String,
        before: String,
        after: String,
        base_hash: Option<String>,
    ) -> &mut Self {
        if before == after {
            return self;
        }
        let mut fragments = Vec::new();
        let mut current: Option<McpDiffFragment> = None;
        let (mut old_index, mut new_index) = (0usize, 0usize);
        for (change, line) in diff::diff(Some(&before), &after) {
            match change {
                Change::Same => {
                    if let Some(fragment) = current.take() {
                        fragments.push(fragment);
                    }
                    old_index += 1;
                    new_index += 1;
                }
                Change::Removed => {
                    let fragment =
                        current.get_or_insert_with(|| empty_fragment(old_index, new_index));
                    fragment.removed.push(line);
                    fragment.old_lines += 1;
                    old_index += 1;
                }
                Change::Added => {
                    let fragment =
                        current.get_or_insert_with(|| empty_fragment(old_index, new_index));
                    fragment.added.push(line);
                    fragment.new_lines += 1;
                    new_index += 1;
                }
            }
        }
        if let Some(fragment) = current {
            fragments.push(fragment);
        }
        for fragment in &mut fragments {
            fragment.id = self.take_id();
        }
        if fragments.is_empty() {
            return self;
        }
        self.files.push(FileProposal {
            path,
            display,
            kind: McpFileChangeKind::Modified,
            before,
            after,
            base_hash,
            fragments,
            root: root.to_path_buf(),
        });
        self
    }

    /// Add a newly created file; the whole file is one fragment.
    pub fn created(
        &mut self,
        root: &Path,
        path: PathBuf,
        display: String,
        content: String,
    ) -> &mut Self {
        let added: Vec<String> = if content.is_empty() {
            Vec::new()
        } else {
            content.split('\n').map(str::to_owned).collect()
        };
        let id = self.take_id();
        let fragment = McpDiffFragment {
            id,
            old_start: 0,
            old_lines: 0,
            new_start: 0,
            new_lines: added.len(),
            removed: Vec::new(),
            added,
        };
        self.files.push(FileProposal {
            path,
            display,
            kind: McpFileChangeKind::Created,
            before: String::new(),
            after: content,
            base_hash: None,
            fragments: vec![fragment],
            root: root.to_path_buf(),
        });
        self
    }

    /// Add a file deletion; the whole removed file is one fragment.
    pub fn deleted(
        &mut self,
        root: &Path,
        path: PathBuf,
        display: String,
        before: String,
    ) -> &mut Self {
        let removed: Vec<String> = before.split('\n').map(str::to_owned).collect();
        let id = self.take_id();
        let fragment = McpDiffFragment {
            id,
            old_start: 0,
            old_lines: removed.len(),
            new_start: 0,
            new_lines: 0,
            removed,
            added: Vec::new(),
        };
        let base_hash = crate::files::document::hash_bytes(before.as_bytes());
        self.files.push(FileProposal {
            path,
            display,
            kind: McpFileChangeKind::Deleted,
            before,
            after: String::new(),
            base_hash: Some(base_hash),
            fragments: vec![fragment],
            root: root.to_path_buf(),
        });
        self
    }

    pub fn finish(self) -> Proposal {
        Proposal { files: self.files }
    }
}

impl Proposal {
    pub fn changes(&self) -> Vec<McpFileDiff> {
        self.files
            .iter()
            .filter(|file| !file.fragments.is_empty())
            .map(|file| McpFileDiff {
                path: file.display.clone(),
                kind: file.kind,
                fragments: file.fragments.clone(),
            })
            .collect()
    }

    pub fn total_fragments(&self) -> usize {
        self.files.iter().map(|file| file.fragments.len()).sum()
    }

    pub fn all_accepted(&self, accepted: &BTreeSet<u64>) -> bool {
        self.files
            .iter()
            .flat_map(|file| &file.fragments)
            .all(|fragment| accepted.contains(&fragment.id))
    }

    /// A full approval is bound to the previewed targets and versions. Only
    /// append/prepend-style edits may be re-applied on top of newer text.
    pub fn verify_approved(&self, current: &Proposal, merge_safe: bool) -> Result<(), String> {
        if self.files.len() != current.files.len() {
            return Err("Цель изменения изменилась после подтверждения — повторите вызов".into());
        }
        for (approved, now) in self.files.iter().zip(&current.files) {
            if approved.path != now.path
                || approved.root != now.root
                || approved.kind != now.kind
            {
                return Err(
                    "Цель изменения изменилась после подтверждения — повторите вызов".into(),
                );
            }
            if !merge_safe
                && (approved.before != now.before || approved.base_hash != now.base_hash)
            {
                return Err(format!(
                    "Конфликт: файл «{}» изменился после показа изменений — повторите вызов",
                    approved.display
                ));
            }
        }
        Ok(())
    }

    /// Capture pre-action snapshots for the files in this proposal.
    pub fn capture_before(&self) -> Result<Vec<RollbackCapture>, String> {
        let mut captures = Vec::new();
        for file in &self.files {
            let path = file.path.to_string_lossy().into_owned();
            let root = file.root.to_string_lossy().into_owned();
            match file.kind {
                McpFileChangeKind::Created => {
                    if file.path.exists() {
                        return Err(format!(
                            "Конфликт: файл «{}» уже создан — повторите вызов",
                            file.display
                        ));
                    }
                    captures.push(RollbackCapture {
                        root,
                        path,
                        before: None,
                    });
                }
                McpFileChangeKind::Modified | McpFileChangeKind::Deleted => {
                    let content = std::fs::read_to_string(&file.path).map_err(|error| {
                        format!("Не удалось прочитать файл «{}»: {error}", file.display)
                    })?;
                    captures.push(RollbackCapture {
                        root,
                        path,
                        before: Some(content),
                    });
                }
            }
        }
        Ok(captures)
    }

    /// Build rollback snapshots after dispatch, skipping files left unchanged.
    pub fn finish_rollback(&self, captures: Vec<RollbackCapture>) -> Vec<McpRollbackFile> {
        captures
            .into_iter()
            .filter_map(|capture| {
                let path = Path::new(&capture.path);
                let after_hash = crate::files::document::hash_file(path).ok();
                match (&capture.before, &after_hash) {
                    (Some(before), Some(after))
                        if after == &crate::files::document::hash_bytes(before.as_bytes()) =>
                    {
                        None
                    }
                    (None, None) => None,
                    _ => Some(McpRollbackFile {
                        root: capture.root,
                        path: capture.path,
                        before: capture.before,
                        after_hash,
                    }),
                }
            })
            .collect()
    }

    /// Apply only the accepted fragments with hash checks against the files
    /// as they were when the proposal was built.
    pub fn apply_selected(
        &self,
        core: &Core,
        accepted: &BTreeSet<u64>,
        version_name: Option<&str>,
    ) -> Result<(Vec<String>, Vec<McpRollbackFile>), String> {
        let mut touched = Vec::new();
        let mut rollback = Vec::new();
        for file in &self.files {
            let selected: BTreeSet<u64> = file
                .fragments
                .iter()
                .map(|fragment| fragment.id)
                .filter(|id| accepted.contains(id))
                .collect();
            if selected.is_empty() {
                continue;
            }
            let root = file.root.to_string_lossy().into_owned();
            let path_string = file.path.to_string_lossy().into_owned();
            match file.kind {
                McpFileChangeKind::Created => {
                    if file.path.exists() {
                        return Err(format!(
                            "Конфликт: файл «{}» уже создан — повторите вызов",
                            file.display
                        ));
                    }
                    if let Some(parent) = file.path.parent() {
                        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
                    }
                    let result =
                        gate::create(core, &file.path, &file.after, Source::Agent, version_name)
                            .map_err(|error| error.to_string())?;
                    rollback.push(McpRollbackFile {
                        root,
                        path: path_string,
                        before: None,
                        after_hash: Some(result.hash),
                    });
                    touched.push(file.display.clone());
                }
                McpFileChangeKind::Deleted => {
                    if let Some(base_hash) = file.base_hash.as_deref() {
                        let current = crate::files::document::hash_file(&file.path)
                            .map_err(|error| error.to_string())?;
                        if current != base_hash {
                            return Err(format!(
                                "Конфликт: файл «{}» изменился после показа изменений — повторите вызов",
                                file.display
                            ));
                        }
                    }
                    gate::trash(core, &file.root, &file.path).map_err(|error| error.to_string())?;
                    rollback.push(McpRollbackFile {
                        root,
                        path: path_string,
                        before: Some(file.before.clone()),
                        after_hash: None,
                    });
                    touched.push(file.display.clone());
                }
                McpFileChangeKind::Modified => {
                    let base_hash = file
                        .base_hash
                        .as_deref()
                        .ok_or_else(|| format!("Нет базового хеша файла «{}»", file.display))?;
                    let current = crate::files::document::hash_file(&file.path)
                        .map_err(|error| error.to_string())?;
                    if current != base_hash {
                        return Err(format!(
                            "Конфликт: файл «{}» изменился после показа изменений — повторите вызов",
                            file.display
                        ));
                    }
                    let updated = apply_fragments(&file.before, file, &selected)?;
                    if updated == file.before {
                        continue;
                    }
                    let result = gate::write(
                        core,
                        &file.path,
                        &updated,
                        Some(base_hash),
                        Source::Agent,
                        version_name,
                    )
                    .map_err(|error| match error {
                        FileCommandError::Conflict { .. } => format!(
                            "Конфликт: файл «{}» изменился — повторите вызов",
                            file.display
                        ),
                        other => other.to_string(),
                    })?;
                    rollback.push(McpRollbackFile {
                        root,
                        path: path_string,
                        before: Some(file.before.clone()),
                        after_hash: Some(result.hash),
                    });
                    touched.push(file.display.clone());
                }
            }
        }
        Ok((touched, rollback))
    }

    pub fn result(&self, accepted: &BTreeSet<u64>, touched: Vec<String>) -> Value {
        json!({
            "partial": true,
            "changed": !touched.is_empty(),
            "acceptedFragments": accepted.len(),
            "totalFragments": self.total_fragments(),
            "files": touched,
        })
    }
}

fn apply_fragments(
    before: &str,
    file: &FileProposal,
    accepted: &BTreeSet<u64>,
) -> Result<String, String> {
    let base: Vec<&str> = before.split('\n').collect();
    let mut output: Vec<&str> = Vec::new();
    let mut cursor = 0usize;
    for fragment in &file.fragments {
        if !accepted.contains(&fragment.id) {
            continue;
        }
        let start = fragment.old_start;
        let end = start + fragment.old_lines;
        if start < cursor || end > base.len() {
            return Err(format!(
                "Фрагмент не соответствует текущему содержимому файла «{}»",
                file.display
            ));
        }
        output.extend_from_slice(&base[cursor..start]);
        output.extend(fragment.added.iter().map(String::as_str));
        cursor = end;
    }
    output.extend_from_slice(&base[cursor..]);
    Ok(output.join("\n"))
}

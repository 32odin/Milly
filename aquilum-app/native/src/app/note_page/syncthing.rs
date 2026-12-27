//! Syncthing conflict copies: detection, notice/banner hints and resolution.

use std::path::{Path, PathBuf};

use aquilum_core::files::gate;
use aquilum_core::history::Source;
use aquilum_core::search::paths::same_path;
use masonry::app::RenderRoot;

use super::super::{App, Outcome};
use crate::file_ops;
use crate::i18n::{t, t_with};
use crate::ui::note::syncthing_conflict_banner;
use crate::ui::widgets::Slot;

pub(in crate::app) struct ActiveSyncthingConflict {
    pub copy: PathBuf,
    pub original: PathBuf,
    pub name: String,
}

fn conflict_info(path: &Path) -> Option<ActiveSyncthingConflict> {
    let name = path.file_name()?.to_str()?;
    let parsed = aquilum_core::files::names::syncthing_conflict(name)?;
    Some(ActiveSyncthingConflict {
        copy: path.to_path_buf(),
        original: path.with_file_name(&parsed.original),
        name: parsed.original,
    })
}

impl App {
    pub(in crate::app) fn active_syncthing_conflict(&self) -> Option<ActiveSyncthingConflict> {
        conflict_info(&self.note.as_ref()?.path)
    }

    pub(in crate::app) fn refresh_conflict_banner(&mut self, root: &mut RenderRoot) {
        let Some(ids) = &self.note_ids else { return };
        let Some(conflict) = self.active_syncthing_conflict() else {
            self.conflict_banner_ids = None;
            ids.conflict_slot.edit(root, |mut slot| Slot::clear(&mut slot));
            return;
        };
        let text = t_with("editor.syncthingConflictBanner", &[("name", &conflict.name)]);
        let (banner, banner_ids) = syncthing_conflict_banner(&text, self.compact());
        self.conflict_banner_ids = Some(banner_ids);
        ids.conflict_slot.edit(root, |mut slot| Slot::set_child(&mut slot, banner.erased()));
    }

    pub(in crate::app) fn scan_syncthing_conflicts(&mut self) {
        let Some(root) = self.workspace.root.folder().map(Path::to_path_buf) else { return };
        let paths: Vec<PathBuf> = aquilum_core::search::paths::markdown_files(&root)
            .filter(|path| path.file_name().and_then(|name| name.to_str()).and_then(aquilum_core::files::names::syncthing_conflict).is_some())
            .collect();
        self.notice_syncthing_conflict_paths(&paths);
    }

    /// Queue one notice for every newly seen Syncthing conflict copy.
    pub(in crate::app) fn notice_syncthing_conflict_paths(&mut self, paths: &[PathBuf]) -> bool {
        let mut added = false;
        for path in paths {
            let Some(parsed) = path
                .file_name()
                .and_then(|name| name.to_str())
                .and_then(aquilum_core::files::names::syncthing_conflict)
            else {
                continue;
            };
            if !path.is_file() || !self.seen_syncthing_conflicts.insert(path.clone()) {
                continue;
            }
            self.notices.push_conflict(path.clone(), parsed.original);
            added = true;
        }
        added
    }

    pub(in crate::app) fn open_syncthing_original(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some(conflict) = self.active_syncthing_conflict() else {
            return Outcome::default();
        };
        if !conflict.original.is_file() {
            self.notify_error(root, t("editor.syncthingOriginalMissing"));
            return Outcome::default();
        }
        let title = self.open_at(root, conflict.original, true, None);
        Outcome { title, ..Outcome::default() }
    }

    fn prepare_conflict_action(&mut self) -> Option<(ActiveSyncthingConflict, PathBuf, u64)> {
        let conflict = self.active_syncthing_conflict()?;
        let workspace = self.tree.root().map(Path::to_path_buf)?;
        self.commit_note();
        crate::disk::wait();
        let after = self.files_undo.version();
        Some((conflict, workspace, after))
    }

    pub(in crate::app) fn delete_syncthing_copy(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some((conflict, workspace, after)) = self.prepare_conflict_action() else {
            return Outcome::default();
        };
        match gate::trash(&self.workspace.core, &workspace, &conflict.copy) {
            Ok(trashed) => {
                self.files_undo.record(vec![file_ops::Step::Trashed(trashed)]);
                let text = t_with("fileNotice.conflictCopyTrashed", &[("name", &conflict.name)]);
                self.notify_undo(root, text, after);
                self.seen_syncthing_conflicts.remove(&conflict.copy);
                self.replace_conflict_tab(root, &conflict)
            }
            Err(error) => {
                self.fail(root, file_ops::error_text(&error));
                Outcome::default()
            }
        }
    }

    pub(in crate::app) fn keep_syncthing_conflict(&mut self, root: &mut RenderRoot) -> Outcome {
        let Some((conflict, workspace, after)) = self.prepare_conflict_action() else {
            return Outcome::default();
        };
        let content = match std::fs::read_to_string(&conflict.copy) {
            Ok(content) => content,
            Err(error) => {
                self.fail(root, format!("{}: {error}", conflict.copy.display()));
                return Outcome::default();
            }
        };
        let mut steps = Vec::new();
        if conflict.original.is_file() {
            let before = match std::fs::read_to_string(&conflict.original) {
                Ok(before) => before,
                Err(error) => {
                    self.fail(root, format!("{}: {error}", conflict.original.display()));
                    return Outcome::default();
                }
            };
            let hash = aquilum_core::files::document::hash_file(&conflict.original).ok();
            let trashed = match gate::trash(&self.workspace.core, &workspace, &conflict.copy) {
                Ok(trashed) => trashed,
                Err(error) => {
                    self.fail(root, file_ops::error_text(&error));
                    return Outcome::default();
                }
            };
            if let Err(error) = gate::write(
                &self.workspace.core,
                &conflict.original,
                &content,
                hash.as_deref(),
                Source::Me,
                Some("Syncthing conflict"),
            ) {
                let _ = gate::restore(&self.workspace.core, &workspace, &trashed);
                self.fail(root, file_ops::error_text(&error));
                return Outcome::default();
            }
            steps.push(file_ops::Step::Trashed(trashed));
            steps.push(file_ops::Step::Replaced(conflict.original.clone(), before));
        } else if let Err(error) = gate::rename(&self.workspace.core, &conflict.copy, &conflict.original) {
            self.fail(root, file_ops::error_text(&error));
            return Outcome::default();
        } else {
            steps.push(file_ops::Step::Moved(conflict.copy.clone(), conflict.original.clone()));
        }
        self.files_undo.record(steps);
        let text = t_with("fileNotice.conflictResolved", &[("name", &conflict.name)]);
        self.notify_undo(root, text, after);
        self.seen_syncthing_conflicts.remove(&conflict.copy);
        self.replace_conflict_tab(root, &conflict)
    }

    fn replace_conflict_tab(&mut self, root: &mut RenderRoot, conflict: &ActiveSyncthingConflict) -> Outcome {
        let active_copy = self.tabs.active().path().is_some_and(|path| same_path(path, &conflict.copy));
        if !active_copy {
            if conflict.original.is_file() {
                let title = self.open_at(root, conflict.original.clone(), true, None);
                return Outcome { title, ..Outcome::default() };
            }
            return Outcome::default();
        }
        let existing = self
            .tabs
            .tabs()
            .iter()
            .find(|tab| tab.path().is_some_and(|path| same_path(path, &conflict.original)))
            .map(|tab| tab.id);
        if let Some(id) = existing {
            self.tabs.close(self.tabs.active_id());
            self.tabs.select(id);
        } else if conflict.original.is_file() {
            let active = self.tabs.active_id();
            self.tabs.replace(active, conflict.original.clone());
        } else {
            self.tabs.close(self.tabs.active_id());
        }
        self.show_active(root);
        Outcome { title: true, ..Outcome::default() }
    }
}

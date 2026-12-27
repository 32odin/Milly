//! Background note buffers that still need a confirmed save after leaving a tab.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use aquilum_core::Core;
use masonry::app::RenderRoot;

use super::App;
use crate::note::Note;

pub(in crate::app) struct Held {
    pub(super) note: Note,
    pub(super) text: crop::Rope,
}

impl App {
    pub(in crate::app) fn hold_note(&mut self, note: Note, text: crop::Rope) {
        if note.pending_save() {
            self.held.push(Held { note, text });
        }
    }

    pub(in crate::app) fn reclaim_held(&mut self, path: &Path) -> Option<(Note, crop::Rope)> {
        let index = self.held.iter().position(|held| held.note.is(path))?;
        let held = self.held.remove(index);
        Some((held.note, held.text))
    }

    pub(in crate::app) fn held_deadline(&self) -> Option<Instant> {
        self.held
            .iter()
            .filter_map(|held| held.note.deadline())
            .min()
    }

    pub(in crate::app) fn tick_held(&mut self, root: &mut RenderRoot, now: Instant) {
        let core: Arc<Core> = Arc::clone(&self.workspace.core);
        let mut errors = Vec::new();
        for held in &mut self.held {
            let before = held.note.save_error.clone();
            if held.note.tick(&core, &held.text, now)
                && let Some(error) = &held.note.save_error
                && before.as_ref() != Some(error)
            {
                errors.push(super::notice::note_save_error(&held.note.path, error));
            }
        }
        self.held.retain(|held| held.note.pending_save());
        for error in errors {
            self.notify_error(root, error);
        }
    }

    pub(in crate::app) fn flush_held(&mut self) -> bool {
        let core: Arc<Core> = Arc::clone(&self.workspace.core);
        for held in &mut self.held {
            held.note.flush(&core, &held.text);
        }
        self.held.retain(|held| held.note.pending_save());
        self.held.is_empty()
    }

    pub(in crate::app) fn reload_held(&mut self, touched: &[PathBuf], rescan: bool) {
        for held in &mut self.held {
            if (rescan || touched.iter().any(|path| held.note.is(path)))
                && let Some(text) = held.note.reload()
            {
                held.text = text;
            }
        }
    }

    pub(crate) fn report_unsaved(&mut self, root: &mut RenderRoot) {
        self.refresh_save_error(root);
        let error = self
            .note
            .as_ref()
            .and_then(|note| note.save_error.clone())
            .or_else(|| self.away_error())
            .or_else(|| {
                self.held.iter().find_map(|held| {
                    held.note
                        .save_error
                        .as_deref()
                        .map(|error| super::notice::note_save_error(&held.note.path, error))
                })
            })
            .unwrap_or_else(|| crate::i18n::t("editor.conflictUnsaved"));
        self.notify_error(root, error);
    }
}

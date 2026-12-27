//! Live preview ↔ source mode for a note tab.

use masonry::app::RenderRoot;

use super::super::App;
use crate::ui::editor::{Mode, Smart, TextEditor};

impl App {
    /// The mode of the active note tab; books and empty tabs stay live.
    pub(in crate::app) fn editor_mode(&self) -> Mode {
        if self.tabs.active().path().is_none() {
            return Mode::Live;
        }
        self.modes
            .get(&self.tabs.active_id())
            .copied()
            .unwrap_or(self.default_mode)
    }

    /// Flip the active note between live preview and raw Markdown.
    ///
    /// From the reading view Ctrl+E goes back to live editing. The editor keeps
    /// its text and undo history; only rendering, frontmatter collapsing and
    /// embeds change.
    pub(in crate::app) fn toggle_source_mode(&mut self, root: &mut RenderRoot) {
        if self.tabs.active().path().is_none() {
            return;
        }
        self.apply_mode(root, self.editor_mode().toggled());
    }

    /// Toggle the read-only reading view for the active note.
    pub(in crate::app) fn toggle_reading_mode(&mut self, root: &mut RenderRoot) {
        if self.tabs.active().path().is_none() {
            return;
        }
        let mode = match self.editor_mode() {
            Mode::Reading => Mode::Live,
            _ => Mode::Reading,
        };
        self.apply_mode(root, mode);
    }

    /// Set the active note tab to a specific editor mode.
    pub(in crate::app) fn set_editor_mode(&mut self, root: &mut RenderRoot, mode: Mode) {
        if self.tabs.active().path().is_none() || self.editor_mode() == mode {
            return;
        }
        self.apply_mode(root, mode);
    }

    fn apply_mode(&mut self, root: &mut RenderRoot, mode: Mode) {
        self.modes.insert(self.tabs.active_id(), mode);
        if let Some(ids) = &self.note_ids {
            ids.capsule.set_mode(root, mode);
            ids.bar.set_mode(root, mode);
            let config = self.workspace.core.settings.get_config();
            let mut smart = Smart::from_config(&config);
            if mode == Mode::Reading {
                // Reading view follows Markdown: blank lines collapse regardless of the editor setting.
                smart.double_line_break = false;
            }
            ids.body.edit(root, |mut body| {
                TextEditor::set_mode(&mut body, mode);
                TextEditor::set_smart(&mut body, smart);
            });
            ids.title.edit(root, |mut title| {
                TextEditor::set_readonly(&mut title, mode == Mode::Reading)
            });
        }
        self.set_note_chrome_hidden(root, false);
        if mode == Mode::Reading {
            self.hide_keyboard();
        }
        self.sync_body(root);
        self.refresh_progress(root);
    }
}

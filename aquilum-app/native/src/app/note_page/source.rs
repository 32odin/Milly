//! Live preview ↔ source mode for a note tab.

use masonry::app::RenderRoot;

use super::super::App;
use crate::ui::editor::{Mode, TextEditor};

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
    /// The editor keeps its text and undo history; only rendering, frontmatter
    /// collapsing and embeds change.
    pub(in crate::app) fn toggle_source_mode(&mut self, root: &mut RenderRoot) {
        if self.tabs.active().path().is_none() {
            return;
        }
        let mode = self.editor_mode().toggled();
        self.modes.insert(self.tabs.active_id(), mode);
        if let Some(ids) = &self.note_ids {
            ids.body
                .edit(root, |mut body| TextEditor::set_mode(&mut body, mode));
        }
        self.sync_body(root);
    }
}

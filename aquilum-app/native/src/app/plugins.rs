//! Running plugin commands from the UI.

use masonry::app::RenderRoot;

use super::{App, Outcome};

impl App {
    /// Run a command from the note actions menu by its index in
    /// [`App::plugin_menu`] and honour the note the plugin asks to open.
    pub(in crate::app) fn run_plugin_command(
        &mut self,
        root: &mut RenderRoot,
        index: usize,
    ) -> Outcome {
        let Some(id) = self.plugin_menu.get(index).cloned() else {
            return Outcome::default();
        };
        let path = self
            .note
            .as_ref()
            .map(|note| note.path.display().to_string());
        self.plugin_host.editor_queue().set_note(path);
        self.plugin_host.speech_queue().set_context(
            self.spoken.active(),
            self.spoken.paused(),
            self.dictation.ready(),
            self.workspace.core.settings.get_config().dictation.source,
        );
        let Some(result) = self.plugin_host.run(&id) else {
            return Outcome::default();
        };
        self.apply_editor_actions(root);
        for action in self.plugin_host.speech_queue().take_actions() {
            match action {
                milly_api::SpeechAction::Toggle => self.toggle_dictation(root, "плагин"),
                milly_api::SpeechAction::Pause => {
                    if self.spoken.active() {
                        self.dictation.pause();
                    }
                }
                milly_api::SpeechAction::Resume => {
                    if self.spoken.active() {
                        self.resume_dictation(root);
                    }
                }
            }
        }
        match result {
            Ok(done) => {
                if let Some(message) = done.message {
                    report!("{message}");
                }
                if let Some(relative) = done.open
                    && let Some(scope) = self.plugin_host.vault_root()
                {
                    let title = self.open_at(root, scope.join(relative), false, None);
                    return Outcome {
                        title,
                        ..Outcome::default()
                    };
                }
                if let Some(scene) = done.scene {
                    self.open_plugin_scene(root, scene);
                }
            }
            Err(error) => report!("команда {id} не выполнена: {error}"),
        }
        Outcome::default()
    }

    /// Show a scene a plugin command returned. Plugins never touch Masonry:
    /// the neutral display list is painted by [`crate::ui::plugin_view`].
    pub(in crate::app) fn open_plugin_scene(
        &mut self,
        root: &mut RenderRoot,
        scene: milly_api::Scene,
    ) {
        let view = crate::ui::plugin_view::PluginView::new(scene);
        self.show_layer(root, view, masonry::kurbo::Point::ORIGIN, |layer| {
            super::Popup::PluginView { layer }
        });
    }

    /// Apply edits a plugin command queued against the active editor.
    fn apply_editor_actions(&mut self, root: &mut RenderRoot) {
        let edits = self.plugin_host.editor_queue().take();
        if edits.is_empty() {
            return;
        }
        let Some(ids) = &self.note_ids else {
            report!("плагин просил изменить текст, но заметка не открыта");
            return;
        };
        ids.body.edit(root, |mut editor| {
            for edit in edits {
                match edit {
                    milly_kernel::TextEdit::Insert(text) => {
                        crate::ui::editor::TextEditor::insert_text(&mut editor, &text);
                    }
                    milly_kernel::TextEdit::Replace { range, text } => {
                        // Select the range (snapped to char boundaries) and replace
                        // it, so an off-boundary or out-of-range value cannot panic.
                        let len = editor.widget.len();
                        let start = range.start.min(len);
                        let end = range.end.min(len).max(start);
                        crate::ui::editor::TextEditor::select_byte_range(&mut editor, start, end);
                        crate::ui::editor::TextEditor::insert_text(&mut editor, &text);
                    }
                }
            }
        });
    }
}

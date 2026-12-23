use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::{App, Outcome, Popup};
use crate::ui::dialog::{CaptionDialog, CaptionIds, DialogAnswer};
use crate::ui::editor::{TextAction, TextEditor};

pub(in crate::app) struct CaptionState {
    ids: CaptionIds,
    editor: WidgetId,
    start: usize,
}

impl CaptionState {
    pub(in crate::app) fn cancel(&self) -> (WidgetId, ErasedAction) {
        (self.ids.field.id(), Box::new(TextAction::Cancelled))
    }

    pub(in crate::app) fn layer(&self) -> WidgetId {
        self.ids.layer
    }
}

impl App {
    pub(in crate::app) fn open_caption_dialog(&mut self, root: &mut RenderRoot, editor: WidgetId, start: usize, caption: &str) {
        let (dialog, ids) = CaptionDialog::new(caption);
        root.add_layer(dialog, Point::ORIGIN);
        ids.field.focus_all(root);
        self.popup = Some(Popup::Caption(CaptionState { ids, editor, start }));
    }

    pub(in crate::app) fn on_caption_action(&mut self, root: &mut RenderRoot, state: CaptionState, id: WidgetId, action: &ErasedAction) -> Outcome {
        if id == state.ids.field.id() {
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Entered(text)) => {
                    let text = text.clone();
                    return self.finish_caption(root, state, Some(text));
                }
                Some(TextAction::Cancelled) => return self.finish_caption(root, state, None),
                _ => {
                    self.popup = Some(Popup::Caption(state));
                    return Outcome::default();
                }
            }
        }
        let Some(answer) = state.ids.answer(id, action) else {
            self.popup = Some(Popup::Caption(state));
            return Outcome::default();
        };
        match answer {
            DialogAnswer::Confirm => {
                let text = state.ids.field.get(root).map(|field| field.inner().text()).unwrap_or_default();
                self.finish_caption(root, state, Some(text))
            }
            DialogAnswer::Cancel | DialogAnswer::Closed => self.finish_caption(root, state, None),
        }
    }

    fn finish_caption(&mut self, root: &mut RenderRoot, state: CaptionState, text: Option<String>) -> Outcome {
        self.popup = None;
        crate::ui::dialog::close(root, state.ids.layer);
        if root.has_widget(state.editor) {
            root.focus_on(Some(state.editor));
            if let Some(text) = text {
                root.edit_widget(state.editor, |mut widget| {
                    if let Some(mut editor) = widget.try_downcast::<TextEditor>() {
                        TextEditor::set_media_caption(&mut editor, state.start, &text);
                    }
                });
            }
        }
        Outcome::default()
    }
}

use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::{CardSize, DialogAnswer, Modal, action_footer, card, header};
use crate::i18n::t;
use crate::ui::editor::{TextEditor, rename_editor};
use crate::ui::handle::Handle;
use crate::ui::icons;
use crate::ui::settings::controls::InputBox;
use crate::ui::style;
use crate::ui::text::TextRole;
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, Label, Pressed, TextButton, Variant};

const INPUT_WIDTH: f64 = size::CONFIRM_DIALOG_WIDTH - size::SPACE_24 * 2.0;

/// Small dialog that edits the caption of one image block.
pub struct CaptionDialog;

impl CaptionDialog {
    pub fn new(caption: &str) -> (NewWidget<Modal>, CaptionIds) {
        let title = t("editor.captionTitle");
        let close = NewWidget::new(IconButton::new(icons::X, t("common.close")));
        let close_id = close.id();
        let head = header(&title, Some(close));
        let field = rename_editor(caption, style::FIELD);
        let field_handle = Handle::of(&field);
        let input = InputBox::new(field, INPUT_WIDTH);
        let hint = NewWidget::new(Label::role(&t("editor.captionHint"), TextRole::Description));
        let content = NewWidget::new(
            Flex::column()
                .cross_axis_alignment(CrossAxisAlignment::Stretch)
                .with_fixed(input)
                .with_fixed(hint),
        )
        .with_props(
            PropertySet::new()
                .with(Gap::new(Length::px(size::SPACE_8)))
                .with(Padding::all(Length::px(size::SPACE_24))),
        );
        let cancel = NewWidget::new(TextButton::new(t("common.cancel"), Variant::Ghost));
        let confirm = NewWidget::new(TextButton::new(t("common.save"), Variant::Primary));
        let (cancel_id, confirm_id) = (cancel.id(), confirm.id());
        let footer = action_footer(cancel, confirm);
        let dialog = Modal::new(card(head, content, footer), &title, CardSize::Fit(size::CONFIRM_DIALOG_WIDTH), Role::Dialog, false);
        let dialog = Modal::describe(dialog, &t("editor.captionHint"));
        let ids = CaptionIds {
            layer: dialog.id(),
            field: field_handle,
            cancel: cancel_id,
            confirm: confirm_id,
            close: close_id,
        };
        (dialog, ids)
    }
}

pub struct CaptionIds {
    pub layer: WidgetId,
    pub field: Handle<TextEditor>,
    cancel: WidgetId,
    confirm: WidgetId,
    close: WidgetId,
}

impl CaptionIds {
    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        if let Some(answer) = super::layer_answer(self.layer, id, action) {
            return answer;
        }
        action.downcast_ref::<Pressed>()?;
        if id == self.close || id == self.cancel {
            Some(DialogAnswer::Cancel)
        } else if id == self.confirm {
            Some(DialogAnswer::Confirm)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme;

    #[test]
    fn caption_dialog_maps_buttons_and_keeps_the_initial_text() {
        let _theme = theme::test_lock();
        let (dialog, ids) = CaptionDialog::new("Old caption");
        let (mut root, _signals) = crate::test_dir::watched(dialog.erased(), 400, 200);
        let _ = root.redraw();
        assert_eq!(ids.field.get(&root).unwrap().inner().text(), "Old caption");
        let pressed = ErasedAction::from(Box::new(Pressed));
        assert_eq!(ids.answer(ids.layer, &ErasedAction::from(Box::new(DialogAnswer::Cancel))), Some(DialogAnswer::Cancel));
        assert_eq!(ids.answer(ids.close, &pressed), Some(DialogAnswer::Cancel));
        assert_eq!(ids.answer(ids.cancel, &pressed), Some(DialogAnswer::Cancel));
        assert_eq!(ids.answer(ids.confirm, &pressed), Some(DialogAnswer::Confirm));
        assert_eq!(ids.answer(ids.layer, &ErasedAction::from(Box::new(DialogAnswer::Closed))), None);
    }
}

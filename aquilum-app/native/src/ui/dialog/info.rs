use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::Padding;
use masonry::widgets::Flex;

use super::{CardSize, DialogAnswer, Modal, card, header};
use crate::i18n::t;
use crate::ui::icons;
use crate::ui::text::TextRole;
use crate::ui::tokens::size;
use crate::ui::widgets::{IconButton, Label, Pressed, TextButton, Variant};

/// One-action dialog for informational messages and non-destructive errors:
/// a title with a header close affordance, a message and one primary action
/// (close/retry/download). Destructive choices use `ConfirmDialog` instead.
pub struct InfoDialog;

impl InfoDialog {
    pub fn new(title: &str, message: &str, action_label: &str) -> (NewWidget<Modal>, InfoIds) {
        Self::build(title, message, action_label, false)
    }

    pub fn error(title: &str, message: &str, action_label: &str) -> (NewWidget<Modal>, InfoIds) {
        Self::build(title, message, action_label, true)
    }

    fn build(title: &str, message: &str, action_label: &str, error: bool) -> (NewWidget<Modal>, InfoIds) {
        let message_text = message;
        let close = NewWidget::new(IconButton::new(icons::X, t("common.close")));
        let close_id = close.id();
        let head = header(title, Some(close));
        let role = if error { TextRole::Error } else { TextRole::Description };
        let message = NewWidget::new(Label::role(message, role).selectable());
        let content = NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(message))
            .with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_24))));
        let action = NewWidget::new(TextButton::new(action_label, Variant::Primary));
        let action_id = action.id();
        let footer = NewWidget::new(Flex::row().main_axis_alignment(MainAxisAlignment::End).with_fixed(action))
            .with_props(PropertySet::new().with(Padding::all(Length::px(size::DIALOG_PADDING))));
        let modal_role = if error { Role::AlertDialog } else { Role::Dialog };
        let dialog = Modal::new(card(head, content, footer), title, CardSize::Fit(size::CONFIRM_DIALOG_WIDTH), modal_role, true);
        let dialog = Modal::describe(dialog, message_text);
        let ids = InfoIds { layer: dialog.id(), close: close_id, action: action_id };
        (dialog, ids)
    }
}

pub struct InfoIds {
    pub layer: WidgetId,
    close: WidgetId,
    action: WidgetId,
}

impl InfoIds {
    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        if let Some(answer) = super::layer_answer(self.layer, id, action) {
            return answer;
        }
        action.downcast_ref::<Pressed>()?;
        if id == self.close {
            Some(DialogAnswer::Cancel)
        } else if id == self.action {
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
    fn info_dialog_maps_header_close_to_cancel_and_the_single_action_to_confirm() {
        let _theme = theme::test_lock();
        let (dialog, ids) = InfoDialog::new("Info", "Message", "Retry");
        let pressed = ErasedAction::from(Box::new(Pressed));
        assert_eq!(ids.answer(ids.layer, &ErasedAction::from(Box::new(DialogAnswer::Cancel))), Some(DialogAnswer::Cancel));
        assert_eq!(ids.answer(ids.close, &pressed), Some(DialogAnswer::Cancel));
        assert_eq!(ids.answer(ids.action, &pressed), Some(DialogAnswer::Confirm));
        assert_eq!(ids.answer(ids.layer, &ErasedAction::from(Box::new(DialogAnswer::Closed))), None);
        assert_eq!(ids.layer, dialog.id());
        assert_eq!(dialog.widget.title, "Info");
        assert_eq!(dialog.widget.description, "Message");
        assert!(matches!(dialog.widget.role, Role::Dialog));
        let (error, _) = InfoDialog::error("Error", "Message", "Retry");
        assert_eq!(error.widget.title, "Error");
        assert!(matches!(error.widget.role, Role::AlertDialog));
    }
}

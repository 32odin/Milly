use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::{CardSize, DialogAnswer, Modal, card, header};
use crate::ui::text::TextRole;
use crate::ui::tokens::size;
use crate::ui::widgets::{Label, Pressed, TextButton, Variant};

pub struct ConfirmDialog;

impl ConfirmDialog {
    pub fn new(title: &str, description: &str, cancel_label: &str, confirm_label: &str) -> (NewWidget<Modal>, DialogIds) {
        Self::with_variant(title, description, cancel_label, confirm_label, Variant::Primary)
    }

    /// Destructive confirmation (delete, wipe, rollback, clear): the confirm
    /// button uses the danger fill instead of the accent one.
    pub fn danger(title: &str, description: &str, cancel_label: &str, confirm_label: &str) -> (NewWidget<Modal>, DialogIds) {
        Self::with_variant(title, description, cancel_label, confirm_label, Variant::Danger)
    }

    fn with_variant(title: &str, description: &str, cancel_label: &str, confirm_label: &str, variant: Variant) -> (NewWidget<Modal>, DialogIds) {
        let header = header(title, None::<NewWidget<Flex>>);
        let description_text = description;
        let description = NewWidget::new(Label::role(description, TextRole::Description).selectable());
        let content = NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(description))
            .with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_24))));
        let cancel = NewWidget::new(TextButton::new(cancel_label, Variant::Ghost));
        let confirm = NewWidget::new(TextButton::new(confirm_label, variant));
        let (cancel_id, confirm_id) = (cancel.id(), confirm.id());
        let footer = NewWidget::new(
            Flex::row().main_axis_alignment(MainAxisAlignment::End).with_fixed(cancel).with_fixed(confirm),
        )
        .with_props(
            PropertySet::new()
                .with(Gap::new(Length::px(size::DIALOG_GAP)))
                .with(Padding::all(Length::px(size::DIALOG_PADDING))),
        );
        // A destructive dialog must never be confirmed by a stray Enter on the
        // modal layer: only an explicitly focused confirm button can do that.
        let enter_confirms = variant != Variant::Danger;
        let dialog = Modal::new(card(header, content, footer), title, CardSize::Fit(size::CONFIRM_DIALOG_WIDTH), Role::AlertDialog, enter_confirms);
        let dialog = Modal::describe(dialog, description_text);
        let ids = DialogIds::of(&dialog, (cancel_id, confirm_id));
        (dialog, ids)
    }
}

pub struct DialogIds {
    pub layer: WidgetId,
    cancel: WidgetId,
    confirm: WidgetId,
}

impl DialogIds {
    pub fn of(dialog: &NewWidget<Modal>, inner: (WidgetId, WidgetId)) -> Self {
        DialogIds { layer: dialog.id(), cancel: inner.0, confirm: inner.1 }
    }

    pub fn with(layer: WidgetId, cancel: WidgetId, confirm: WidgetId) -> Self {
        DialogIds { layer, cancel, confirm }
    }

    /// Safe initial focus for confirmation dialogs: Enter activates Cancel,
    /// never a destructive confirmation.
    pub fn cancel(&self) -> WidgetId {
        self.cancel
    }

    #[cfg(test)]
    pub fn confirm(&self) -> WidgetId {
        self.confirm
    }

    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        if let Some(answer) = super::layer_answer(self.layer, id, action) {
            return answer;
        }
        action.downcast_ref::<Pressed>()?;
        if id == self.confirm {
            Some(DialogAnswer::Confirm)
        } else if id == self.cancel {
            Some(DialogAnswer::Cancel)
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
    fn danger_confirm_dialogs_never_confirm_from_the_modal_layer() {
        let _theme = theme::test_lock();
        let (danger, ids) = ConfirmDialog::danger("Delete", "Body", "Cancel", "Delete");
        assert_eq!(danger.widget.description, "Body", "the dialog body is exposed to accessibility");
        assert!(!danger.widget.enter_confirms, "Enter on the danger modal layer must not confirm");
        assert_eq!(ids.cancel(), ids.cancel);
        assert_ne!(ids.cancel(), ids.confirm(), "cancel and confirm are distinct targets");
        assert!(matches!(danger.widget.role, Role::AlertDialog));
        let (normal, _) = ConfirmDialog::new("Continue", "Body", "Cancel", "Continue");
        assert!(normal.widget.enter_confirms, "non-destructive confirmations keep Enter on the layer");
    }
}

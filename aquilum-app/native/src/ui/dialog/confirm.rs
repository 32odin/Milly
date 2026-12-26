use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::Padding;
use masonry::widgets::Flex;

use super::{CardSize, DialogAnswer, Modal, action_footer, action_footer_buttons, card, header};
use crate::ui::text::TextRole;
use crate::ui::tokens::size;
use crate::ui::widgets::{Label, Pressed, TextButton, Variant};

fn content(description: &str) -> NewWidget<Flex> {
    let description = NewWidget::new(Label::role(description, TextRole::Description).selectable());
    NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(description))
        .with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_24))))
}

fn shell(title: &str, description: &str, cancel_label: &str) -> (NewWidget<Flex>, NewWidget<Flex>, NewWidget<TextButton>, WidgetId) {
    let header = header(title, None::<NewWidget<Flex>>);
    let content = content(description);
    let cancel = NewWidget::new(TextButton::new(cancel_label, Variant::Ghost));
    let cancel_id = cancel.id();
    (header, content, cancel, cancel_id)
}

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
        let (header, content, cancel, cancel_id) = shell(title, description, cancel_label);
        let confirm = NewWidget::new(TextButton::new(confirm_label, variant));
        let confirm_id = confirm.id();
        let footer = action_footer(cancel, confirm);
        // A destructive dialog must never be confirmed by a stray Enter on the
        // modal layer: only an explicitly focused confirm button can do that.
        let enter_confirms = variant != Variant::Danger;
        let dialog = Modal::new(card(header, content, footer), title, CardSize::Fit(size::CONFIRM_DIALOG_WIDTH), Role::AlertDialog, enter_confirms);
        let dialog = Modal::describe(dialog, description);
        let ids = DialogIds::of(&dialog, (cancel_id, confirm_id));
        (dialog, ids)
    }
}

/// Non-destructive two-way choice with a safe Cancel: used when a user action
/// has two valid destinations (for example open a vault here or in a new
/// window). The dialog never confirms from the backdrop or the modal layer;
/// an explicit action button must be focused and activated.
pub struct ChoiceDialog;

impl ChoiceDialog {
    pub fn new(title: &str, description: &str, cancel_label: &str, primary_label: &str, alternate_label: &str) -> (NewWidget<Modal>, ChoiceIds) {
        let (header, content, cancel, cancel_id) = shell(title, description, cancel_label);
        let alternate = NewWidget::new(TextButton::new(alternate_label, Variant::Secondary));
        let primary = NewWidget::new(TextButton::new(primary_label, Variant::Primary));
        let (primary_id, alternate_id) = (primary.id(), alternate.id());
        let footer = action_footer_buttons([cancel, alternate, primary]);
        let dialog = Modal::new(card(header, content, footer), title, CardSize::Fit(size::CHOICE_DIALOG_WIDTH), Role::AlertDialog, false);
        let dialog = Modal::describe(dialog, description);
        let ids = ChoiceIds::of(&dialog, (cancel_id, primary_id, alternate_id));
        (dialog, ids)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChoiceAnswer {
    Primary,
    Alternate,
    Cancel,
}

pub struct ChoiceIds {
    pub layer: WidgetId,
    cancel: WidgetId,
    primary: WidgetId,
    alternate: WidgetId,
}

impl ChoiceIds {
    pub fn of(dialog: &NewWidget<Modal>, inner: (WidgetId, WidgetId, WidgetId)) -> Self {
        ChoiceIds { layer: dialog.id(), cancel: inner.0, primary: inner.1, alternate: inner.2 }
    }

    /// Safe initial focus: Enter cancels instead of choosing a destination.
    pub fn cancel(&self) -> WidgetId {
        self.cancel
    }

    #[cfg(test)]
    pub fn primary(&self) -> WidgetId {
        self.primary
    }

    #[cfg(test)]
    pub fn alternate(&self) -> WidgetId {
        self.alternate
    }

    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<ChoiceAnswer> {
        if let Some(answer) = super::layer_answer(self.layer, id, action) {
            return answer.map(|answer| match answer {
                DialogAnswer::Confirm => ChoiceAnswer::Primary,
                DialogAnswer::Cancel | DialogAnswer::Closed => ChoiceAnswer::Cancel,
            });
        }
        action.downcast_ref::<Pressed>()?;
        if id == self.primary {
            Some(ChoiceAnswer::Primary)
        } else if id == self.alternate {
            Some(ChoiceAnswer::Alternate)
        } else if id == self.cancel {
            Some(ChoiceAnswer::Cancel)
        } else {
            None
        }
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

    #[test]
    fn choice_dialogs_require_an_explicit_action_and_route_both_choices() {
        let _theme = theme::test_lock();
        let (choice, ids) = ChoiceDialog::new("Open base?", "Choose a window", "Cancel", "Here", "New window");
        assert_eq!(choice.widget.description, "Choose a window");
        assert!(!choice.widget.enter_confirms, "Enter on the modal layer must not choose a destination");
        assert!(matches!(choice.widget.role, Role::AlertDialog));
        let pressed = ErasedAction::from(Box::new(Pressed));
        let layer_cancel = ErasedAction::from(Box::new(DialogAnswer::Cancel));
        let layer_closed = ErasedAction::from(Box::new(DialogAnswer::Closed));
        assert_eq!(ids.answer(ids.layer, &layer_cancel), Some(ChoiceAnswer::Cancel));
        assert_eq!(ids.answer(ids.layer, &layer_closed), None);
        assert_eq!(ids.answer(ids.cancel(), &pressed), Some(ChoiceAnswer::Cancel));
        assert_eq!(ids.answer(ids.primary(), &pressed), Some(ChoiceAnswer::Primary));
        assert_eq!(ids.answer(ids.alternate(), &pressed), Some(ChoiceAnswer::Alternate));
        assert_eq!(ids.answer(ids.primary, &ErasedAction::from(Box::new(DialogAnswer::Cancel))), None);
    }
}

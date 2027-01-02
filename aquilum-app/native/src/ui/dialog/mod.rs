mod caption;
mod confirm;
mod diff;
mod grip;
mod info;
mod modal;
mod widget;

use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, Widget, WidgetId, WidgetPod};
use masonry::imaging::Painter;
use masonry::kurbo::{Rect, RoundedRect, Size, Stroke, Vec2};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::text;
use super::tokens::{Theme, number, size};
use super::widgets::{Intro, Rule, TextButton, spaced};

pub use caption::{CaptionDialog, CaptionIds};
pub use confirm::{ChoiceAnswer, ChoiceDialog, ChoiceIds, ConfirmDialog, DialogIds};
pub use diff::{
    dialog as mcp_diff_dialog, description as mcp_confirmation_description, McpReview,
};
pub use grip::{DialogMoved, WindowDragArea};
pub use info::{InfoDialog, InfoIds};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DialogAnswer {
    Confirm,
    Cancel,
    Closed,
}

/// Answer submitted directly on the dialog layer (Esc/backdrop/enter);
/// `Some(None)` means the layer handled it without a Confirm/Cancel answer.
pub(crate) fn layer_answer(layer: WidgetId, id: WidgetId, action: &ErasedAction) -> Option<Option<DialogAnswer>> {
    (id == layer).then(|| {
        action
            .downcast_ref::<DialogAnswer>()
            .copied()
            .filter(|answer| *answer != DialogAnswer::Closed)
    })
}

/// Shared answer routing for dialogs with a header close button and one
/// dismissing footer button: layer answers pass through, both buttons cancel.
pub(crate) fn close_answer(layer: WidgetId, close: WidgetId, done: WidgetId, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
    if let Some(answer) = layer_answer(layer, id, action) {
        return answer;
    }
    action.downcast_ref::<crate::ui::widgets::Pressed>()?;
    (id == close || id == done).then_some(DialogAnswer::Cancel)
}

#[derive(Clone, Copy)]
pub enum CardSize {
    Fit(f64),
    Window(fn(Size) -> Size),
    Anchored(fn(Size) -> Size),
    /// Fill the whole OS window (desktop settings window).
    Fill,
}

pub struct Modal {
    card: WidgetPod<Flex>,
    title: String,
    description: String,
    size: CardSize,
    role: Role,
    enter_confirms: bool,
    card_rect: Rect,
    intro: Intro,
    closing: bool,
    floating: bool,
    offset: Vec2,
    id: crate::render::fade::LayerId,
}

/// Shared window-sized dialog card: almost the full window on desktop and a
/// tall sheet on compact screens.
pub fn window_card_size(room: Size) -> Size {
    let window = Size::new(room.width + size::SPACE_32, room.height + size::SPACE_32);
    if crate::interface::WidthClass::of(window.width) == crate::interface::WidthClass::Compact {
        return Size::new(window.width, (window.height * number::DIALOG_COMPACT_HEIGHT_RATIO).min(room.height));
    }
    Size::new(
        room.width.min(window.width * number::DIALOG_WINDOW_WIDTH_RATIO).min(size::DIALOG_WINDOW_MAX_WIDTH),
        (window.height * number::DIALOG_WINDOW_HEIGHT_RATIO)
            .min(size::DIALOG_WINDOW_MAX_HEIGHT)
            .min(room.height),
    )
}

/// Shared padded scroll body used by window-sized dialogs.
pub fn window_body_padding() -> masonry::properties::Padding {
    masonry::properties::Padding {
        left: Length::px(size::SPACE_24),
        right: Length::px(size::SPACE_24),
        top: Length::px(size::SPACE_16),
        bottom: Length::px(size::SPACE_24),
    }
}

/// Shared footer padding used by window-sized dialogs.
pub fn window_footer_padding() -> masonry::properties::Padding {
    masonry::properties::Padding::all(Length::px(size::DIALOG_PADDING))
}

pub fn header(title: &str, close: Option<NewWidget<impl Widget>>) -> NewWidget<Flex> {
    header_with(NewWidget::new(text::heading(title)), None::<NewWidget<Flex>>, close)
}

fn header_row<T: Widget, L: Widget, C: Widget>(title: NewWidget<T>, leading: Option<NewWidget<L>>, close: Option<NewWidget<C>>) -> Flex {
    let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    if let Some(leading) = leading {
        row = row.with_fixed(leading);
    }
    row = row.with(title, 1.0);
    if let Some(close) = close {
        row = row.with_fixed(close);
    }
    row
}

/// Shared dialog header row: optional leading control, heading title and
/// optional trailing close button with the same padding/gap everywhere.
pub fn header_with<T: Widget, L: Widget, C: Widget>(title: NewWidget<T>, leading: Option<NewWidget<L>>, close: Option<NewWidget<C>>) -> NewWidget<Flex> {
    spaced(header_row(title, leading, close), size::GAP_XL, size::DIALOG_PADDING)
}

/// Dialog header with tighter vertical padding for embedded settings panes.
pub(crate) fn header_with_vertical_padding<T: Widget, L: Widget, C: Widget>(
    title: NewWidget<T>,
    leading: Option<NewWidget<L>>,
    close: Option<NewWidget<C>>,
    vertical: f64,
) -> NewWidget<Flex> {
    NewWidget::new(header_row(title, leading, close)).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::GAP_XL)))
            .with(Padding {
                top: Length::px(vertical),
                bottom: Length::px(vertical),
                left: Length::px(size::DIALOG_PADDING),
                right: Length::px(size::DIALOG_PADDING),
            }),
    )
}

/// Shared dialog card chrome: radius, floating shadow, fill and 1px inner border.
pub fn paint_card(painter: &mut Painter<'_>, rect: Rect, t: &Theme) {
    let shape = RoundedRect::from_rect(rect, size::DIALOG_RADIUS);
    super::menu::box_shadow(painter, shape, t.dialog_shadow);
    painter.fill(shape, t.dialog_bg).draw();
    let border = super::style::inside_border(rect, size::DIALOG_RADIUS);
    painter.stroke(&border, &Stroke::new(size::BORDER_1), t.dialog_border).draw();
}

pub fn ruled(head: NewWidget<impl Widget + ?Sized>) -> Flex {
    Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(head).with_fixed(Rule::divider())
}

pub fn card(head: NewWidget<impl Widget + ?Sized>, body: NewWidget<impl Widget + ?Sized>, footer: NewWidget<impl Widget + ?Sized>) -> NewWidget<Flex> {
    NewWidget::new(ruled(head).with(body, 1.0).with_fixed(Rule::divider()).with_fixed(footer))
}

pub fn close(root: &mut masonry::app::RenderRoot, layer: WidgetId) {
    root.edit_widget(layer, |mut widget| Modal::close(&mut widget.downcast()));
}

/// Shared right-aligned action footer for compact dialogs (Cancel + action,
/// or Cancel + secondary + primary for a two-way choice).
pub(super) fn action_footer_buttons(buttons: impl IntoIterator<Item = NewWidget<TextButton>>) -> NewWidget<Flex> {
    let mut row = Flex::row().main_axis_alignment(MainAxisAlignment::End);
    for button in buttons {
        row = row.with_fixed(button);
    }
    NewWidget::new(row).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::DIALOG_GAP)))
            .with(Padding::all(Length::px(size::DIALOG_PADDING))),
    )
}

pub(super) fn action_footer(cancel: NewWidget<TextButton>, confirm: NewWidget<TextButton>) -> NewWidget<Flex> {
    action_footer_buttons([cancel, confirm])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::icons;
    use crate::ui::theme;
    use crate::ui::widgets::IconButton;

    #[test]
    fn window_card_size_respects_component_tokens() {
        let desktop = window_card_size(Size::new(1200.0, 900.0));
        assert!(desktop.width <= size::DIALOG_WINDOW_MAX_WIDTH);
        assert!(desktop.height <= size::DIALOG_WINDOW_MAX_HEIGHT);
        let narrow = Size::new(360.0, 700.0);
        let sheet = window_card_size(narrow);
        assert_eq!(sheet.width, narrow.width + size::SPACE_32);
        assert!(sheet.height <= narrow.height);
    }

    #[test]
    fn dialog_header_with_places_leading_and_close_around_the_title() {
        let _theme = theme::test_lock();
        let leading = NewWidget::new(IconButton::new(icons::ARROW_LEFT, "back"));
        let close = NewWidget::new(IconButton::new(icons::X, "close"));
        let (lead_id, close_id) = (leading.id(), close.id());
        let title = NewWidget::new(text::heading("Title"));
        let title_id = title.id();
        let header = header_with(title, Some(leading), Some(close));
        let (mut root, _signals) = crate::test_dir::watched(header.erased(), 400, 80);
        let _ = root.redraw();
        let bounds = |id| root.get_widget(id).unwrap().ctx().bounding_box();
        let (lead, title, close) = (bounds(lead_id), bounds(title_id), bounds(close_id));
        assert_eq!(lead.x0, size::DIALOG_PADDING, "leading control uses the shared header padding");
        assert_eq!(400.0 - close.x1, size::DIALOG_PADDING, "close control uses the shared header padding");
        assert_eq!(title.x0, lead.x1 + size::GAP_XL, "title follows the leading control with the shared gap");
        assert_eq!(close.x0, title.x1 + size::GAP_XL, "close follows the title with the shared gap");
        assert_eq!(lead.center().y, close.center().y, "header controls share one vertical centre");
    }
}

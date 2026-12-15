use masonry::core::{NewWidget, PropertySet};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::style;
use super::text::{TextRole, label};
use super::tokens::{number, size};
use super::widgets::{Label, Leading};

pub fn notice(text: &str, actions: impl FnOnce(Flex) -> Flex) -> NewWidget<Flex> {
    let text = label(text, |t| t.text_primary, None, Leading::Times(number::FONT_LINE_HEIGHT_NORMAL as f32));
    bar(text, actions)
}

/// Error variant of the notice channel: the same card and actions, with the
/// readable danger text role used by inline errors.
pub fn error(text: &str, actions: impl FnOnce(Flex) -> Flex) -> NewWidget<Flex> {
    let text = NewWidget::new(Label::role(text, TextRole::Error));
    bar(text, actions)
}

fn bar(text: NewWidget<Label>, actions: impl FnOnce(Flex) -> Flex) -> NewWidget<Flex> {
    let row = actions(Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(text, 1.0));
    let props = PropertySet::new().with(Padding::from_vh(Length::px(size::SPACE_8), Length::px(size::SPACE_12))).with(Gap::new(Length::px(size::SPACE_8)));
    NewWidget::new(row).with_props(props).with_class(style::CARD)
}

use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use crate::ui::keymap::{self, Command, Scope};
use masonry::kurbo::Size;
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{CornerRadius, Gap, Padding};
use masonry::widgets::Flex;

use super::card::{CardKind, ResultCard};
use crate::i18n::t;
use crate::ui::handle::Handle;
use crate::ui::icons::{self, Icon};
use crate::ui::scroll::ScrollArea;
use crate::ui::style;
use crate::ui::text::TextRole;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{IconButton, IconView, Label, MaxWidth, kbd};

pub fn empty_state(icon: Icon, title: &str, description: &str) -> NewWidget<Flex> {
    empty_state_with(icon, title, Some(description), None)
}

pub fn empty_state_with(icon: Icon, title: &str, description: Option<&str>, action: Option<NewWidget<dyn Widget>>) -> NewWidget<Flex> {
    empty_state_guided(icon, title, description, &[], action)
}

pub fn empty_state_guided(
    icon: Icon,
    title: &str,
    description: Option<&str>,
    tips: &[String],
    action: Option<NewWidget<dyn Widget>>,
) -> NewWidget<Flex> {
    let mut copy = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(centered(title, TextRole::Label));
    if let Some(description) = description {
        copy = copy.with_fixed(centered(description, TextRole::Description));
    }
    if !tips.is_empty() {
        copy = copy.with_fixed(guide(tips));
    }
    let copy = NewWidget::new(copy).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));
    let width = if tips.is_empty() { size::EMPTY_STATE_WIDTH } else { size::EMPTY_STATE_GUIDE_WIDTH };
    let mut column = Flex::column()
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(IconView::new(icon, size::EMPTY_STATE_ICON_CONTAINER, size::EMPTY_STATE_ICON_SIZE, number::EMPTY_STATE_ICON_STROKE, |t| t.icon_muted))
        .with_fixed(MaxWidth::new(copy, width));
    if let Some(action) = action {
        column = column.with_fixed(action);
    }
    let props = if tips.is_empty() {
        crate::ui::widgets::empty_state_props(Length::ZERO)
    } else {
        PropertySet::new()
            .with(Gap::new(Length::px(size::SPACE_8)))
            .with(Padding::from_vh(Length::px(size::SPACE_16), Length::ZERO))
    };
    NewWidget::new(column).with_props(props)
}

fn guide(tips: &[String]) -> NewWidget<Flex> {
    let mut column = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(NewWidget::new(Label::role(&t("emptyState.whatCanDo"), TextRole::Label)));
    for tip in tips {
        let bullet = NewWidget::new(Label::role("•", TextRole::Description));
        let text = NewWidget::new(Label::role(tip, TextRole::Description));
        let row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Start).with_fixed(bullet).with(text, 1.0);
        column = column.with_fixed(NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8)))));
    }
    NewWidget::new(column)
        .with_props(
            PropertySet::new()
                .with(Gap::new(Length::px(size::GAP_XS)))
                .with(Padding::all(Length::px(size::GAP_LG)))
                .with(CornerRadius { radius: Length::px(size::RADIUS_XL) }),
        )
        .with_class(style::CARD)
}

fn centered(text: &str, role: TextRole) -> NewWidget<Label> {
    NewWidget::new(Label::role(text, role).centered())
}

fn hint(keys: &str, text: &str) -> NewWidget<Flex> {
    let label = Label::role(text, TextRole::Caption).nowrap();
    let row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(kbd(keys, size::SPACE_2, |t| t.search_key_hint_color)).with_fixed(NewWidget::new(label));
    NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))))
}

fn hints(list: &[(String, String)]) -> (NewWidget<Flex>, WidgetId) {
    let mut row = Flex::row().main_axis_alignment(MainAxisAlignment::Center).cross_axis_alignment(CrossAxisAlignment::Center);
    for (keys, text) in list {
        row = row.with_fixed(hint(keys, text));
    }
    let hints = NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_12))));
    let close = NewWidget::new(IconButton::new(icons::X, t("common.close")).small());
    let close_id = close.id();
    let row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(hints, 1.0).with_fixed(close);
    let row = NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_12))).with(Padding::all(Length::px(size::DIALOG_PADDING))));
    (row, close_id)
}

fn key(command: Command) -> String {
    keymap::label(Scope::List, command)
}

fn arrows() -> String {
    format!("{} {}", key(Command::ListPrevious), key(Command::ListNext))
}

fn keyed_footer(show_keys: bool, build: impl FnOnce() -> Vec<(String, String)>) -> (NewWidget<Flex>, WidgetId) {
    let list = if show_keys { build() } else { Vec::new() };
    hints(&list)
}

fn nav_hint() -> (String, String) {
    (arrows(), t("search.navigate"))
}

fn open_hint(label: &str) -> (String, String) {
    (key(Command::ListOpen), t(label))
}

fn close_hint(label: &str) -> (String, String) {
    (keymap::label(Scope::Dialog, Command::Close), t(label))
}

pub fn footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || {
        vec![
            nav_hint(),
            open_hint("search.open"),
            (key(Command::ListOpenInNewTab), t("search.newPane")),
            (key(Command::ListCreate), t("search.create")),
        ]
    })
}

pub fn files_footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || {
        vec![
            nav_hint(),
            open_hint("search.open"),
            (key(Command::ListOpenInNewTab), t("search.newPane")),
        ]
    })
}

pub fn replace_footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || vec![open_hint("replaceInFolder.apply"), close_hint("templateDialog.close")])
}

pub fn template_footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || {
        vec![nav_hint(), open_hint("search.open"), close_hint("templateDialog.close")]
    })
}

pub fn command_footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || {
        vec![nav_hint(), open_hint("commandPalette.run"), close_hint("commandPalette.close")]
    })
}

pub fn shortcuts_footer(show_keys: bool) -> (NewWidget<Flex>, WidgetId) {
    keyed_footer(show_keys, || vec![nav_hint(), close_hint("shortcutsSheet.close")])
}

pub fn card_size(room: Size) -> Size {
    let window_height = room.height + size::SPACE_32;
    Size::new(room.width.min(size::SEARCH_WIDTH), (window_height * number::SEARCH_HEIGHT_RATIO).min(room.height))
}

pub fn list_column(column: Flex) -> NewWidget<Flex> {
    NewWidget::new(column).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_6))).with(Padding {
        top: Length::px(size::SPACE_8),
        bottom: Length::px(size::SPACE_8),
        left: Length::px(size::SPACE_8),
        right: Length::px(size::SPACE_4),
    }))
}

pub fn results_list(cards: Vec<NewWidget<ResultCard>>) -> (NewWidget<Flex>, Vec<WidgetId>) {
    let ids = cards.iter().map(NewWidget::id).collect();
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for card in cards {
        column = column.with_fixed(card);
    }
    (list_column(column), ids)
}

pub fn scrolled_results(widgets: Vec<NewWidget<ResultCard>>) -> (NewWidget<ScrollArea<Flex>>, Vec<WidgetId>, Handle<ScrollArea<Flex>>) {
    let (list, ids) = results_list(widgets);
    let area = NewWidget::new(ScrollArea::new(list));
    let handle = Handle::of(&area);
    (area, ids, handle)
}

pub fn finish_list(widgets: Vec<NewWidget<ResultCard>>, cards: &mut Vec<WidgetId>, list: &mut Option<Handle<ScrollArea<Flex>>>) -> NewWidget<dyn Widget> {
    let (area, ids, handle) = scrolled_results(widgets);
    *cards = ids;
    *list = (!cards.is_empty()).then_some(handle);
    area.erased()
}

pub fn offset_of(kind: CardKind, index: usize) -> (f64, f64) {
    let top = size::SPACE_8 + index as f64 * (kind.height() + size::SPACE_6);
    (top, top + kind.height())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_card_size_follows_component_tokens() {
        let room = Size::new(900.0, 500.0);
        let card = card_size(room);
        assert!(card.width <= size::SEARCH_WIDTH);
        let expected = ((room.height + size::SPACE_32) * number::SEARCH_HEIGHT_RATIO).min(room.height);
        assert!((card.height - expected).abs() < 0.01);
    }
}

//! Панель поиска по заметке (`PageSearchBar.tsx`): поле со счётчиком и кнопки переходов.

use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;
use masonry::core::PropertySet;

use super::editor::TextEditor;
use super::handle::Handle;
use super::icons;
use super::search::{self, Placeholder};
use super::settings::controls::InputBox;
use super::tokens::{number, size};
use super::widgets::{ControlSize, IconButton, IconView, Label, TextButton, Variant};
use crate::i18n::t;

pub struct FindBar {
    pub field: Handle<TextEditor>,
    pub placeholder: Handle<Placeholder>,
    pub counter: Handle<Label>,
    pub regex: bool,
    pub regex_toggle: WidgetId,
    pub prev: WidgetId,
    pub next: WidgetId,
    pub all: WidgetId,
    pub close: WidgetId,
    pub replace: Handle<TextEditor>,
    pub replace_placeholder: Handle<Placeholder>,
    pub replace_button: WidgetId,
    pub replace_all: WidgetId,
}

fn field_input(hint: String, trailing: Option<NewWidget<dyn Widget>>) -> (NewWidget<InputBox<Flex>>, Handle<TextEditor>, Handle<Placeholder>) {
    let (placeholder, field, placeholder_handle) = search::field("", hint, size::INPUT_CONTENT_HEIGHT);
    let glyph = ControlSize::M.fit().field_icon();
    let icon = IconView::new(icons::SEARCH, glyph, glyph, number::FIELD_ICON_STROKE, |t| t.icon_secondary);
    let input = InputBox::new(search::input_row(icon, placeholder, trailing), size::PAGE_SEARCH_MAX_WIDTH);
    (input, field, placeholder_handle)
}

pub fn find_bar() -> (NewWidget<dyn Widget>, FindBar) {
    let counter = NewWidget::new(Label::new("0/0", |t| t.text_tertiary).nowrap());
    let counter_handle = Handle::of(&counter);
    let regex = NewWidget::new(TextButton::new(t("search.regex"), Variant::Secondary).pressed(false));
    let regex_toggle = regex.id();
    let trailing = Flex::row().with_fixed(regex).with_fixed(counter);
    let trailing = NewWidget::new(trailing).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))));
    let (input, field, placeholder_handle) = field_input(t("editor.find"), Some(search::after_gap(trailing).erased()));
    let button = |icon, label: &str| NewWidget::new(IconButton::new(icon, t(label)));
    let (prev, next, all, close) =
        (button(icons::ARROW_UP, "editor.prevMatch"), button(icons::ARROW_DOWN, "editor.nextMatch"), button(icons::TEXT_SELECT, "editor.selectAllMatches"), button(icons::X, "editor.closeSearch"));
    let (replace_input, replace, replace_placeholder) = field_input(t("editor.replacePlaceholder"), None);
    let (replace_button, replace_all_button) = (button(icons::PENCIL, "editor.replace"), button(icons::CIRCLE_CHECK, "editor.replaceAll"));
    let ids = FindBar {
        field,
        placeholder: placeholder_handle,
        counter: counter_handle,
        regex: false,
        regex_toggle,
        prev: prev.id(),
        next: next.id(),
        all: all.id(),
        close: close.id(),
        replace,
        replace_placeholder,
        replace_button: replace_button.id(),
        replace_all: replace_all_button.id(),
    };

    let actions = Flex::row().with_fixed(prev).with_fixed(next).with_fixed(all).with_fixed(close);
    let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))));
    let find_row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(input, 1.0).with_fixed(actions);
    let find_row = NewWidget::new(find_row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));

    let replace_actions = Flex::row().with_fixed(replace_button).with_fixed(replace_all_button);
    let replace_actions = NewWidget::new(replace_actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))));
    let replace_row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with(replace_input, 1.0).with_fixed(replace_actions);
    let replace_row = NewWidget::new(replace_row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));

    let column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(find_row).with_fixed(replace_row);
    let column = NewWidget::new(column).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))));
    let widest = size::PAGE_SEARCH_MAX_WIDTH + size::SPACE_8 + ControlSize::S.fit().height() * 4.0 + size::SPACE_4 * 3.0;
    let bar = NewWidget::new(Flex::row().with(super::widgets::MaxWidth::new(column, widest), 1.0))
        .with_props(PropertySet::new().with(Padding::from_vh(Length::px(size::SPACE_4), Length::px(size::SPACE_8))))
        .with_class(super::style::EDITOR);
    (bar.erased(), ids)
}

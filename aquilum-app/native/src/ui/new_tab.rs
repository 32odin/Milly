use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::Gap;
use masonry::widgets::Flex;

use super::icons;
use super::scroll::ScrollArea;
use super::search;
use super::tokens::size;
use super::widgets::{TextButton, Variant};
use crate::i18n::t;

pub(crate) struct NewTabIds {
    pub(crate) create: WidgetId,
    pub(crate) open: WidgetId,
}

fn empty_view() -> (NewWidget<Flex>, NewTabIds) {
    let create = NewWidget::new(TextButton::new(t("editor.createNote"), Variant::Primary));
    let open = NewWidget::new(TextButton::new(t("editor.openFile"), Variant::Secondary));
    let (create_id, open_id) = (create.id(), open.id());
    let actions = Flex::row()
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(create)
        .with_fixed(open);
    let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));
    let view = search::empty_state_with(
        icons::FILE_TEXT,
        &t("editor.newTabTitle"),
        Some(&t("editor.newTabHint")),
        Some(actions.erased()),
    );
    (view, NewTabIds { create: create_id, open: open_id })
}

pub(crate) fn new_tab_view() -> (NewWidget<dyn Widget>, NewTabIds) {
    let (view, ids) = empty_view();
    (NewWidget::new(ScrollArea::new(view).fill(true)).erased(), ids)
}

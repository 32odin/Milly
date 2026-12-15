use masonry::core::{NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::Gap;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::widgets::Flex;

use super::icons;
use super::search;
use super::tokens::size;
use super::widgets::{TextButton, Variant};
use crate::i18n;

pub(super) fn new_tab_view() -> (NewWidget<Flex>, WidgetId, WidgetId) {
    let create = NewWidget::new(TextButton::new(i18n::t("editor.createNote"), Variant::Primary));
    let open = NewWidget::new(TextButton::new(i18n::t("editor.openFile"), Variant::Secondary));
    let (create_id, open_id) = (create.id(), open.id());
    let actions = Flex::row()
        .main_axis_alignment(MainAxisAlignment::Center)
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(create)
        .with_fixed(open);
    let actions = NewWidget::new(actions).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))));
    let view = search::empty_state_with(
        icons::FILE_TEXT,
        &i18n::t("editor.newTabTitle"),
        Some(&i18n::t("editor.newTabHint")),
        Some(actions.erased()),
    );
    (view, create_id, open_id)
}

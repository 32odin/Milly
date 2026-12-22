use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::{Flex, SizedBox};

use super::WorkspaceRow;
use crate::i18n::{t, t_with};
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::size;
use crate::ui::widgets::Label;

pub enum Cloud<'a> {
    Loading,
    Failed(&'a str),
    Vaults(&'a [String]),
}

pub fn section(cloud: Cloud<'_>) -> (NewWidget<dyn Widget>, Vec<(WidgetId, String)>) {
    let mut rows = Vec::new();
    if matches!(cloud, Cloud::Vaults([])) {
        return (NewWidget::new(SizedBox::empty()).erased(), rows);
    }
    let mut column = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(NewWidget::new(text::section(&t("workspaces.cloud"))));
    match cloud {
        Cloud::Loading => column = column.with_fixed(NewWidget::new(Label::role(&t("workspaces.cloudLoading"), TextRole::Description))),
        Cloud::Failed(reason) => {
            column = column.with_fixed(NewWidget::new(Label::role(&t_with("workspaces.cloudFailed", &[("reason", reason)]), TextRole::Error).selectable()));
        }
        Cloud::Vaults(names) => {
            for name in names {
                let row = WorkspaceRow::cloud(name);
                rows.push((row.id(), name.clone()));
                column = column.with_fixed(row);
            }
        }
    }
    let props = PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))).with(Padding::top(Length::px(size::SPACE_8)));
    (NewWidget::new(column).with_props(props).erased(), rows)
}

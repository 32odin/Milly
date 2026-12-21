mod git;
mod history;
mod list;
mod panel;
mod properties;
mod version;

use masonry::core::{NewWidget, PropertySet, Widget};
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::scroll::ScrollArea;
use super::text::{self, TextRole};
use super::tokens::size;
use super::widgets::{Label, spaced};

pub use git::{GitAction, GitBody, GitModel, git_body};
pub use history::{HistoryBody, HistoryRow, history_body};
pub use list::{Body, body};
pub use panel::{Panel, panel};
pub use properties::{PRESETS as PROPERTY_PRESETS, PropertiesModel, PropertyBindings, PropertyItem, body as properties_body};
pub use version::{VersionView, version_view};

fn muted(text: &str) -> NewWidget<Label> {
    NewWidget::new(Label::role(text, TextRole::Description))
}

fn notice(text: &str) -> NewWidget<Flex> {
    NewWidget::new(Flex::row().with(muted(text), 1.0)).with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_6))))
}

fn heading_label(text: &str) -> NewWidget<Label> {
    NewWidget::new(text::heading(text))
}

/// Shared top bar geometry for history day headers and version views.
fn bar_padding(left: f64) -> PropertySet {
    PropertySet::new().with(Padding {
        top: Length::px(size::SPACE_8),
        bottom: Length::px(size::SPACE_2),
        left: Length::px(left),
        right: Length::px(left),
    })
}

fn scrolled_column(list: Flex) -> NewWidget<dyn Widget> {
    let list = spaced(list, size::SPACE_2, size::SPACE_8);
    let body = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with(NewWidget::new(ScrollArea::new(list)), 1.0);
    NewWidget::new(body).erased()
}

fn heading_row(row: Flex) -> NewWidget<Flex> {
    NewWidget::new(row).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))).with(Padding {
        top: Length::px(size::SPACE_8),
        bottom: Length::px(size::SPACE_4),
        left: Length::px(size::SPACE_6),
        right: Length::px(size::SPACE_6),
    }))
}

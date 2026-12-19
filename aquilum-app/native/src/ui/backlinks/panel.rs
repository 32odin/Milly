use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::kurbo::Axis;
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::Padding;
use masonry::widgets::Flex;

use crate::i18n::t;
use crate::links::Mode;
use crate::ui::handle::Handle;
use crate::ui::controls_width;
use crate::ui::titlebar::panel_toolbar;
use crate::ui::tokens::size;
use crate::ui::widgets::{Collapse, Edge, Edged, IconButton, Rule, Sash, Slot, Wrap};
use crate::ui::{icons, style, theme};

pub struct Panel {
    pub modes: Vec<(Handle<IconButton>, Mode)>,
    pub body: Handle<Slot>,
    pub sash: WidgetId,
}

pub fn panel(mode: Mode, has_analysis: bool, width: f64, open: bool, from: bool) -> (NewWidget<Collapse>, Handle<Collapse>, Panel) {
    let mut buttons: Vec<NewWidget<dyn Widget>> = Vec::new();
    let mut modes = Vec::new();
    let mut entries = vec![
        (Mode::Properties, icons::FILE_TEXT, t("backlinks.propertiesTab")),
        (Mode::Outline, icons::TABLE_OF_CONTENTS, t("backlinks.outlineTab")),
        (Mode::Backlinks, icons::BACKLINKS, t("backlinks.backlinksTab")),
        (Mode::Outgoing, icons::OUTGOING_LINKS, t("backlinks.outgoingTab")),
        (Mode::Figures, icons::CROP, t("backlinks.figuresTab")),
    ];
    if has_analysis {
        entries.push((Mode::Analysis, icons::GRAPH_ANALYSIS, t("analysis.tab")));
    }
    entries.push((Mode::History, icons::HISTORY, t("backlinks.historyTab")));
    entries.push((Mode::Bookmarks, icons::STAR, t("backlinks.bookmarksTab")));
    entries.push((Mode::Tags, icons::TAG, t("backlinks.tagsTab")));
    for (item, icon, label) in entries {
        let button = NewWidget::new(IconButton::mode(icon, label, item == mode));
        modes.push((Handle::of(&button), item));
        buttons.push(button.erased());
    }
    let buttons = Wrap::new(buttons, size::SPACE_6);
    let header = NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(buttons));
    let header = panel_toolbar(
        header,
        Padding {
            top: Length::px(size::SPACE_4),
            bottom: Length::px(size::SPACE_4),
            left: Length::px(size::SPACE_6),
            right: Length::px(size::SPACE_6 + controls_width()),
        },
    );
    let body = Slot::new(NewWidget::new(Flex::column()).erased());
    let body_handle = Handle::of(&body);
    let column = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(header)
        .with_fixed(Rule::frame(Axis::Horizontal))
        .with(body, 1.0);
    let column = NewWidget::new(column).with_class(style::SIDEBAR);
    let row = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(Rule::frame(Axis::Vertical))
        .with(column, 1.0);
    let sash = Sash::new();
    let sash_id = sash.id();
    let content = Edged::new(NewWidget::new(row).erased(), sash, Edge::Left);
    let sized = Collapse::new(content.erased(), width, open, from, || theme::current().sidebar_bg);
    let handle = Handle::of(&sized);
    (sized, handle, Panel { modes, body: body_handle, sash: sash_id })
}

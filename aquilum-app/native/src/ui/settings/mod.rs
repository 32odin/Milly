pub mod controls;
pub mod schema;

mod control;
mod extensions;
pub(crate) mod layout;
mod panes;
mod row;
mod search;

use std::collections::HashMap;

use aquilum_core::settings::models::AppConfig;
use masonry::accesskit::Role;
use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, WidgetId};
use masonry::kurbo::Size;
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::Padding;
use masonry::widgets::{Flex, SizedBox};

use crate::i18n::t;
use crate::interface::{Screen, WidthClass};
use crate::ui::dialog::{CardSize, DialogIds, Modal, header, header_with, ruled};
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::icons;
use crate::ui::motion;
use crate::ui::scroll::ScrollArea;
use crate::ui::search as ui_search;
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{IconButton, ItemButton, Label, Reveal, Slot, spaced};
use layout::{block_widget, breadcrumb_widget, intro_widget, tabs_widget};
pub use extensions::{
    build as extensions_build, dialog as extensions_dialog, ExtensionsIds,
};
pub use panes::{Pane, Panes};
pub use search::Hit;
use schema::{Action, Context, Number, Section, Setter};

use controls::SecretField;

pub enum Binding {
    Switch(Setter),
    Choice(Setter),
    Dropdown { setter: Setter, options: Vec<String>, selected: usize },
    Number { setter: Setter, number: Number, minus: Option<WidgetId>, plus: Option<WidgetId> },
    Step { field: WidgetId, direction: f64 },
    Text { setter: Setter, commit: bool, value: String },
    Secret { setter: Setter, field: Handle<SecretField> },
    Color(Setter),
    Commit(Handle<TextEditor>),
    Button(Action),
}

pub struct SettingsDialog {
    pub layer: WidgetId,
    pub close: WidgetId,
    pub close_sub: WidgetId,
    pub back: WidgetId,
    pub title: Handle<Label>,
    pub panes: Handle<Panes>,
    pub list: Handle<ScrollArea<Flex>>,
    pub content: Handle<ScrollArea<Flex>>,
    pub reveal: Handle<Reveal>,
    pub search: Handle<TextEditor>,
    pub search_placeholder: Handle<ui_search::Placeholder>,
    pub search_clear: Handle<IconButton>,
    pub search_slot: Handle<Slot>,
    pub nav: Vec<(WidgetId, Section)>,
    pub results: Vec<(WidgetId, Section)>,
    pub plugin_pages: Vec<Section>,
    pub query: String,
    pub hits: Vec<Hit>,
    pub section: Section,
    pub listing: bool,
    pub screen: Screen,
    pub bindings: HashMap<WidgetId, Binding>,
    pub copied: Option<usize>,
    pub trash_page: usize,
    pub confirm: Option<(DialogIds, schema::ConfirmKind)>,
}

impl SettingsDialog {
    pub fn pane(&self) -> Pane {
        Pane::of(self.screen.compact, self.listing)
    }

    pub fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub fn fit(&mut self, root: &mut RenderRoot, screen: Screen) {
        if screen.compact != self.screen.compact {
            let (column, ids) = sidebar_column(self.section, screen.compact, &self.query, &self.hits, &self.plugin_pages);
            self.list.edit(root, |mut area| ScrollArea::set_child(&mut area, column));
            if screen.compact && self.searching() {
                self.nav.clear();
                self.results = ids;
            } else {
                self.nav = ids;
            }
        }
        self.screen = screen;
        self.show_list(root, self.listing);
    }

    pub fn is_close(&self, id: WidgetId) -> bool {
        id == self.close || id == self.close_sub
    }

    pub fn show_list(&mut self, root: &mut RenderRoot, listing: bool) {
        self.listing = listing;
        let (pane, insets) = (self.pane(), self.screen.insets);
        self.panes.edit(root, |mut panes| Panes::set(&mut panes, pane, insets));
    }
}

fn card_size(room: Size) -> Size {
    let window = Size::new(room.width + size::SPACE_32, room.height + size::SPACE_32);
    if WidthClass::of(window.width) == WidthClass::Compact {
        return window;
    }
    Size::new(
        room.width.min(window.width * number::SETTINGS_WIDTH_RATIO).min(size::SETTINGS_MAX_WIDTH),
        (window.height * number::SETTINGS_HEIGHT_RATIO)
            .min(size::SETTINGS_MAX_HEIGHT)
            .min(room.height),
    )
}

pub fn dialog(config: &AppConfig, ctx: &Context, section: Section) -> (NewWidget<Modal>, SettingsDialog) {
    let (card, finish) = card(config, ctx, section);
    let layer = Modal::new(card, &t("settings.title"), CardSize::Window(card_size), Role::Dialog, false);
    let dialog = finish(layer.id());
    (layer, dialog)
}

/// Small strong caption used for navigation groups and search result groups.
pub(super) fn caption_heading(title: &str, top: f64) -> NewWidget<Flex> {
    let label = Label::role(title, TextRole::Caption).weight(number::FONT_WEIGHT_UI_STRONG as f32);
    NewWidget::new(Flex::row().with_fixed(NewWidget::new(label))).with_props(PropertySet::new().with(Padding {
        top: Length::px(top),
        bottom: Length::px(size::GAP_XS),
        left: Length::px(size::SPACE_6),
        right: Length::ZERO,
    }))
}

/// Sidebar row height: 48px on touch/compact screens, the regular 32px list row elsewhere.
pub(super) fn nav_row_height(compact: bool) -> Length {
    let line = text::Style::ui(size::SIDEBAR_ICON_SIZE).line_height;
    let row = size::SIZE_32.max(line + (size::SIZE_32 - size::SIDEBAR_ICON_SIZE));
    Length::px(if compact { size::SIZE_48.max(row) } else { row })
}

/// One navigation list: application settings (including the unified Plugins
/// section) followed by enabled built-in plugin settings pages. Compact 48px
/// rows on touch screens, regular 32px list rows elsewhere.
fn nav_column(section: Section, compact: bool, plugin_pages: &[Section]) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>) {
    let height = nav_row_height(compact);
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let mut ids = Vec::new();
    let push = |column: Flex, ids: &mut Vec<(WidgetId, Section)>, item: Section, label: String, active: bool| {
        let button = NewWidget::new(ItemButton::new(item.icon(), label).active(active));
        ids.push((button.id(), item));
        column.with_fixed(NewWidget::new(SizedBox::new(button).height(height)))
    };

    column = column.with_fixed(caption_heading(&t("settings.groups.settings"), size::GAP_SM));
    for &item in Section::APP_SECTIONS {
        if item == Section::System {
            continue;
        }
        column = push(column, &mut ids, item, item.label(), item == section);
    }
    for &item in plugin_pages {
        column = push(column, &mut ids, item, item.label(), item == section);
    }
    if Section::APP_SECTIONS.contains(&Section::System) {
        let item = Section::System;
        column = push(column, &mut ids, item, item.label(), item == section);
    }

    (spaced(column, size::SPACE_2, size::SPACE_8), ids)
}

/// Sidebar content: grouped navigation normally, matching rows while searching
/// the compact section list.
pub fn sidebar_column(
    section: Section,
    compact: bool,
    query: &str,
    hits: &[Hit],
    plugin_pages: &[Section],
) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>) {
    if compact && !query.trim().is_empty() {
        search::results_column(hits, compact, size::SPACE_8, query)
    } else {
        nav_column(section, compact, plugin_pages)
    }
}

/// Find setting rows across every section for the search field.
pub fn find(config: &AppConfig, ctx: &Context, query: &str) -> Vec<Hit> {
    search::find(config, ctx, query)
}

/// Matching rows for the detail pane on wide windows.
pub fn results_content(hits: &[Hit], query: &str) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>) {
    search::results_content(hits, query)
}

pub fn card(config: &AppConfig, ctx: &Context, section: Section) -> (NewWidget<Flex>, impl FnOnce(WidgetId) -> SettingsDialog) {
    card_with(config, ctx, section, "", &[])
}

pub fn card_with(
    config: &AppConfig,
    ctx: &Context,
    section: Section,
    query: &str,
    hits: &[Hit],
) -> (NewWidget<Flex>, impl FnOnce(WidgetId) -> SettingsDialog) {
    let close = NewWidget::new(IconButton::new(icons::X, t("settings.close")));
    let close_sub = NewWidget::new(IconButton::new(icons::X, t("settings.close")));
    let back = NewWidget::new(IconButton::new(icons::ARROW_LEFT, t("settings.back")));
    let title = NewWidget::new(text::heading(&section.label()));
    let (close_id, close_sub_id, back_id, title_handle) = (close.id(), close_sub.id(), back.id(), Handle::of(&title));
    let sub = header_with(title, Some(back), Some(close_sub));

    let ui_search::FilterBox { widget: filter, field: search_field, placeholder: search_placeholder, clear: search_clear, clear_slot: search_slot } =
        ui_search::filter_box(query, t("settings.search.placeholder"));
    let filter = NewWidget::new(SizedBox::new(filter)).with_props(PropertySet::new().with(Padding::from_vh(
        Length::px(size::GAP_SM),
        Length::px(size::SPACE_8),
    )));
    let plugin_pages = schema::builtin_pages(ctx);
    let (column, nav_ids) = sidebar_column(section, false, "", &[], &plugin_pages);
    let tail_section = matches!(section, Section::Plugins | Section::BuiltinPlugins | Section::Mcp | Section::Dictation | Section::Shortcuts | Section::System);
    let list = NewWidget::new(ScrollArea::new(column).at(if tail_section { size::SETTINGS_MAX_HEIGHT } else { 0.0 }));
    let list_handle = Handle::of(&list);
    let sidebar = NewWidget::new(
        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(filter)
            .with(list, 1.0),
    );

    let (body, bindings, results) = if query.trim().is_empty() {
        let (blocks, bindings) = content(config, ctx, section);
        (blocks, bindings, Vec::new())
    } else {
        let (results, ids) = search::results_content(hits, query);
        (results, HashMap::new(), ids)
    };
    let scroll = NewWidget::new(ScrollArea::new(body));
    let content_handle = Handle::of(&scroll);
    let detail = Reveal::new(scroll, motion::NORMAL, size::SPACE_8);
    let reveal_handle = Handle::of(&detail);
    let panes = Panes::new(NewWidget::new(ruled(header(&t("settings.title"), Some(close)))), NewWidget::new(ruled(sub)), sidebar, detail);
    let panes_handle = Handle::of(&panes);

    let card = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with(panes, 1.0);
    let (copied, trash_page) = (ctx.copied, ctx.trash_page);
    let query = query.to_owned();
    let hits = hits.to_vec();
    let finish = move |layer| SettingsDialog {
        layer,
        close: close_id,
        close_sub: close_sub_id,
        back: back_id,
        title: title_handle,
        panes: panes_handle,
        list: list_handle,
        content: content_handle,
        reveal: reveal_handle,
        search: search_field,
        search_placeholder,
        search_clear,
        search_slot,
        nav: nav_ids,
        results,
        plugin_pages,
        query,
        hits,
        section,
        listing: true,
        screen: Screen::default(),
        bindings,
        copied,
        trash_page,
        confirm: None,
    };
    (NewWidget::new(card), finish)
}

/// Tab strips for a settings section: the unified Plugins section has a
/// Built-in / Third-party switch and the third-party list keeps its
/// Available / Advanced tabs.
pub fn tabs(section: Section, ctx: &Context) -> Vec<schema::Tabs> {
    if section != Section::Plugins || ctx.plugin_page.is_some() {
        return Vec::new();
    }
    let scope = schema::Tabs {
        options: vec![
            t("settings.plugins.scope.builtin"),
            t("settings.plugins.scope.thirdParty"),
        ],
        selected: match ctx.plugin_scope {
            schema::PluginScope::Builtin => 0,
            schema::PluginScope::ThirdParty => 1,
        },
        setter: Setter::PluginScope,
    };
    let mut strips = vec![scope];
    if ctx.plugin_scope == schema::PluginScope::ThirdParty {
        let options = vec![
            t("settings.plugins.tab.available"),
            t("settings.plugins.tab.advanced"),
        ];
        let selected = match ctx.plugin_tab {
            schema::PluginTab::Available => 0,
            schema::PluginTab::Advanced => 1,
        };
        strips.push(schema::Tabs { options, selected, setter: Setter::PluginTab });
    }
    strips
}

pub fn content(config: &AppConfig, ctx: &Context, section: Section) -> (NewWidget<Flex>, HashMap<WidgetId, Binding>) {
    let mut bindings = HashMap::new();
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let crumbs = schema::breadcrumbs(section, ctx);
    let intro = schema::intro(section, config, ctx);
    let tabs = tabs(section, ctx);
    let top = if intro.is_some() || !crumbs.is_empty() || !tabs.is_empty() { size::SPACE_16 } else { 0.0 };
    if !crumbs.is_empty() {
        column = column.with_fixed(breadcrumb_widget(crumbs, &mut bindings));
    }
    for tabs in tabs {
        column = column.with_fixed(tabs_widget(tabs, &mut bindings));
    }
    if let Some(intro) = intro {
        column = column.with_fixed(intro_widget(intro, &mut bindings));
    }
    for block in schema::blocks(section, config, ctx) {
        column = column.with_fixed(block_widget(block, &mut bindings));
    }
    let column = NewWidget::new(column).with_props(PropertySet::new().with(Padding {
        top: Length::px(top),
        bottom: Length::px(size::SPACE_24),
        left: Length::px(size::SPACE_24),
        right: Length::px(size::SPACE_24),
    }));
    (column, bindings)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_card_size_follows_component_tokens() {
        let room = Size::new(1200.0, 900.0);
        let card = card_size(room);
        assert!(card.width <= size::SETTINGS_MAX_WIDTH);
        assert!(card.height <= size::SETTINGS_MAX_HEIGHT.min(room.height));
        assert!(card.width <= (room.width + size::SPACE_32) * number::SETTINGS_WIDTH_RATIO);
    }

    #[test]
    fn system_stays_the_last_navigation_section_with_plugin_pages() {
        let pages = [Section::Dictation, Section::Reader];
        let (_column, ids) = sidebar_column(Section::Ui, false, "", &[], &pages);
        let order: Vec<Section> = ids.into_iter().map(|(_, section)| section).collect();
        assert_eq!(order.last(), Some(&Section::System));
        let system = order.iter().position(|section| *section == Section::System).unwrap();
        for page in pages {
            let index = order.iter().position(|section| *section == page).unwrap();
            assert!(index < system, "{page:?} stays above System");
        }
    }
}

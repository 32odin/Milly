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
use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::kurbo::Size;
use masonry::layout::Length;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{CornerRadius, Gap, Padding};
use masonry::widgets::{Flex, SizedBox};

use crate::i18n::t;
use crate::interface::{Screen, WidthClass};
use crate::ui::dialog::{CardSize, DialogIds, Modal, WindowDragArea, ruled};
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::icons;
use crate::ui::motion;
use crate::ui::scroll::ScrollArea;
use crate::ui::search as ui_search;
use crate::ui::style;
use crate::ui::text::{self, TextRole};
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{IconButton, ItemButton, Label, Reveal, Rule, Slot, spaced};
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
    pub(crate) back_slot: Handle<Slot>,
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
    /// Direct settings pages of enabled plugins, keyed by widget id -> plugin id.
    pub plugin_nav: Vec<(WidgetId, String)>,
    pub results: Vec<(WidgetId, Section)>,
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

    pub fn fit(&mut self, root: &mut RenderRoot, screen: Screen, ctx: &Context) {
        if screen.compact != self.screen.compact {
            let (column, ids, plugins) = sidebar_column(self.section, screen.compact, &self.query, &self.hits, ctx);
            self.list.edit(root, |mut area| ScrollArea::set_child(&mut area, column));
            if screen.compact && self.searching() {
                self.nav.clear();
                self.plugin_nav.clear();
                self.results = ids;
            } else {
                self.nav = ids;
                self.plugin_nav = plugins;
            }
        }
        self.screen = screen;
        self.refresh_back(root);
        self.show_list(root, self.listing);
    }

    /// The pane header shows a back arrow when returning leads to the compact
    /// navigation list.
    pub fn refresh_back(&mut self, root: &mut RenderRoot) {
        let shown = self.screen.compact;
        self.back_slot.edit(root, |mut slot| Slot::set_shown(&mut slot, shown));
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
    let layer = Modal::floating(layer);
    let dialog = finish(layer.id());
    (layer, dialog)
}

/// Settings content that fills its own desktop OS window: the window frame
/// provides moving and resizing, while the header keeps the in-app title and
/// close action.
pub fn window_dialog(config: &AppConfig, ctx: &Context, section: Section) -> (NewWidget<Modal>, SettingsDialog) {
    let (card, finish) = card_with_mode(config, ctx, section, "", &[], true);
    let layer = Modal::new(card, &t("settings.title"), CardSize::Fill, Role::Dialog, false);
    let dialog = finish(layer.id());
    (layer, dialog)
}

/// Small strong caption used for navigation groups and search result groups.
pub(super) fn caption_heading(title: &str, top: f64) -> NewWidget<Flex> {
    let title = title.to_uppercase();
    let label = Label::role(&title, TextRole::Caption).weight(number::FONT_WEIGHT_UI_STRONG as f32);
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

struct NavPlugin {
    id: String,
    title: String,
    icon: icons::Icon,
}

/// Installed built-in and third-party plugins listed in their navigation groups.
fn nav_plugins(ctx: &Context) -> (Vec<NavPlugin>, Vec<NavPlugin>) {
    let mut builtin = Vec::new();
    let mut third_party = Vec::new();
    for plugin in &ctx.installed_plugins {
        if !plugin.enabled || plugin.error.is_some() || plugin.id == "milly.core" {
            continue;
        }
        let entry = NavPlugin {
            id: plugin.id.clone(),
            title: schema::plugin_title(plugin),
            icon: Section::for_builtin_plugin(&plugin.id).map_or(icons::PLUG, Section::icon),
        };
        if plugin.source == crate::plugins::PluginSource::BuiltIn {
            builtin.push(entry);
        } else {
            third_party.push(entry);
        }
    }
    builtin.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    third_party.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    (builtin, third_party)
}

/// Rounded card grouping navigation rows with hairline dividers between them.
fn nav_card(rows: Vec<NewWidget<dyn Widget>>) -> NewWidget<Flex> {
    let mut card = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for (index, row) in rows.into_iter().enumerate() {
        if index > 0 {
            card = card.with_fixed(Rule::divider());
        }
        card = card.with_fixed(row);
    }
    NewWidget::new(card).with_class(style::CARD).with_props(
        PropertySet::new()
            .with(CornerRadius { radius: Length::px(size::RADIUS_2XL) })
            .with(Padding {
                top: Length::px(size::SPACE_4),
                bottom: Length::px(size::SPACE_4),
                left: Length::px(size::SPACE_8),
                right: Length::px(size::SPACE_8),
            }),
    )
}

/// One grouped navigation list: a rounded card of application sections
/// (including the built-in and third-party plugin lists), followed by rounded
/// plugin cards with disclosure chevrons. Compact 48px rows on touch screens,
/// regular 32px list rows elsewhere.
fn nav_column(
    section: Section,
    compact: bool,
    ctx: &Context,
) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>, Vec<(WidgetId, String)>) {
    let height = nav_row_height(compact);
    let plugin_page = ctx.plugin_page.as_deref();
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    let mut ids = Vec::new();
    let mut plugins = Vec::new();
    let mut rows: Vec<NewWidget<dyn Widget>> = Vec::new();
    for &item in Section::APP_SECTIONS {
        let active = match item {
            Section::BuiltinPlugins => {
                section == Section::BuiltinPlugins
                    || (section == Section::Plugins
                        && plugin_page.is_none()
                        && ctx.plugin_scope == schema::PluginScope::Builtin)
            }
            Section::ThirdPartyPlugins => {
                section == Section::ThirdPartyPlugins
                    || (section == Section::Plugins
                        && plugin_page.is_none()
                        && ctx.plugin_scope == schema::PluginScope::ThirdParty)
            }
            _ => item == section && (plugin_page.is_none() || section != Section::Plugins),
        };
        let button = NewWidget::new(ItemButton::new(item.icon(), item.label()).active(active).chevron());
        ids.push((button.id(), item));
        rows.push(NewWidget::new(SizedBox::new(button).height(height)).erased());
    }
    column = column
        .with_fixed(caption_heading(&t("settings.groups.settings"), size::GAP_SM))
        .with_fixed(nav_card(rows));
    let (builtin, third_party) = nav_plugins(ctx);
    for (group, entries) in [
        (t("settings.groups.builtin"), builtin),
        (t("settings.groups.thirdParty"), third_party),
    ] {
        if entries.is_empty() {
            continue;
        }
        let mut group_rows: Vec<NewWidget<dyn Widget>> = Vec::new();
        for entry in entries {
            let active = plugin_page == Some(entry.id.as_str());
            let button = NewWidget::new(ItemButton::new(entry.icon, entry.title).active(active).chevron());
            plugins.push((button.id(), entry.id));
            group_rows.push(NewWidget::new(SizedBox::new(button).height(height)).erased());
        }
        column = column
            .with_fixed(caption_heading(&group, size::SPACE_16))
            .with_fixed(nav_card(group_rows));
    }
    (spaced(column, size::SPACE_2, size::SPACE_8), ids, plugins)
}

/// Sidebar content: grouped navigation normally, matching rows while searching
/// the compact section list.
pub fn sidebar_column(
    section: Section,
    compact: bool,
    query: &str,
    hits: &[Hit],
    ctx: &Context,
) -> (NewWidget<Flex>, Vec<(WidgetId, Section)>, Vec<(WidgetId, String)>) {
    if compact && !query.trim().is_empty() {
        let (column, ids) = search::results_column(hits, compact, size::SPACE_8, query);
        (column, ids, Vec::new())
    } else {
        nav_column(section, compact, ctx)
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
    card_with_mode(config, ctx, section, query, hits, false)
}

/// Settings card for the standalone desktop Settings window (native header drag).
pub fn window_card_with(
    config: &AppConfig,
    ctx: &Context,
    section: Section,
    query: &str,
    hits: &[Hit],
) -> (NewWidget<Flex>, impl FnOnce(WidgetId) -> SettingsDialog) {
    card_with_mode(config, ctx, section, query, hits, true)
}

fn card_with_mode(
    config: &AppConfig,
    ctx: &Context,
    section: Section,
    query: &str,
    hits: &[Hit],
    windowed: bool,
) -> (NewWidget<Flex>, impl FnOnce(WidgetId) -> SettingsDialog) {
    let close = NewWidget::new(IconButton::new(icons::ARROW_LEFT, t("settings.close")));
    let close_sub = NewWidget::new(IconButton::new(icons::X, t("settings.close")));
    let back = NewWidget::new(IconButton::new(icons::ARROW_LEFT, t("settings.back")));
    let title = NewWidget::new(text::heading(&heading(
        section,
        ctx.plugin_scope,
        ctx.plugin_page.as_deref(),
        &ctx.installed_plugins,
    )));
    let (close_id, close_sub_id, back_id, title_handle) = (close.id(), close_sub.id(), back.id(), Handle::of(&title));
    let back_slot = Slot::shown(back, true);
    let back_handle = Handle::of(&back_slot);
    let sub = settings_header(title, Some(back_slot), Some(close_sub));
    let top = settings_header(
        NewWidget::new(text::heading(&t("settings.title"))),
        Some(close),
        None::<NewWidget<Flex>>,
    );
    let draggable = |head: NewWidget<Flex>| -> NewWidget<dyn Widget> {
        if windowed {
            crate::ui::titlebar::DragArea::new(head).erased()
        } else {
            WindowDragArea::new(head).erased()
        }
    };
    let top = draggable(top);
    let sub = draggable(sub);

    let ui_search::FilterBox { widget: filter, field: search_field, placeholder: search_placeholder, clear: search_clear, clear_slot: search_slot } =
        ui_search::filter_box(query, t("settings.search.placeholder"));
    let filter = NewWidget::new(SizedBox::new(filter)).with_props(PropertySet::new().with(Padding::from_vh(
        Length::px(size::GAP_SM),
        Length::px(size::SPACE_8),
    )));
    let (column, nav_ids, plugin_nav) = sidebar_column(section, false, "", &[], ctx);
    let tail_section = matches!(
        section,
        Section::Plugins | Section::BuiltinPlugins | Section::ThirdPartyPlugins | Section::Mcp | Section::Shortcuts | Section::System
    );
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
    let panes = Panes::new(NewWidget::new(ruled(top)), NewWidget::new(ruled(sub)), sidebar, detail);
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
        back_slot: back_handle,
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
        plugin_nav,
        results,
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

/// Slim dialog header used inside the Settings window: same horizontal padding
/// as shared dialog headers, with tighter vertical padding so the window title
/// strip stays compact.
fn settings_header<T: Widget, L: Widget, C: Widget>(title: NewWidget<T>, leading: Option<NewWidget<L>>, close: Option<NewWidget<C>>) -> NewWidget<Flex> {
    let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    if let Some(leading) = leading {
        row = row.with_fixed(leading);
    }
    row = row.with(title, 1.0);
    if let Some(close) = close {
        row = row.with_fixed(close);
    }
    NewWidget::new(row).with_props(
        PropertySet::new()
            .with(Gap::new(Length::px(size::GAP_XL)))
            .with(Padding {
                top: Length::px(size::SPACE_4),
                bottom: Length::px(size::SPACE_4),
                left: Length::px(size::DIALOG_PADDING),
                right: Length::px(size::DIALOG_PADDING),
            }),
    )
}

/// Page heading for the detail pane header. Plugin list sections show the
/// active plugin scope instead of the internal unified Plugins section name,
/// and plugin pages show the plugin's own title.
pub fn heading(section: Section, scope: schema::PluginScope, plugin_page: Option<&str>, plugins: &[crate::plugins::PluginInfo]) -> String {
    if section == Section::Plugins {
        if let Some(id) = plugin_page {
            return plugins
                .iter()
                .find(|plugin| plugin.id == id)
                .map_or_else(|| id.to_owned(), schema::plugin_title);
        }
        return match scope {
            schema::PluginScope::Builtin => Section::BuiltinPlugins.label(),
            schema::PluginScope::ThirdParty => Section::ThirdPartyPlugins.label(),
        };
    }
    section.label()
}

/// Tab strips for a settings section: the third-party plugin list keeps its
/// Available / Advanced tabs. Built-in vs third-party scope is chosen in the
/// settings navigation cards, so no duplicate scope switch is rendered here.
pub fn tabs(section: Section, ctx: &Context) -> Vec<schema::Tabs> {
    if section != Section::Plugins
        || ctx.plugin_page.is_some()
        || ctx.plugin_scope != schema::PluginScope::ThirdParty
    {
        return Vec::new();
    }
    let options = vec![
        t("settings.plugins.tab.available"),
        t("settings.plugins.tab.advanced"),
    ];
    let selected = match ctx.plugin_tab {
        schema::PluginTab::Available => 0,
        schema::PluginTab::Advanced => 1,
    };
    vec![schema::Tabs { options, selected, setter: Setter::PluginTab }]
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
    fn the_application_menu_lists_only_application_sections_with_system_first() {
        let _lock = crate::i18n::locked("en");
        let ctx = Context::new(1.0);
        let (_column, ids, plugins) = sidebar_column(Section::Ui, false, "", &[], &ctx);
        let order: Vec<Section> = ids.into_iter().map(|(_, section)| section).collect();
        assert_eq!(order, Section::APP_SECTIONS);
        assert_eq!(order.first(), Some(&Section::System));
        assert!(plugins.is_empty());
        assert!(order.iter().all(|section| section.builtin_plugin_id().is_none()), "plugin-owned settings pages stay inside their plugin page");
        assert_eq!(Section::BuiltinPlugins.label(), t("settings.nav.builtinPlugins"));
        assert_eq!(Section::ThirdPartyPlugins.label(), t("settings.nav.thirdPartyPlugins"));
    }

    #[test]
    fn enabled_plugins_appear_in_their_own_nav_groups_regardless_of_settings() {
        let mut ctx = Context::new(1.0);
        ctx.installed_plugins = vec![
            crate::plugins::PluginInfo::new("milly.core", "Milly core", "0.1.0", crate::plugins::PluginSource::BuiltIn, true),
            crate::plugins::PluginInfo::new("milly.speech", "Speech", "0.1.0", crate::plugins::PluginSource::BuiltIn, true),
            crate::plugins::PluginInfo::new("milly.math", "Math", "0.1.0", crate::plugins::PluginSource::BuiltIn, true),
            crate::plugins::PluginInfo::new("demo.lua", "Demo", "1.0.0", crate::plugins::PluginSource::VaultPack, true),
            crate::plugins::PluginInfo::new("off.lua", "Off", "1.0.0", crate::plugins::PluginSource::VaultPack, false),
        ];
        let (_column, ids, plugins) = sidebar_column(Section::Ui, false, "", &[], &ctx);
        assert_eq!(ids.into_iter().map(|(_, section)| section).collect::<Vec<_>>(), Section::APP_SECTIONS);
        let mut ids: Vec<String> = plugins.into_iter().map(|(_, id)| id).collect();
        ids.sort();
        assert_eq!(
            ids,
            ["demo.lua", "milly.math", "milly.speech"],
            "enabled plugins appear in their group with or without settings, while disabled ones are omitted"
        );
    }
}

mod scrim;
mod stage;

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::layout::{Dim, UnitPoint};
use masonry::properties::Dimensions;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{ChildAlignment, Flex, IndexedStack, SizedBox, ZStack};

use super::handle::Handle;
use super::header::titlebar;
use super::new_tab::new_tab_view;
use super::rail::rail;
use super::sidebar::sidebar;
use super::settings::controls::DropdownButton;
use super::titlebar::TabStrip;
use super::widgets::{Collapse, Slot};
use super::{backlinks, style, workspaces};
use crate::interface::Screen;
use stage::Stage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Note,
    Empty,
    Version,
    NoVault,
    Graph,
    Reader,
    Feed,
    PluginTab,
    Preview,
}

pub struct Chrome {
    pub toggle_sidebar: WidgetId,
    pub settings: WidgetId,
    pub new_tab: WidgetId,
    pub tab_list: WidgetId,
    pub windows: WidgetId,
    pub tab_strip: Handle<TabStrip>,
    pub tab_select: Handle<DropdownButton>,
    pub panel_toggle: WidgetId,
    pub controls_inset: Handle<Collapse>,
    pub panel: Handle<Collapse>,
    pub panel_parts: backlinks::Panel,
    pub pages: Handle<IndexedStack>,
    pub dictation: Handle<Slot>,
    pub version_page: Handle<Slot>,
    pub create_note: WidgetId,
    pub open_file: WidgetId,
    pub workspaces: WidgetId,
    pub vault_buttons: workspaces::Buttons,
    pub sidebar: Handle<Collapse>,
    pub sidebar_sash: WidgetId,
    pub note_page: Handle<Slot>,
    pub rail: Handle<Collapse>,
    pub rail_settings: WidgetId,
    pub search_button: WidgetId,
    pub home_slot: Handle<Slot>,
    pub home_button: Option<WidgetId>,
    pub graph_page: Handle<Slot>,
    pub reader_page: Handle<Slot>,
    pub feed_page: Handle<Slot>,
    pub plugin_page: Handle<Slot>,
    pub preview_page: Handle<Slot>,
    pub notice: Handle<Slot>,
    #[cfg(test)]
    pub statusbar: WidgetId,
    pub graph_button: Option<WidgetId>,
    pub feed_button: Option<WidgetId>,
    pub focus_hidden: Vec<Handle<Slot>>,
    pub focus_shown: Handle<Slot>,
    pub drawer: WidgetId,
    pub scrim: WidgetId,
    pub titlebar_shown: Handle<Slot>,
    drawer_shown: Handle<Slot>,
    tab_list_shown: Handle<Slot>,
    windows_shown: Handle<Slot>,
    tabs_view: Handle<IndexedStack>,
    stage: Handle<Stage>,
}

impl Chrome {
    pub fn set_screen(&self, root: &mut RenderRoot, screen: Screen) {
        self.stage.edit(root, |mut stage| Stage::set_screen(&mut stage, screen));
        self.drawer_shown.edit(root, |mut shown| Slot::set_shown(&mut shown, screen.compact));
        self.tab_list_shown.edit(root, |mut shown| Slot::set_shown(&mut shown, !screen.compact));
        self.windows_shown.edit(root, |mut shown| Slot::set_shown(&mut shown, !screen.compact));
        self.tabs_view.edit(root, |mut view| IndexedStack::set_active_child(&mut view, usize::from(screen.compact)));
    }
}

pub struct RootParts<'a> {
    pub workspace_name: &'a str,
    pub note: NewWidget<dyn Widget>,
    pub sidebar_open: bool,
    pub sidebar_from: bool,
    pub sidebar_width: f64,
    pub panel_width: f64,
    pub tabs: Vec<NewWidget<dyn Widget>>,
    pub active_tab: usize,
    pub tab_title: &'a str,
    pub page: Page,
    pub vault_error: Option<&'a str>,
    pub panel_open: bool,
    pub panel_from: bool,
    pub panel_mode: crate::links::Mode,
    pub panel_modes: Vec<crate::links::Mode>,
    pub has_analysis: bool,
    pub focus_mode: bool,
    pub home: bool,
    pub graph: Option<NewWidget<dyn Widget>>,
    pub feed: Option<NewWidget<dyn Widget>>,
    pub plugin_tab: Option<NewWidget<dyn Widget>>,
    pub preview: Option<NewWidget<dyn Widget>>,
    pub feed_enabled: bool,
    pub feed_active: bool,
    pub dictation: NewWidget<dyn Widget>,
    pub ribbon: NewWidget<dyn Widget>,
    pub statusbar: NewWidget<dyn Widget>,
    pub overlay: NewWidget<dyn Widget>,
    pub screen: Screen,
}

pub fn root(tree: NewWidget<impl Widget>, parts: RootParts<'_>) -> (NewWidget<impl Widget>, Chrome) {
    let RootParts { workspace_name, note, sidebar_open, sidebar_from, sidebar_width, panel_width, tabs, active_tab, tab_title, page, vault_error, panel_open, panel_from, panel_mode, panel_modes, has_analysis, focus_mode, home, graph, feed, plugin_tab, preview, feed_enabled, feed_active, dictation, ribbon, statusbar, overlay, screen } = parts;

    let rail = rail(sidebar_open, home, focus_mode, feed_enabled, feed_active);
    let sidebar = sidebar(tree, workspace_name, sidebar_width, sidebar_open && !focus_mode, sidebar_from);

    let note_page = Slot::new(note);
    let note_handle = Handle::of(&note_page);
    let titlebar = titlebar(tabs, active_tab, tab_title, panel_open, panel_from, focus_mode, screen.compact, ribbon);
    let titlebar_slot = Slot::shown(titlebar.widget, true);
    let titlebar_shown = Handle::of(&titlebar_slot);
    let focus_hidden = vec![titlebar.toggle_shown];
    let (panel, panel_handle, panel_parts) = backlinks::panel(panel_mode, has_analysis, panel_width, panel_open, panel_from, &panel_modes);
    let (empty, new_tab) = new_tab_view();
    let (create_note, open_file) = (new_tab.create, new_tab.open);
    let empty_page = Slot::new(empty);
    let version_page = Slot::new(NewWidget::new(Flex::column()).erased());
    let version_handle = Handle::of(&version_page);
    let (no_vault, vault_buttons) = workspaces::no_vault(vault_error);
    let graph_page = Slot::new(graph.unwrap_or_else(|| NewWidget::new(SizedBox::empty()).erased()));
    let graph_handle = Handle::of(&graph_page);
    let reader_page = Slot::new(NewWidget::new(SizedBox::empty()).erased());
    let reader_handle = Handle::of(&reader_page);
    let feed_page = Slot::new(feed.unwrap_or_else(|| NewWidget::new(SizedBox::empty()).erased()));
    let feed_handle = Handle::of(&feed_page);
    let plugin_page = Slot::new(plugin_tab.unwrap_or_else(|| NewWidget::new(SizedBox::empty()).erased()));
    let plugin_handle = Handle::of(&plugin_page);
    let preview_page = Slot::new(preview.unwrap_or_else(|| NewWidget::new(SizedBox::empty()).erased()));
    let preview_handle = Handle::of(&preview_page);
    let pages = IndexedStack::new()
        .with(note_page)
        .with(empty_page)
        .with(version_page)
        .with(no_vault)
        .with(graph_page)
        .with(reader_page)
        .with(feed_page)
        .with(plugin_page)
        .with(preview_page)
        .with_active_child(page as usize);
    let pages = NewWidget::new(pages).with_props(PropertySet::new().with(Dimensions::STRETCH));
    let pages_handle = Handle::of(&pages);
    let dictation = Slot::fit(dictation).with_props(PropertySet::new().with(Dimensions::new(Dim::Stretch, Dim::MaxContent)));
    let dictation_handle = Handle::of(&dictation);
    let content = NewWidget::new(ZStack::new().with(pages, ChildAlignment::ParentAligned).with(overlay, UnitPoint::TOP).with(dictation, UnitPoint::BOTTOM));
    let notice = Slot::fit(NewWidget::new(SizedBox::empty()).erased());
    let notice_handle = Handle::of(&notice);
    #[cfg(test)]
    let statusbar_id = statusbar.id();
    let main = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(titlebar_slot)
        .with(content, 1.0)
        .with_fixed(notice)
        .with_fixed(statusbar);

    let main = NewWidget::new(main).with_class(style::CANVAS).erased();
    let stage = Stage::new(main, [rail.widget.erased(), sidebar.widget.erased(), panel.erased()], screen);
    let scrim = stage.widget.scrim();
    let stage_handle = Handle::of(&stage);
    let chrome = Chrome {
        toggle_sidebar: rail.toggle_sidebar,
        settings: sidebar.settings,
        new_tab: titlebar.new_tab,
        tab_list: titlebar.tab_list,
        windows: titlebar.windows,
        tab_strip: titlebar.strip,
        tab_select: titlebar.select,
        panel_toggle: titlebar.toggle,
        controls_inset: titlebar.inset,
        panel: panel_handle,
        panel_parts,
        pages: pages_handle,
        dictation: dictation_handle,
        version_page: version_handle,
        create_note,
        open_file,
        workspaces: sidebar.workspaces,
        vault_buttons,
        sidebar: sidebar.handle,
        sidebar_sash: sidebar.sash,
        note_page: note_handle,
        rail: rail.handle,
        rail_settings: titlebar.settings,
        search_button: rail.search_button,
        home_slot: rail.home_slot,
        home_button: rail.home_button,
        graph_page: graph_handle,
        reader_page: reader_handle,
        feed_page: feed_handle,
        plugin_page: plugin_handle,
        preview_page: preview_handle,
        notice: notice_handle,
        #[cfg(test)]
        statusbar: statusbar_id,
        graph_button: rail.graph_button,
        feed_button: rail.feed_button,
        focus_hidden,
        focus_shown: titlebar.settings_shown,
        drawer: titlebar.drawer,
        scrim,
        titlebar_shown,
        drawer_shown: titlebar.drawer_shown,
        tab_list_shown: titlebar.tab_list_shown,
        windows_shown: titlebar.windows_shown,
        tabs_view: titlebar.tabs_view,
        stage: stage_handle,
    };
    (NewWidget::new(SizedBox::new(stage)).with_class(style::TABS), chrome)
}

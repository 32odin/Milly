use masonry::app::RenderRoot;
use masonry::core::NewWidget;
use masonry::widgets::Flex;

use super::App;
use crate::ui::editor::TextEditor;
use crate::ui::scroll::ScrollArea;
use crate::ui::search::Placeholder;
use crate::ui::settings::schema::Section;
use crate::ui::settings::{self, Hit, SettingsDialog};
use crate::ui::widgets::Slot;

fn show_sidebar(root: &mut RenderRoot, dialog: &mut SettingsDialog, column: NewWidget<Flex>) {
    dialog.list.edit(root, |mut area| {
        ScrollArea::set_child(&mut area, column);
        ScrollArea::set_offset(&mut area, 0.0);
    });
}

impl App {
    pub(in crate::app) fn settings_search_hits(&self, query: &str) -> Vec<Hit> {
        if query.trim().is_empty() {
            return Vec::new();
        }
        let config = self.workspace.core.settings.get_config();
        let mut ctx = self.settings_context(Section::Ui, None, 0);
        ctx.plugin_page = None;
        ctx.plugin_inline = false;
        ctx.plugin_scope = Default::default();
        ctx.plugin_tab = Default::default();
        ctx.plugin_query.clear();
        if aquilum_core::speech::supported() {
            ctx.dictation = Some(self.dictation_state());
        }
        settings::find(&config, &ctx, query)
    }

    /// Update the search field chrome (placeholder, clear button) and rebuild
    /// either the section list or the detail pane for the new query.
    pub(super) fn apply_settings_query(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog, query: &str) {
        let query = query.to_owned();
        if dialog.query == query {
            return;
        }
        dialog.query = query.clone();
        dialog.hits = self.settings_search_hits(&query);
        let empty = query.is_empty();
        dialog.search_placeholder.edit(root, |mut placeholder| Placeholder::set_empty(&mut placeholder, empty));
        dialog.search_slot.edit(root, |mut slot| Slot::set_shown(&mut slot, !empty));
        let compact = self.interface.screen().compact;
        let section = dialog.section;
        let ctx = self.settings_context(section, dialog.copied, dialog.trash_page);
        if query.trim().is_empty() {
            let (column, ids, plugins) = settings::sidebar_column(section, compact, "", &[], &ctx);
            show_sidebar(root, dialog, column);
            dialog.nav = ids;
            dialog.plugin_nav = plugins;
            dialog.results.clear();
            self.render_settings_section(root, dialog, section);
        } else if compact && dialog.listing {
            let (column, ids, plugins) = settings::sidebar_column(section, compact, &query, &dialog.hits, &ctx);
            show_sidebar(root, dialog, column);
            dialog.nav.clear();
            dialog.plugin_nav = plugins;
            dialog.results = ids;
        } else {
            let (column, nav_ids, plugins) = settings::sidebar_column(section, compact, "", &[], &ctx);
            show_sidebar(root, dialog, column);
            dialog.nav = nav_ids;
            dialog.plugin_nav = plugins;
            let (results, ids) = settings::results_content(&dialog.hits, &query);
            dialog.bindings.clear();
            dialog.content.edit(root, |mut area| {
                ScrollArea::set_child(&mut area, results);
                ScrollArea::set_offset(&mut area, 0.0);
            });
            dialog.results = ids;
        }
    }

    pub(super) fn clear_settings_search(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog) {
        dialog.search.edit(root, |mut field| TextEditor::reset_text(&mut field, ""));
        self.apply_settings_query(root, dialog, "");
    }

    pub(super) fn reset_settings_search(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog) {
        self.clear_settings_search(root, dialog);
        root.focus_on(Some(dialog.search.id()));
    }
}

use masonry::app::RenderRoot;
use masonry::core::WidgetId;

use super::bindings::{resume_travels, same_setter, travels};
use super::{App, Popup};
use crate::ui::dialog::Modal;
use crate::ui::editor::TextEditor;
use crate::ui::scroll::ScrollArea;
use crate::ui::settings::schema::{PluginScope, Section};
use crate::ui::settings::{self, Binding, SettingsDialog};
use crate::ui::widgets::{ItemButton, Label, Reveal};

impl App {
    pub(in crate::app) fn reload_settings(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Settings { dialog, menu }) = self.popup.take_if(|popup| matches!(popup, Popup::Settings { .. })) else { return };
        if let Some(menu) = menu {
            root.remove_layer(menu.layer);
        }
        let offset = dialog.content.get(root).map(|area| area.inner().offset());
        let travel = travels(root, &dialog.bindings);
        let search_focused = root.focused_widget() == Some(dialog.search.id());
        let screen = self.interface.screen();
        let query = dialog.query.clone();
        let hits = self.settings_search_hits(&query);
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(dialog.section, dialog.copied, dialog.trash_page);
        let (card, finish): (_, Box<dyn FnOnce(WidgetId) -> SettingsDialog>) = if self.settings_only {
            let (card, finish) = settings::window_card_with(&config, &ctx, dialog.section, &query, &hits);
            (card, Box::new(finish))
        } else {
            let (card, finish) = settings::card_with(&config, &ctx, dialog.section, &query, &hits);
            (card, Box::new(finish))
        };
        root.edit_widget(dialog.layer, |mut w| Modal::set_card(&mut w.downcast(), card, &crate::i18n::t("settings.title")));
        let mut fresh = SettingsDialog { listing: dialog.listing, ..finish(dialog.layer) };
        fresh.fit(root, screen, &ctx);
        let focus = if search_focused { fresh.search.id() } else { fresh.layer };
        root.focus_on(Some(focus));
        if let Some(offset) = offset
            && !fresh.searching()
        {
            fresh.content.edit(root, |mut area| ScrollArea::set_offset(&mut area, offset));
        }
        resume_travels(root, &fresh.bindings, &travel);
        self.popup = Some(Popup::Settings { dialog: fresh, menu: None });
        self.refocus(root);
    }

    fn refocus(&mut self, root: &mut RenderRoot) {
        let Some((setter, text, caret)) = self.typing.take() else { return };
        let Some(Popup::Settings { dialog, .. }) = &self.popup else { return };
        let field = dialog.bindings.iter().find_map(|(id, binding)| match binding {
            Binding::Number { setter: s, .. } | Binding::Text { setter: s, .. } if same_setter(*s, setter) => Some(*id),
            _ => None,
        });
        if let Some(field) = field {
            root.focus_on(Some(field));
            root.edit_widget(field, |mut w| {
                let mut editor = w.downcast::<TextEditor>();
                TextEditor::reset_text(&mut editor, &text);
                let caret = caret.min(text.len());
                TextEditor::select_byte_range(&mut editor, caret, caret);
            });
        }
    }

    pub(super) fn select_section(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog, section: Section) {
        if self.available_section(section) != section {
            return;
        }
        if dialog.section == section {
            return;
        }
        let explicit_scope = super::plugin_scope_for(section);
        let target = if explicit_scope.is_some() { Section::Plugins } else { section };
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        self.plugin_page = None;
        self.plugin_inline = false;
        self.plugin_scope = explicit_scope.unwrap_or_default();
        self.plugin_tab = Default::default();
        self.plugin_search.clear();
        let active = |item: Section| match item {
            Section::BuiltinPlugins => target == Section::Plugins && self.plugin_scope == PluginScope::Builtin,
            Section::ThirdPartyPlugins => target == Section::Plugins && self.plugin_scope == PluginScope::ThirdParty,
            _ => item == target,
        };
        for &(nav, item) in &dialog.nav {
            root.edit_widget(nav, |mut w| ItemButton::set_active(&mut w.downcast(), active(item)));
        }
        for (nav, _) in &dialog.plugin_nav {
            root.edit_widget(*nav, |mut w| ItemButton::set_active(&mut w.downcast(), false));
        }
        let label = settings::heading(target, self.plugin_scope, None, &self.installed_plugins);
        dialog.title.edit(root, |mut title| Label::set_text(&mut title, &label));
        dialog.section = target;
        dialog.copied = None;
        dialog.trash_page = 0;
        dialog.refresh_back(root, false);
        self.interface.set_settings_section(target.key());
        self.render_settings_section(root, dialog, target);
    }

    pub(super) fn render_settings_section(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog, section: Section) {
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(section, None, 0);
        let (content, bindings) = settings::content(&config, &ctx, section);
        dialog.bindings = bindings;
        dialog.content.edit(root, |mut area| {
            ScrollArea::set_child(&mut area, content);
            ScrollArea::set_offset(&mut area, 0.0);
        });
        dialog.reveal.edit(root, |mut reveal| Reveal::replay(&mut reveal));
    }

    pub(in crate::app) fn refresh_section(&mut self, root: &mut RenderRoot, section: Section) {
        let plugin_page = self.plugin_page.clone();
        let refresh = match &self.popup {
            Some(Popup::Settings { dialog, .. }) => match section.builtin_plugin_id() {
                Some(id) => dialog.section == Section::Plugins && plugin_page.as_deref() == Some(id),
                None => dialog.section == section,
            },
            _ => false,
        };
        if refresh {
            self.refresh_settings(root);
        }
    }

    pub(in crate::app) fn refresh_settings(&mut self, root: &mut RenderRoot) {
        let Some(Popup::Settings { dialog, menu: None }) = &self.popup else { return };
        if dialog.searching() {
            return;
        }
        let (section, copied, page) = (dialog.section, dialog.copied, dialog.trash_page);
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(section, copied, page);
        let (content, bindings) = settings::content(&config, &ctx, section);
        let plugin_page = self.plugin_page.is_some();
        let Some(Popup::Settings { dialog, .. }) = &mut self.popup else { return };
        let travel = travels(root, &dialog.bindings);
        dialog.bindings = bindings;
        dialog.content.edit(root, |mut area| ScrollArea::set_child(&mut area, content));
        dialog.refresh_back(root, plugin_page);
        resume_travels(root, &dialog.bindings, &travel);
        self.refocus(root);
    }
}

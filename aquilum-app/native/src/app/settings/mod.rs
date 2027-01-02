use std::collections::HashMap;
use std::path::Path;

use aquilum_core::files::gate;
use crate::ui::editor::TextEditor;
use aquilum_core::files::trash::{cleanup_trash_impl, empty_trash_impl, ensure_trash_impl};
use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;
use crate::ui::editor::TextAction;

use super::{App, Outcome, Popup};

mod action;
mod apply;
mod bindings;
mod catalog;
mod cleanup;
mod github;
mod refresh;
mod search;
mod semantic;

/// Plugin-list navigation rows open the unified Plugins section in that scope.
pub(super) fn plugin_scope_for(section: Section) -> Option<PluginScope> {
    match section {
        Section::BuiltinPlugins => Some(PluginScope::Builtin),
        Section::ThirdPartyPlugins => Some(PluginScope::ThirdParty),
        _ => None,
    }
}

use crate::system;
use crate::i18n::t;
use crate::ui::dialog::ConfirmDialog;
use crate::ui::menu::Menu;
use crate::ui::settings::controls::{Changed, ColorPicker, Committed, DropdownButton, Segmented, Switch};
use crate::ui::keymap::{self, Command, Scope};
use crate::ui::settings::schema::{self, Action, Context, PluginScope, Section, Setter, Value, Wipe};
use crate::ui::settings::{self, Binding, SettingsDialog};
use crate::ui::widgets::{Label, Pressed};

pub(super) struct OpenMenu {
    pub(super) layer: WidgetId,
    button: WidgetId,
    devices: Option<Vec<crate::dictation::AudioDevice>>,
}

pub(super) enum Effect {
    Dictation,
    None,
    Repaint,
    Smart(crate::ui::editor::Smart),
    Rescale,
    Density,
    Panel,
    Content,
    Note,
    Restyle(bool, bool),
    Everything,
}

impl App {
    pub fn is_settings_window(&self) -> bool {
        self.settings_only
    }

    pub fn set_settings_delegate(&mut self, delegate: bool) {
        self.delegate_settings = delegate;
    }

    pub fn take_settings_window_request(&mut self) -> Option<super::SettingsWindowRequest> {
        self.settings_request.take()
    }

    pub fn workspace_root(&self) -> crate::workspace::Root {
        self.workspace.root.clone()
    }

    pub fn open_settings_window(&mut self, root: &mut RenderRoot) {
        if let Some(request) = self.settings_initial.take() {
            self.present_settings_window(root, request);
        }
    }

    pub fn settings_window_request(&mut self, root: &mut RenderRoot, request: super::SettingsWindowRequest) {
        if let Some(Popup::Settings { dialog, menu }) = self.popup.take() {
            if let Some(menu) = menu
                && root.has_widget(menu.layer)
            {
                root.remove_layer(menu.layer);
            }
            if root.has_widget(dialog.layer) {
                root.remove_layer(dialog.layer);
            }
            self.shortcut_capture = None;
            self.shortcut_pending = None;
        }
        self.present_settings_window(root, request);
    }

    fn present_settings_window(&mut self, root: &mut RenderRoot, request: super::SettingsWindowRequest) {
        let requested = request.section;
        let section = self.available_section(requested);
        if let Some(id) = section.builtin_plugin_id()
            && Section::for_builtin_plugin(id).is_some()
            && self.plugin_enabled(id)
        {
            self.present_plugin_page_mode(root, id, request.listing, true);
            if request.search
                && let Some(Popup::Settings { dialog, .. }) = &self.popup
            {
                let search = dialog.search.id();
                root.focus_on(Some(search));
            }
            return;
        }
        let explicit_scope = plugin_scope_for(section);
        let legacy_builtin =
            explicit_scope == Some(PluginScope::Builtin) || requested.builtin_plugin_id().is_some();
        let section = if explicit_scope.is_some() {
            Section::Plugins
        } else {
            section
        };
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        self.plugin_scope = if let Some(scope) = explicit_scope {
            scope
        } else if legacy_builtin {
            PluginScope::Builtin
        } else if section == Section::Plugins {
            PluginScope::default()
        } else {
            self.plugin_scope
        };
        self.plugin_page = None;
        self.plugin_inline = false;
        self.plugin_tab = Default::default();
        self.plugin_search.clear();
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(section, None, 0);
        let (layer, mut dialog) = settings::window_dialog(&config, &ctx, section);
        dialog.listing = request.listing;
        let search = dialog.search.id();
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Settings { dialog, menu: None });
        self.fit_settings(root);
        if request.search {
            root.focus_on(Some(search));
        } else if let Some(Popup::Settings { dialog, .. }) = &self.popup {
            let layer = dialog.layer;
            root.focus_on(Some(layer));
        }
    }

    pub(super) fn open_settings(&mut self, root: &mut RenderRoot) {
        let section = self
            .interface
            .settings_section()
            .and_then(Section::from_key)
            .unwrap_or(Section::Ui);
        if self.delegate_settings && !self.settings_only {
            self.settings_request = Some(super::SettingsWindowRequest {
                section,
                listing: true,
                search: false,
            });
            return;
        }
        self.present_settings(root, section, true);
    }

    fn available_section(&self, section: Section) -> Section {
        match section.builtin_plugin_id() {
            Some(id) if !self.plugin_enabled(id) => Section::BuiltinPlugins,
            _ => section,
        }
    }

    pub(super) fn stop_disabled_plugin_features(&mut self, root: &mut RenderRoot) {
        if !self.plugin_enabled("milly.speech") {
            self.disable_dictation(root);
        }
    }

    /// Open Settings and put the keyboard focus into the settings search. If
    /// Settings is already open, just refocus the field (keeping the query and
    /// the current section); on compact screens bring the list pane back first.
    pub(super) fn open_settings_search(&mut self, root: &mut RenderRoot) {
        if self.delegate_settings && !self.settings_only {
            let saved = self
                .interface
                .settings_section()
                .and_then(Section::from_key)
                .unwrap_or(Section::Ui);
            let section = if saved.builtin_plugin_id().is_some() {
                Section::BuiltinPlugins
            } else {
                saved
            };
            self.settings_request = Some(super::SettingsWindowRequest {
                section,
                listing: true,
                search: true,
            });
            return;
        }
        if let Some(Popup::Settings { dialog, menu }) = &mut self.popup {
            if let Some(menu) = menu.take()
                && root.has_widget(menu.layer)
            {
                root.remove_layer(menu.layer);
            }
            if self.interface.screen().compact && !dialog.listing {
                dialog.listing = true;
                dialog.show_list(root, true);
            }
            let search = dialog.search.id();
            root.focus_on(Some(search));
            return;
        }
        let saved = self
            .interface
            .settings_section()
            .and_then(Section::from_key)
            .unwrap_or(Section::Ui);
        // Settings search covers application settings; opening it from a
        // saved plugin-owned section lands on the Plugins list where plugin
        // pages are reached.
        let section = if saved.builtin_plugin_id().is_some() { Section::BuiltinPlugins } else { saved };
        self.present_settings(root, section, true);
        if let Some(Popup::Settings { dialog, .. }) = &mut self.popup {
            let search = dialog.search.id();
            root.focus_on(Some(search));
        }
    }

    pub(in crate::app) fn sync_shortcuts(&self) {
        let shortcuts = self.workspace.core.settings.get_config().ui.shortcuts;
        keymap::set_overrides(shortcuts.iter().map(|(key, value)| (key.as_str(), value.as_str())));
    }

    pub(in crate::app) fn settings_context(&self, section: Section, copied: Option<usize>, trash_page: usize) -> Context {
        let page_section = self.plugin_page.as_deref().and_then(Section::for_builtin_plugin);
        let active_section = if section.builtin_plugin_id().is_some() { section } else { page_section.unwrap_or(section) };
        let dictation_active = active_section == Section::Dictation;
        self.dictation.watch(dictation_active);
        let workspace = self.tree.root().map(Path::to_path_buf);
        let known = workspace.as_deref().and_then(|root| self.workspace.core.ui_state.workspace(root));
        let home_page = known.as_ref().map(|known| known.home_page.clone()).unwrap_or_default();
        let large = workspace.as_deref().map(|root| self.workspace.core.sync.large_for(root)).unwrap_or_default();
        let sync_large = large.into_iter().filter(|large| workspace.as_deref().is_some_and(|root| root.join(&large.path).exists())).collect();
        let sync_size = workspace.as_deref().map(|root| self.workspace.core.sync.size_for(root)).unwrap_or_default();
        let vault_themes = crate::vault_theme::installed(workspace.as_deref());
        let vault_snippets = crate::vault_theme::installed_snippets(workspace.as_deref());
        Context {
            workspace,
            scale: self.interface.scale(),
            home_page,
            vault_accent: self.vault_profile.appearance.accent.clone(),
            vault_themes,
            vault_theme: self.vault_profile.appearance.theme.clone(),
            vault_snippets,
            vault_snippet_selection: self.vault_profile.appearance.snippets.clone(),
            shortcut_capture: self.shortcut_capture.clone(),
            shortcut_pending: self
                .shortcut_pending
                .as_ref()
                .and_then(|modifiers| crate::ui::keymap::modifiers_label(*modifiers)),
            profile: self.profile.clone(),
            mcp: Some(self.workspace.core.mcp.status()),
            mcp_journal: self.workspace.core.mcp.journal(),
            vault_safe_mode: self.vault_profile.plugins.safe_mode,
            plugin_journal: milly_plugin_system::plugin_journal::PluginJournal::open(&self.workspace.data_dir).entries(),
            copied,
            trash_page,
            autostart: crate::autostart::available().then(crate::autostart::enabled),
            update: crate::updater::available().then(|| self.updater.status()),
            semantic: Some(self.semantic_state()),
            clouds: self.workspace.core.sync.each().map(|(cloud, service)| crate::ui::settings::schema::CloudState { cloud, status: service.status(), due: service.due(), last: service.last(), backup: service.backup() }).collect(),
            vault_sync: known.map(|known| known.sync),
            sync_large,
            sync_size,
            dictation: (dictation_active && aquilum_core::speech::supported()).then(|| self.dictation_state()),
            catalog: self.catalog.clone(),
            github: self.github.clone(),
            github_repo: self.github_repo.clone(),
            plugin_settings: self.plugin_host.plugin_settings(),
            installed_plugins: self.installed_plugins.clone(),
            plugin_page: self.plugin_page.clone(),
            plugin_inline: self.plugin_inline,
            plugin_scope: self.plugin_scope,
            plugin_tab: self.plugin_tab,
            plugin_query: self.plugin_search.clone(),
            secret_names: self.secrets.names(),
            secrets_warning: self.secrets.warning().map(str::to_owned),
        }
    }

    pub(in crate::app) fn show_settings(&mut self, root: &mut RenderRoot, section: Section) {
        if self.delegate_settings && !self.settings_only {
            self.settings_request = Some(super::SettingsWindowRequest {
                section,
                listing: false,
                search: false,
            });
            return;
        }
        self.present_settings(root, section, false);
    }

    fn present_settings(&mut self, root: &mut RenderRoot, section: Section, listing: bool) {
        let requested = section;
        let section = self.available_section(section);
        // A settings page owned by a built-in plugin (Dictation, Reader) is
        // not an application section: it opens inside that plugin's page.
        if let Some(id) = section.builtin_plugin_id()
            && Section::for_builtin_plugin(id).is_some()
            && self.plugin_enabled(id)
        {
            self.present_plugin_page(root, id, listing);
            return;
        }
        let explicit_scope = plugin_scope_for(section);
        let legacy_builtin =
            explicit_scope == Some(PluginScope::Builtin) || requested.builtin_plugin_id().is_some();
        let section = if explicit_scope.is_some() {
            Section::Plugins
        } else {
            section
        };
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        self.plugin_scope = if let Some(scope) = explicit_scope {
            scope
        } else if legacy_builtin {
            PluginScope::Builtin
        } else if section == Section::Plugins {
            PluginScope::default()
        } else {
            self.plugin_scope
        };
        self.plugin_page = None;
        self.plugin_inline = false;
        self.plugin_tab = Default::default();
        self.plugin_search.clear();
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(section, None, 0);
        let (layer, mut dialog) = settings::dialog(&config, &ctx, section);
        dialog.listing = listing;
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Settings { dialog, menu: None });
        self.fit_settings(root);
    }

    /// Open the Plugins section directly on one plugin's settings page.
    pub(in crate::app) fn present_plugin_page(&mut self, root: &mut RenderRoot, plugin_id: &str, listing: bool) {
        self.present_plugin_page_mode(root, plugin_id, listing, false);
    }

    fn present_plugin_page_mode(
        &mut self,
        root: &mut RenderRoot,
        plugin_id: &str,
        listing: bool,
        windowed: bool,
    ) {
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        let plugin = self.installed_plugins.iter().find(|plugin| plugin.id == plugin_id);
        let source_builtin = plugin.is_some_and(|plugin| plugin.source == crate::plugins::PluginSource::BuiltIn);
        let name = plugin.map_or_else(|| plugin_id.to_owned(), schema::plugin_title);
        self.plugin_scope = if source_builtin { PluginScope::Builtin } else { PluginScope::ThirdParty };
        self.plugin_page = Some(plugin_id.to_owned());
        self.plugin_inline = false;
        self.plugin_tab = Default::default();
        self.plugin_search.clear();
        let config = self.workspace.core.settings.get_config();
        let ctx = self.settings_context(Section::Plugins, None, 0);
        let (layer, mut dialog) = if windowed {
            settings::window_dialog(&config, &ctx, Section::Plugins)
        } else {
            settings::dialog(&config, &ctx, Section::Plugins)
        };
        dialog.listing = listing;
        let title = dialog.title;
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Settings { dialog, menu: None });
        title.edit(root, |mut label| Label::set_text(&mut label, &name));
        self.fit_settings(root);
    }

    pub(in crate::app) fn fit_settings(&mut self, root: &mut RenderRoot) {
        let screen = self.interface.screen();
        let reload = matches!(
            &self.popup,
            Some(Popup::Settings { dialog, .. }) if dialog.screen.compact != screen.compact && dialog.searching()
        );
        if reload {
            self.reload_settings(root);
            return;
        }
        let Some((section, copied, trash_page)) = self.popup.as_ref().and_then(|popup| match popup {
            Popup::Settings { dialog, .. } => Some((dialog.section, dialog.copied, dialog.trash_page)),
            _ => None,
        }) else {
            return;
        };
        let ctx = self.settings_context(section, copied, trash_page);
        if let Some(Popup::Settings { dialog, .. }) = &mut self.popup {
            dialog.fit(root, screen, &ctx);
        }
    }

    pub(super) fn rebuild(&mut self, root: &mut RenderRoot) {
        self.replace_root(root);
        self.reload_settings(root);
    }

    fn keep(&mut self, dialog: SettingsDialog, menu: Option<OpenMenu>, effect: Effect, root: &mut RenderRoot) -> Outcome {
        self.popup = Some(Popup::Settings { dialog, menu });
        self.finish(root, effect)
    }

    pub(in crate::app) fn finish(&mut self, root: &mut RenderRoot, effect: Effect) -> Outcome {
        self.apply_reader_settings(root);
        let outcome = match effect {
            Effect::None => Outcome::default(),
            Effect::Dictation => {
                self.refresh_dictation_controls(root);
                Outcome::default()
            }
            Effect::Repaint => {
                if let Some(ids) = &self.note_ids {
                    ids.body.edit(root, |mut body| crate::ui::editor::TextEditor::refresh_embeds(&mut body));
                }
                Outcome::default()
            }
            Effect::Smart(smart) => {
                if let Some(ids) = &self.note_ids {
                    ids.body.edit(root, |mut body| TextEditor::set_smart(&mut body, smart));
                }
                Outcome::default()
            }
            Effect::Rescale => Outcome { rescale: true, ..Outcome::default() },
            Effect::Density => {
                self.restyle(root, false, None);
                self.refresh_settings(root);
                Outcome { rescale: true, ..Outcome::default() }
            }
            Effect::Panel => {
                self.refresh_analysis(root);
                Outcome::default()
            }
            Effect::Content => {
                self.refresh_settings(root);
                self.refresh_analysis(root);
                Outcome::default()
            }
            Effect::Note => {
                self.capture_view(root);
                self.render_note(root);
                Outcome::default()
            }
            Effect::Restyle(fonts, rows) => {
                self.restyle(root, fonts, None);
                if rows {
                    self.refresh_settings(root);
                }
                Outcome::default()
            }
            Effect::Everything => {
                self.rebuild(root);
                Outcome::default()
            }
        };
        self.sync_notices(root);
        outcome
    }

    pub fn settings_key(&mut self, root: &mut RenderRoot, key: &Key, modifiers: Modifiers) -> Option<Outcome> {
        let direction = match keymap::command(&[Scope::Number], key, modifiers)? {
            Command::Increase => 1.0,
            Command::Decrease => -1.0,
            _ => return None,
        };
        let field = root.focused_widget()?;
        let &Binding::Number { setter, .. } = self.popup_bindings()?.get(&field)? else { return None };
        let mut bindings = std::mem::take(self.popup_bindings()?);
        let effect = self.step_number(root, &mut bindings, field, direction);
        if let Some(Binding::Number { number, .. }) = bindings.get(&field) {
            let text = schema::format_number(number.value);
            self.typing = Some((setter, text.clone(), text.len()));
        }
        if let Some(slot) = self.popup_bindings() {
            *slot = bindings;
        }
        Some(self.finish(root, effect))
    }

    /// Update the pending modifier hint while Settings -> Shortcuts records.
    pub fn capture_shortcut_modifiers(&mut self, root: &mut RenderRoot, modifiers: &Modifiers) {
        if self.shortcut_capture.is_some() {
            self.set_shortcut_pending(root, *modifiers);
        }
    }

    fn set_shortcut_pending(&mut self, root: &mut RenderRoot, modifiers: Modifiers) -> bool {
        let next = keymap::modifiers_label(modifiers).is_some().then_some(modifiers);
        if self.shortcut_pending == next {
            return false;
        }
        self.shortcut_pending = next;
        self.refresh_settings(root);
        true
    }

    /// Capture the next key chord while Settings -> Shortcuts is recording.
    /// Returns `None` when no capture is active so the host handles normally.
    pub fn capture_shortcut_key(&mut self, root: &mut RenderRoot, key: &Key, modifiers: Modifiers) -> Option<Outcome> {
        let binding = self.shortcut_capture.clone()?;
        self.typing = None;
        if matches!(key, Key::Named(masonry::core::keyboard::NamedKey::Escape)) {
            self.shortcut_capture = None;
            self.shortcut_pending = None;
            self.refresh_settings(root);
            return Some(Outcome::default());
        }
        let Some(chord) = keymap::Chord::from_key(key, modifiers) else {
            self.set_shortcut_pending(root, modifiers);
            return Some(Outcome::default());
        };
        if let Some(other) = keymap::conflict(&binding, &chord) {
            let action = t(&format!("settings.shortcuts.{}", other.label));
            let keys = chord.label();
            self.notify_info(root, crate::i18n::t_with("settings.shortcuts.conflict", &[("keys", keys.as_str()), ("action", action.as_str())]));
            self.set_shortcut_pending(root, modifiers);
            return Some(Outcome::default());
        }
        let mut config = self.workspace.core.settings.get_config();
        config.ui.shortcuts.insert(binding, chord.storage());
        if let Err(error) = self.workspace.core.settings.update_config(config) {
            report!("settings save failed: {error}");
            self.queue_fail(error);
            return Some(Outcome::default());
        }
        self.sync_shortcuts();
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        self.refresh_settings(root);
        Some(Outcome::default())
    }

    fn popup_bindings(&mut self) -> Option<&mut HashMap<WidgetId, Binding>> {
        match &mut self.popup {
            Some(Popup::Settings { dialog, menu: None }) => Some(&mut dialog.bindings),
            _ => None,
        }
    }
}

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::bindings::same_setter;
use super::{App, Effect, OpenMenu, Outcome, Popup};
use crate::ui::dialog::DialogAnswer;
use crate::ui::menu::{Menu, MenuChoice};
use crate::ui::settings::{Binding, SettingsDialog};
use crate::ui::settings::controls::{Changed, DropdownButton, Picked};
use crate::ui::settings::schema::{Action, ConfirmKind, Value};
use crate::ui::widgets::Pressed;

impl App {
    fn close_settings_for(&mut self, root: &mut RenderRoot, dialog_layer: WidgetId, menu: Option<OpenMenu>) {
        if let Some(menu) = menu
            && root.has_widget(menu.layer)
        {
            root.remove_layer(menu.layer);
        }
        if root.has_widget(dialog_layer) {
            root.remove_layer(dialog_layer);
        }
        self.shortcut_capture = None;
        self.shortcut_pending = None;
        self.dictation.watch(false);
    }

    pub(super) fn mark_plugin_scope_nav(
        root: &mut RenderRoot,
        dialog: &SettingsDialog,
        plugin_page: Option<&str>,
        scope: crate::ui::settings::schema::PluginScope,
    ) {
        use crate::ui::settings::schema::PluginScope;
        for &(nav, item) in &dialog.nav {
            let active = plugin_page.is_none()
                && match item {
                    crate::ui::settings::schema::Section::BuiltinPlugins => scope == PluginScope::Builtin,
                    crate::ui::settings::schema::Section::ThirdPartyPlugins => scope == PluginScope::ThirdParty,
                    _ => false,
                };
            root.edit_widget(nav, |mut w| crate::ui::widgets::ItemButton::set_active(&mut w.downcast(), active));
        }
        for (nav, candidate) in &dialog.plugin_nav {
            root.edit_widget(*nav, |mut w| {
                crate::ui::widgets::ItemButton::set_active(&mut w.downcast(), plugin_page == Some(candidate.as_str()))
            });
        }
    }

    /// Scroll the settings navigation so the plugin's sidebar row (the new
    /// active section) is visible.
    pub(super) fn reveal_plugin_nav(root: &mut RenderRoot, dialog: &SettingsDialog, plugin_id: &str) {
        let Some((nav, _)) = dialog.plugin_nav.iter().find(|(_, id)| id == plugin_id) else { return };
        let Some(row) = root.get_widget(*nav).map(|w| w.ctx().bounding_box()) else { return };
        let Some(view) = root.get_widget(dialog.list.id()).map(|w| w.ctx().bounding_box()) else { return };
        let pad = crate::ui::tokens::size::SPACE_8;
        let delta = if row.y1 > view.y1 {
            row.y1 - view.y1 + pad
        } else if row.y0 < view.y0 {
            -(view.y0 - row.y0 + pad)
        } else {
            0.0
        };
        if delta != 0.0 {
            dialog.list.edit(root, |mut area| crate::ui::scroll::ScrollArea::scroll_by(&mut area, delta));
        }
    }

    pub(in crate::app) fn on_settings_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Outcome {
        self.typing = None;
        let Some(Popup::Settings { mut dialog, menu }) = self.popup.take_if(|popup| matches!(popup, Popup::Settings { .. })) else { return Outcome::default() };
        if let Some(moved) = action.downcast_ref::<crate::ui::dialog::DialogMoved>() {
            if !dialog.screen.compact {
                root.edit_widget(dialog.layer, |mut w| crate::ui::dialog::Modal::move_by(&mut w.downcast(), moved.dx, moved.dy));
            }
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }
        if let Some(titlebar) = action.downcast_ref::<crate::ui::titlebar::TitlebarAction>() {
            self.popup = Some(Popup::Settings { dialog, menu });
            return match titlebar {
                crate::ui::titlebar::TitlebarAction::Drag => Outcome {
                    window: Some(crate::app::WindowCommand::Drag),
                    ..Outcome::default()
                },
                crate::ui::titlebar::TitlebarAction::ToggleMaximize => Outcome {
                    window: Some(crate::app::WindowCommand::ToggleMaximize),
                    ..Outcome::default()
                },
                crate::ui::titlebar::TitlebarAction::Minimize => Outcome {
                    window: Some(crate::app::WindowCommand::Minimize),
                    ..Outcome::default()
                },
                crate::ui::titlebar::TitlebarAction::CloseWindow => Outcome {
                    window: Some(crate::app::WindowCommand::Close),
                    ..Outcome::default()
                },
                _ => Outcome::default(),
            };
        }
        let mut effect = Effect::None;

        if let Some((_, ConfirmKind::McpConfirmation(review))) = dialog.confirm.as_mut()
            && review.toggle(id, action)
        {
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }

        let answered = match crate::app::confirm::poll_confirm(&mut dialog.confirm, id, action) {
            crate::app::confirm::ConfirmPoll::Idle => None,
            crate::app::confirm::ConfirmPoll::Pending => {
                self.popup = Some(Popup::Settings { dialog, menu });
                return Outcome::default();
            }
            crate::app::confirm::ConfirmPoll::Answered(answered) => Some(answered),
        };
        if let Some(answered) = answered {
            let (answer, kind) = (answered.answer, answered.kind);
            crate::ui::dialog::close(root, answered.layer);
            root.focus_on(Some(dialog.layer));
            match kind {
                crate::ui::settings::schema::ConfirmKind::McpConfirmation(review) => {
                    self.answer_mcp_review(review, answer);
                }
                crate::ui::settings::schema::ConfirmKind::CatalogInstallConfirm { id } => {
                    if answer == DialogAnswer::Confirm {
                        effect = self.confirm_catalog_install(&id);
                    } else {
                        self.cancel_catalog_install(&id);
                        effect = Effect::Content;
                    }
                }
                kind if answer == DialogAnswer::Confirm => match kind {
                    crate::ui::settings::schema::ConfirmKind::Wipe(wipe) => {
                        self.wipe(root, wipe);
                        effect = Effect::Content;
                    }
                    crate::ui::settings::schema::ConfirmKind::Rollback { id, version } => {
                        effect = self.rollback_catalog(&id, &version);
                    }
                    crate::ui::settings::schema::ConfirmKind::ClearCache => {
                        effect = self.clear_catalog_cache();
                    }
                    crate::ui::settings::schema::ConfirmKind::GithubUpdateConfirm { .. } => {
                        effect = self.install_github();
                    }
                    crate::ui::settings::schema::ConfirmKind::PluginPermissions { index, enable } => {
                        if self.confirm_plugin_permissions(index, enable) {
                            effect = Effect::Everything;
                        } else {
                            effect = Effect::Content;
                        }
                    }
                    crate::ui::settings::schema::ConfirmKind::TrustVault { plugin } => {
                        effect = self.trust_and_enable(&plugin);
                    }
                    crate::ui::settings::schema::ConfirmKind::CatalogInstallConfirm { .. } => {}
                    crate::ui::settings::schema::ConfirmKind::McpConfirmation(_) => {}
                },
                _ => {}
            }
            return self.keep(dialog, menu, effect, root);
        }

        if let Some(text_action) = action.downcast_ref::<crate::ui::editor::TextAction>()
            && id == dialog.search.id()
        {
            if let crate::ui::editor::TextAction::Changed(text) | crate::ui::editor::TextAction::Entered(text) = text_action {
                self.apply_settings_query(root, &mut dialog, text);
            }
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }
        if id == dialog.search_clear.id() && action.downcast_ref::<Pressed>().is_some() {
            self.reset_settings_search(root, &mut dialog);
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }

        if let Some(picked) = action.downcast_ref::<Picked>() {
            let Some(menu) = menu else {
                self.popup = Some(Popup::Settings { dialog, menu: None });
                return Outcome::default();
            };
            let hex = match picked {
                Picked::Color(hex) => {
                    self.preview_color(root, &mut dialog, menu.button, hex);
                    self.popup = Some(Popup::Settings { dialog, menu: Some(menu) });
                    return Outcome::default();
                }
                Picked::Closed(hex) => hex.clone(),
            };
            root.focus_on(Some(dialog.layer));
            if let Some(&Binding::Color(setter)) = dialog.bindings.get(&menu.button) {
                effect = self.apply(setter, Value::Text(hex));
            }
            return self.keep(dialog, None, effect, root);
        }

        if let Some(menu) = menu {
            if !root.has_widget(menu.button) {
                if root.has_widget(menu.layer) { root.remove_layer(menu.layer); }
                self.popup = Some(Popup::Settings { dialog, menu: None });
                self.refresh_settings(root);
                return Outcome::default();
            }
            if id == menu.button && matches!(action.downcast_ref::<Changed>(), Some(Changed::OpenColor(_))) {
                root.remove_layer(menu.layer);
                root.focus_on(Some(dialog.layer));
                if let Some(&Binding::Color(setter)) = dialog.bindings.get(&menu.button) {
                    let typed = dialog.bindings.values().find_map(|b| match b {
                        Binding::Text { setter: s, value, .. } if same_setter(*s, setter) => Some(value.clone()),
                        _ => None,
                    });
                    if let Some(hex) = typed {
                        effect = self.apply(setter, Value::Text(hex));
                    }
                }
                return self.keep(dialog, None, effect, root);
            }
            if id == menu.button && matches!(action.downcast_ref::<Changed>(), Some(Changed::OpenMenu(_))) {
                root.remove_layer(menu.layer);
                root.edit_widget(menu.button, |mut w| DropdownButton::set_open(&mut w.downcast(), false));
                root.focus_on(Some(dialog.layer));
                self.popup = Some(Popup::Settings { dialog, menu: None });
                return Outcome::default();
            }
            if action.downcast_ref::<MenuChoice>().is_some() && matches!(dialog.bindings.get(&menu.button), Some(Binding::Dropdown { .. })) {
                root.edit_widget(menu.button, |mut w| DropdownButton::set_open(&mut w.downcast(), false));
            }
            match action.downcast_ref::<MenuChoice>() {
                Some(MenuChoice::Item(index)) => {
                    root.remove_layer(menu.layer);
                    if let Some(Binding::Button(Action::Menu(items))) = dialog.bindings.get(&menu.button) {
                        let chosen = items[*index].action.clone();
                        effect = self.press(root, &mut dialog, chosen);
                    } else if let Some(Binding::Dropdown { setter, options, selected }) = dialog.bindings.get_mut(&menu.button) {
                        *selected = *index;
                        let label = options.get(*index).cloned().unwrap_or_default();
                        let setter = *setter;
                        root.edit_widget(menu.button, |mut w| DropdownButton::set_label(&mut w.downcast(), &label));
                        let value = match &menu.devices {
                            Some(devices) => Value::Text(index.checked_sub(1).and_then(|at| devices.get(at)).map(|device| device.id.clone()).unwrap_or_default()),
                            None => Value::Index(*index),
                        };
                        effect = self.apply(setter, value);
                    }
                    root.focus_on(Some(dialog.layer));
                    self.popup = Some(Popup::Settings { dialog, menu: None });
                }
                Some(MenuChoice::Dismissed) => {
                    root.focus_on(Some(dialog.layer));
                    self.popup = Some(Popup::Settings { dialog, menu: None });
                }
                None | Some(MenuChoice::Hover(_) | MenuChoice::Sub(..) | MenuChoice::CloseSub | MenuChoice::Next | MenuChoice::Previous | MenuChoice::Open) => {
                    self.popup = Some(Popup::Settings { dialog, menu: Some(menu) });
                }
            }
            let outcome = self.finish(root, effect);
            if matches!(&self.popup, Some(Popup::Settings { menu: None, .. })) {
                self.refresh_settings(root);
            }
            return outcome;
        }

        let closing = (id == dialog.layer && matches!(action.downcast_ref::<DialogAnswer>(), Some(DialogAnswer::Cancel)))
            || (dialog.is_close(id) && action.downcast_ref::<Pressed>().is_some());
        if closing {
            self.shortcut_capture = None;
            self.shortcut_pending = None;
            self.dictation.watch(false);
            if self.settings_only {
                if root.has_widget(dialog.layer) {
                    root.remove_layer(dialog.layer);
                }
                return Outcome {
                    window: Some(crate::app::WindowCommand::Close),
                    ..Outcome::default()
                };
            }
            crate::ui::dialog::close(root, dialog.layer);
            return Outcome::default();
        }

        if action.downcast_ref::<Pressed>().is_some() {
            if id == dialog.back && self.plugin_page.is_some() {
                let effect = self.press(root, &mut dialog, Action::PluginBack);
                self.keep(dialog, menu, effect, root);
                return Outcome::default();
            }
            let searching = dialog.searching();
            if let Some(plugin_id) = dialog.plugin_nav.iter().find(|(nav, _)| *nav == id).map(|(_, id)| id.clone()) {
                if searching {
                    self.clear_settings_search(root, &mut dialog);
                }
                let plugin = self.installed_plugins.iter().find(|plugin| plugin.id == plugin_id).cloned();
                let builtin = plugin.as_ref().is_some_and(|plugin| plugin.source == crate::plugins::PluginSource::BuiltIn);
                let scope = if builtin { crate::ui::settings::schema::PluginScope::Builtin } else { crate::ui::settings::schema::PluginScope::ThirdParty };
                self.plugin_scope = scope;
                self.plugin_page = Some(plugin_id.clone());
                self.plugin_tab = Default::default();
                self.plugin_search.clear();
                let name = plugin.map_or_else(|| plugin_id.clone(), |plugin| crate::ui::settings::schema::plugin_title(&plugin));
                dialog.section = crate::ui::settings::schema::Section::Plugins;
                dialog.title.edit(root, |mut title| crate::ui::widgets::Label::set_text(&mut title, &name));
                Self::mark_plugin_scope_nav(root, &dialog, Some(&plugin_id), scope);
                dialog.show_list(root, false);
                self.render_settings_section(root, &mut dialog, crate::ui::settings::schema::Section::Plugins);
                self.popup = Some(Popup::Settings { dialog, menu: None });
                return Outcome::default();
            }
            let section = dialog.nav.iter().chain(dialog.results.iter()).find(|(nav, _)| *nav == id).map(|&(_, section)| section);
            if let Some(section) = section {
                if searching {
                    self.clear_settings_search(root, &mut dialog);
                }
                self.select_section(root, &mut dialog, section);
                dialog.show_list(root, false);
                if searching {
                    root.focus_on(Some(dialog.layer));
                }
                self.popup = Some(Popup::Settings { dialog, menu: None });
                return Outcome::default();
            }
            if id == dialog.back {
                dialog.show_list(root, true);
                self.popup = Some(Popup::Settings { dialog, menu: None });
                return Outcome::default();
            }
        }

        if action.downcast_ref::<Pressed>().is_some() {
            match dialog.bindings.get(&id) {
                Some(Binding::Button(Action::WhatsNew)) => {
                    self.close_settings_for(root, dialog.layer, menu);
                    self.open_whats_new(root);
                    return Outcome::default();
                }
                Some(Binding::Button(Action::OpenExtensions)) => {
                    self.close_settings_for(root, dialog.layer, menu);
                    self.open_extensions(root);
                    return Outcome::default();
                }
                _ => {}
            }
        }

        if let Some(crate::ui::settings::controls::Changed::Bool(true)) = action.downcast_ref::<crate::ui::settings::controls::Changed>()
            && let Some(Binding::Switch(crate::ui::settings::schema::Setter::PluginEnabled(index))) = dialog.bindings.get(&id)
            && let Some(confirm) = self.ask_plugin_trust(root, *index)
        {
            let plugin = self.installed_plugins[*index].id.clone();
            dialog.confirm = Some((confirm, ConfirmKind::TrustVault { plugin }));
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }

        if let Some(crate::ui::settings::controls::Changed::Bool(true)) = action.downcast_ref::<crate::ui::settings::controls::Changed>()
            && let Some(Binding::Switch(crate::ui::settings::schema::Setter::PluginEnabled(index))) = dialog.bindings.get(&id)
            && let Some(missing) = self.pending_enable_permissions(*index)
        {
            let index = *index;
            let info = self.installed_plugins.get(index).cloned();
            let (name, permissions) = match info {
                Some(info) => {
                    let permissions = missing
                        .iter()
                        .map(|id| crate::plugin_update::permission_label(id))
                        .collect::<Vec<_>>()
                        .join(" · ");
                    (info.name, permissions)
                }
                None => (String::new(), missing.join(" · ")),
            };
            let description = crate::i18n::t_with(
                "settings.plugins.permissionsConfirmDescription",
                &[("plugin", &name), ("permissions", &permissions)],
            );
            let confirm = crate::app::confirm::add_confirm_dialog(
                root,
                &crate::i18n::t("settings.plugins.permissionsConfirmTitle"),
                &description,
                &crate::i18n::t("common.cancel"),
                &crate::i18n::t("settings.plugins.allowPermissions"),
            );
            dialog.confirm = Some((
                confirm,
                crate::ui::settings::schema::ConfirmKind::PluginPermissions { index, enable: true },
            ));
            self.popup = Some(Popup::Settings { dialog, menu });
            return Outcome::default();
        }

        let (mut effect, mut menu) = self.on_binding(root, &mut dialog.bindings, id, action);
        if action.downcast_ref::<Pressed>().is_some()
            && let Some(Binding::Button(button)) = dialog.bindings.get(&id)
        {
            match button.clone() {
                Action::Menu(items) => {
                    use crate::ui::settings::schema::ButtonIcon;
                    let icon = |icon: Option<ButtonIcon>| {
                        icon.map(|icon| match icon {
                            ButtonIcon::Folder => crate::ui::icons::FOLDER,
                            ButtonIcon::Trash => crate::ui::icons::TRASH,
                            ButtonIcon::Upload => crate::ui::icons::UPLOAD,
                            ButtonIcon::Copy => crate::ui::icons::COPY,
                            ButtonIcon::Copied => crate::ui::icons::CHECK,
                            ButtonIcon::More => crate::ui::icons::MORE_HORIZONTAL,
                            ButtonIcon::Undo => crate::ui::icons::UNDO,
                            ButtonIcon::Settings => crate::ui::icons::SETTINGS,
                        })
                    };
                    let entries: Vec<crate::ui::menu::Entry<'_>> = items
                        .iter()
                        .map(|item| {
                            crate::ui::menu::Entry::new(item.label.as_str())
                                .icon(icon(item.icon))
                                .disabled(!item.enabled)
                        })
                        .collect();
                    let list = Menu::entries("", &entries);
                    let (layer, trigger) = (list.id(), root.get_widget(id).map(|button| button.ctx().bounding_box()));
                    root.add_layer(list, Point::ZERO);
                    self.place_layer(root, layer, trigger.unwrap_or_default());
                    root.focus_on(Some(layer));
                    menu = Some(OpenMenu { layer, button: id, devices: None });
                }
                button => effect = self.press(root, &mut dialog, button),
            }
        }
        self.keep(dialog, menu, effect, root)
    }
}

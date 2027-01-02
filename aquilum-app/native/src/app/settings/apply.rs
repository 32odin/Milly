use super::*;
use aquilum_core::speech::Tier;
use crate::ui::settings::schema::PluginTab;
use crate::ui::widgets::Label;
use milly_api::SettingValue;

pub(in crate::app) fn show_confirm(
    root: &mut RenderRoot,
    dialog: &mut SettingsDialog,
    (layer, confirm): (masonry::core::NewWidget<crate::ui::dialog::Modal>, crate::ui::dialog::DialogIds),
    kind: crate::ui::settings::schema::ConfirmKind,
) {
    root.add_layer(layer, Point::ORIGIN);
    root.focus_on(Some(confirm.cancel()));
    dialog.confirm = Some((confirm, kind));
}

fn permission_list(ids: &[String]) -> String {
    ids.iter()
        .map(|id| crate::plugin_update::permission_label(id))
        .collect::<Vec<_>>()
        .join(" · ")
}

fn secret_draft(root: &RenderRoot, dialog: &SettingsDialog, matches: impl Fn(&Setter) -> bool) -> Option<String> {
    dialog.bindings.values().find_map(|binding| match binding {
        Binding::Secret { setter, field } if matches(setter) => field.get(root).map(|field| field.inner().text().to_owned()),
        _ => None,
    })
}

impl App {
    /// Trust the open vault and turn on the plugin the user asked for. Dangerous
    /// permissions of a safe-mode pack still need their own confirmation.
    pub(in crate::app) fn trust_and_enable(&mut self, plugin: &str) -> Effect {
        let Some(vault) = self.workspace.root.folder().map(Path::to_path_buf) else { return Effect::None };
        self.answer_vault_trust(&vault, true);
        self.install_plugins();
        if let Some(index) = self.installed_plugins.iter().position(|info| info.id == plugin && !info.enabled)
            && self.pending_enable_permissions(index).is_none()
        {
            self.apply(Setter::PluginEnabled(index), Value::Bool(true));
        }
        Effect::Everything
    }

    pub(super) fn press(&mut self, root: &mut RenderRoot, dialog: &mut SettingsDialog, action: Action) -> Effect {
        let core = &self.workspace.core;
        let workspace = self.tree.root().map(Path::to_path_buf);
        match action {
            Action::DictationDownload => {
                let tier = Tier::from_key(&core.settings.get_config().dictation.model);
                let job = self.dictation.download(tier);
                self.own(job);
                self.spoken.track_download(self.dictation.progress());
                self.refresh_dictation_controls(root);
                Effect::Content
            }
            Action::DictationCancel => {
                self.dictation.cancel();
                Effect::None
            }
            Action::DictationRemove => {
                if let Err(error) = self.dictation.remove() {
                    report!("модели диктовки не удалены: {error}");
                    self.fail(root, error);
                }
                self.refresh_dictation_controls(root);
                Effect::Content
            }
            Action::OpenTrash => {
                if let Some(workspace) = workspace {
                    match ensure_trash_impl(&workspace) {
                        Ok(path) => system::open(&path),
                        Err(error) => {
                            report!("корзина не открыта: {error:?}");
                            self.fail(root, format!("{error:?}"));
                        }
                    }
                }
                Effect::None
            }
            Action::OpenVaultFolder => {
                if let Some(workspace) = workspace {
                    let target = workspace.to_string_lossy();
                    system::open(&target);
                }
                Effect::None
            }
            Action::Wipe(wipe) => {
                let dialog_ui = ConfirmDialog::danger(&t(&wipe.key("clearTitle")), &t(&wipe.key("clearDescription")), &t("common.cancel"), &t(&wipe.key("clearConfirm")));
                show_confirm(root, dialog, dialog_ui, crate::ui::settings::schema::ConfirmKind::Wipe(wipe));
                Effect::None
            }
            Action::SyncConnect(cloud, backup) => {
                match core.sync.get(cloud).connect(core, system::login_links(), backup) {
                    Ok(url) => system::open_url(&url),
                    Err(error) => {
                        report!("вход в {cloud:?} не начат: {error}");
                        self.fail(root, error);
                    }
                }
                Effect::Content
            }
            Action::SyncDisconnect(cloud) => {
                if let Err(error) = core.sync.get(cloud).disconnect() {
                    report!("{cloud:?} не отключён до конца: {error}");
                    self.fail(root, error);
                }
                Effect::Content
            }
            Action::SyncAllowDeletions(cloud) => {
                if let Some(root) = workspace.as_deref() {
                    core.sync.allow_deletions_for(cloud, root);
                }
                Effect::Content
            }
            Action::SyncMakeMain(cloud) => {
                core.sync.make_main(core, cloud);
                Effect::Content
            }
            Action::Trash(path) => {
                let Some(workspace) = workspace else { return Effect::None };
                if let Err(error) = gate::trash(core, &workspace, &workspace.join(path)) {
                    report!("файл не убран в корзину: {error:?}");
                    self.fail(root, format!("{error:?}"));
                }
                Effect::Content
            }
            Action::SyncSend(paths) => {
                if let Some(root) = workspace.as_deref() {
                    core.sync.allow_for(root, paths);
                }
                Effect::Content
            }
            Action::Reveal(path) => {
                if let Some(workspace) = workspace {
                    system::reveal(&workspace.join(path));
                }
                Effect::None
            }
            Action::Restore(id) => {
                let Some(workspace) = workspace else { return Effect::None };
                if let Err(error) = gate::restore_deletion(core, &workspace, &id) {
                    report!("заметка не восстановлена: {error:?}");
                    self.fail(root, format!("{error:?}"));
                }
                Effect::Content
            }
            Action::TrashPage(page) => {
                dialog.trash_page = page;
                Effect::Content
            }
            Action::CreateTemplates => {
                let Some(workspace) = workspace else { return Effect::None };
                crate::app::templates::write_starters(core, &schema::templates_path(&workspace, &core.settings.get_config().templates.folder));
                Effect::Content
            }
            Action::SemanticChooseModel => self.semantic_choose_model(),
            Action::SemanticRebuild => self.semantic_rebuild_index(),
            Action::SemanticRemoveIndex => self.semantic_remove_index(),
            Action::CheckUpdates => {
                self.updater.check();
                Effect::Content
            }
            Action::WhatsNew => Effect::None,
            Action::InstallUpdate => {
                self.updater.install();
                Effect::Content
            }
            Action::OpenExtensions => Effect::None,
            Action::CatalogRefresh => self.refresh_catalog(),
            Action::ThemeInstall(_) => Effect::None,
            Action::PresetInstall(_) => Effect::None,
            Action::PluginReload => {
                self.save_plugin_settings();
                self.install_plugins();
                Effect::Everything
            }
            Action::CatalogInstall(id) => self.install_catalog(&id),
            Action::CatalogRollback(id, version) => {
                let dialog_ui = ConfirmDialog::danger(
                    &t("settings.plugins.rollbackTitle"),
                    &crate::i18n::t_with("settings.plugins.rollbackDescription", &[("id", &id), ("version", &version)]),
                    &t("common.cancel"),
                    &t("settings.plugins.rollback"),
                );
                show_confirm(root, dialog, dialog_ui, crate::ui::settings::schema::ConfirmKind::Rollback { id, version });
                Effect::None
            }
            Action::CatalogClearCache => {
                let dialog_ui = ConfirmDialog::danger(
                    &t("settings.plugins.clearCacheTitle"),
                    &t("settings.plugins.clearCacheDescription"),
                    &t("common.cancel"),
                    &t("settings.plugins.clearCache"),
                );
                show_confirm(root, dialog, dialog_ui, crate::ui::settings::schema::ConfirmKind::ClearCache);
                Effect::None
            }
            Action::GithubCheck => self.check_github(),
            Action::GithubCheckUpdate(id) => self.check_github_update(&id),
            Action::GithubSelectAsset(index) => self.select_github_asset(index),
            Action::GithubInstall => self.install_github(),
            Action::GithubInstallConfirm => {
                let Some(asset) = self
                    .github
                    .release
                    .as_ref()
                    .and_then(|release| {
                        self.github
                            .selected
                            .and_then(|index| release.assets.get(index))
                    })
                    .cloned()
                else {
                    return self.install_github();
                };
                let installed = self.github.target.as_ref().and_then(|id| {
                    self.installed_plugins
                        .iter()
                        .find(|plugin| &plugin.id == id)
                        .cloned()
                });
                if let Some(plugin) = installed {
                    let id = plugin.id.clone();
                    let mut added = crate::plugin_update::added_permissions(&plugin, &asset.manifest);
                    for permission in crate::plugins::missing_grants(&self.vault_profile.plugins, &id, &asset.manifest.permissions) {
                        if !added.contains(&permission) {
                            added.push(permission);
                        }
                    }
                    let permissions = crate::plugin_update::labels(&added);
                    let description = crate::i18n::t_with(
                        "settings.plugins.updateConfirmDescription",
                        &[
                            ("id", id.as_str()),
                            ("from", plugin.version.as_str()),
                            ("to", asset.manifest.version.as_str()),
                            ("permissions", permissions.as_str()),
                        ],
                    );
                    let dialog_ui = ConfirmDialog::new(
                        &t("settings.plugins.updateConfirmTitle"),
                        &description,
                        &t("common.cancel"),
                        &t("settings.plugins.update"),
                    );
                    show_confirm(root, dialog, dialog_ui, crate::ui::settings::schema::ConfirmKind::GithubUpdateConfirm { id });
                } else {
                    let dangerous =
                        crate::plugins::install_confirmation_permissions(&asset.manifest.permissions);
                    if dangerous.is_empty() {
                        return self.install_github();
                    }
                    let permissions = crate::plugin_update::labels(&dangerous);
                    let description = crate::i18n::t_with(
                        "settings.plugins.installPermissionsDescription",
                        &[
                            ("plugin", asset.manifest.name.as_str()),
                            ("version", asset.manifest.version.as_str()),
                            ("permissions", permissions.as_str()),
                        ],
                    );
                    let dialog_ui = ConfirmDialog::danger(
                        &t("settings.plugins.permissionsConfirmTitle"),
                        &description,
                        &t("common.cancel"),
                        &t("settings.plugins.installAndAllow"),
                    );
                    show_confirm(
                        root,
                        dialog,
                        dialog_ui,
                        crate::ui::settings::schema::ConfirmKind::GithubUpdateConfirm {
                            id: asset.manifest.id.clone(),
                        },
                    );
                }
                Effect::None
            }
            Action::GithubCancel => self.cancel_github(),
            Action::GithubTokenSave => {
                let draft = secret_draft(root, dialog, |setter| matches!(setter, Setter::GithubToken));
                let Some(draft) = draft.filter(|draft| !draft.is_empty()) else {
                    return Effect::None;
                };
                if let Err(error) = self.save_github_token(Some(&draft)) {
                    report!("{error}");
                    self.fail(root, &error);
                }
                Effect::Content
            }
            Action::GithubTokenClear => {
                if let Err(error) = self.save_github_token(None) {
                    report!("{error}");
                    self.fail(root, &error);
                }
                Effect::Content
            }
            Action::PluginGrant(index) => {
                let Some(info) = self.installed_plugins.get(index).cloned() else {
                    return Effect::None;
                };
                let permissions = if info.missing_permissions.is_empty() {
                    permission_list(&crate::plugins::dangerous_ids(&info.permissions).into_iter().map(str::to_owned).collect::<Vec<_>>())
                } else {
                    permission_list(&info.missing_permissions)
                };
                let description = crate::i18n::t_with(
                    "settings.plugins.permissionsConfirmDescription",
                    &[("plugin", &info.name), ("permissions", &permissions)],
                );
                let dialog_ui = ConfirmDialog::danger(
                    &t("settings.plugins.permissionsConfirmTitle"),
                    &description,
                    &t("common.cancel"),
                    &t("settings.plugins.allowPermissions"),
                );
                show_confirm(
                    root,
                    dialog,
                    dialog_ui,
                    crate::ui::settings::schema::ConfirmKind::PluginPermissions { index, enable: false },
                );
                Effect::None
            }
            Action::PluginJournalClear => {
                crate::plugins::PluginJournal::open(&self.workspace.data_dir).clear();
                Effect::Content
            }
            Action::PluginOpen(id) => {
                let plugin = self.installed_plugins.iter().find(|plugin| plugin.id == id).cloned();
                let name = plugin.map_or_else(|| id.clone(), |plugin| schema::plugin_title(&plugin));
                self.plugin_page = Some(id.clone());
                self.plugin_search.clear();
                dialog.title.edit(root, |mut title| Label::set_text(&mut title, &name));
                Self::mark_plugin_scope_nav(root, dialog, Some(&id), self.plugin_scope);
                Self::reveal_plugin_nav(root, dialog, &id);
                dialog.show_list(root, false);
                dialog.content.edit(root, |mut area| crate::ui::scroll::ScrollArea::set_offset(&mut area, 0.0));
                dialog.reveal.edit(root, |mut reveal| crate::ui::widgets::Reveal::replay(&mut reveal));
                Effect::Content
            }
            Action::PluginBack => {
                self.plugin_page = None;
                self.plugin_tab = Default::default();
                self.plugin_search.clear();
                let label = crate::ui::settings::heading(
                    dialog.section,
                    self.plugin_scope,
                    None,
                    &self.installed_plugins,
                );
                dialog.title.edit(root, |mut title| Label::set_text(&mut title, &label));
                Self::mark_plugin_scope_nav(root, dialog, None, self.plugin_scope);
                dialog.show_list(root, false);
                dialog.content.edit(root, |mut area| crate::ui::scroll::ScrollArea::set_offset(&mut area, 0.0));
                dialog.reveal.edit(root, |mut reveal| crate::ui::widgets::Reveal::replay(&mut reveal));
                Effect::Content
            }
            Action::PluginSecretSave(index) => {
                let draft = secret_draft(root, dialog, |setter| matches!(setter, Setter::Plugin(at) if *at == index));
                let Some(draft) = draft.filter(|draft| !draft.is_empty()) else {
                    return Effect::None;
                };
                if let Err(error) = self.set_plugin_secret(index, Some(&draft)) {
                    report!("{error}");
                    self.fail(root, &error);
                }
                Effect::Content
            }
            Action::PluginSecretClear(index) => {
                if let Err(error) = self.set_plugin_secret(index, None) {
                    report!("{error}");
                    self.fail(root, &error);
                }
                Effect::Content
            }
            Action::NewToken => self.apply(Setter::Config(|c, _| c.mcp.token = schema::new_token()), Value::Bool(true)),
            Action::McpJournalClear => {
                self.workspace.core.mcp.clear_journal();
                self.workspace.core.emit(aquilum_core::CoreEvent::McpJournalChanged);
                Effect::Content
            }
            Action::McpRollback(id) => {
                if let Err(error) = self.workspace.core.mcp.rollback(&self.workspace.core, id) {
                    report!("{error}");
                    self.fail(root, &error);
                }
                Effect::Content
            }
            Action::Copy(index, code) => {
                if crate::clipboard::copy(code) {
                    dialog.copied = Some(index);
                }
                Effect::Content
            }
            Action::OpenUrl(url) => {
                system::open_url(&url);
                Effect::None
            }
            Action::ShortcutCapture(key) => {
                self.shortcut_capture = Some(key);
                self.shortcut_pending = None;
                Effect::Content
            }
            Action::ResetShortcut(key) => {
                let mut config = self.workspace.core.settings.get_config();
                if config.ui.shortcuts.remove(&key).is_none() {
                    return Effect::None;
                }
                if let Err(error) = self.workspace.core.settings.update_config(config) {
                    report!("settings save failed: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                self.sync_shortcuts();
                Effect::Content
            }
            Action::ResetShortcuts => {
                let mut config = self.workspace.core.settings.get_config();
                if config.ui.shortcuts.is_empty() {
                    return Effect::None;
                }
                config.ui.shortcuts.clear();
                if let Err(error) = self.workspace.core.settings.update_config(config) {
                    report!("settings save failed: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                crate::ui::keymap::set_overrides([]);
                self.shortcut_capture = None;
                self.shortcut_pending = None;
                Effect::Content
            }
            Action::Menu(_) => Effect::None,
            Action::AppSettings(package) => {
                system::open(&format!("package:{package}"));
                Effect::None
            }
        }
    }

    pub(in crate::app) fn apply(&mut self, setter: Setter, value: Value) -> Effect {
        match setter {
            Setter::Scale => {
                let Value::Number(percent) = value else { return Effect::None };
                if self.interface.set_scale(percent / 100.0) { Effect::Rescale } else { Effect::None }
            }
            Setter::Autostart => {
                let Value::Bool(on) = value else { return Effect::None };
                if !crate::autostart::set(on) {
                    report!("автозапуск не изменён");
                    self.queue_error(t("error.autostartFailed"));
                }
                Effect::Content
            }
            Setter::Theme => {
                let Value::Index(index) = value else { return Effect::None };
                let workspace = self.tree.root().map(Path::to_path_buf);
                let custom = crate::vault_theme::installed(workspace.as_deref());
                let builtins = crate::ui::settings::schema::BUILTIN_THEMES;
                if index < builtins.len() {
                    let setting = builtins[index];
                    let Some(scope) = workspace else {
                        let mut config = self.workspace.core.settings.get_config();
                        if config.ui.theme == setting {
                            return Effect::None;
                        }
                        config.ui.theme = setting.to_owned();
                        if let Err(error) = self.workspace.core.settings.update_config(config) {
                            report!("settings save failed: {error}");
                            self.queue_fail(error);
                            return Effect::None;
                        }
                        return Effect::Restyle(false, true);
                    };
                    if self.vault_theme.is_none() && self.vault_profile.appearance.theme.as_deref() == Some(setting) {
                        return Effect::None;
                    }
                    let had_custom = self.vault_theme.is_some();
                    let mut profile = self.vault_profile.clone();
                    profile.appearance.theme = Some(setting.to_owned());
                    if let Err(error) = profile.save(&scope) {
                        report!("theme profile save failed: {error}");
                        self.queue_fail(error);
                        return Effect::None;
                    }
                    self.vault_profile = profile;
                    self.vault_theme = None;
                    if had_custom { Effect::Everything } else { Effect::Restyle(false, true) }
                } else {
                    let Some(id) = custom.get(index - builtins.len()).cloned() else { return Effect::None };
                    let Some(scope) = workspace else {
                        self.queue_fail(t("settings.plugins.onlyInVault"));
                        return Effect::None;
                    };
                    let (theme, error) = crate::vault_theme::load(Some(&scope), Some(&id));
                    if theme.is_none() {
                        let error = error.unwrap_or_else(|| format!("theme not found: {id}"));
                        report!("{error}");
                        self.queue_fail(error);
                        return Effect::None;
                    }
                    let mut profile = self.vault_profile.clone();
                    profile.appearance.theme = Some(id);
                    if let Err(error) = profile.save(&scope) {
                        report!("theme profile save failed: {error}");
                        self.queue_fail(error);
                        return Effect::None;
                    }
                    self.vault_profile = profile;
                    self.vault_theme = theme;
                    Effect::Everything
                }
            }
            Setter::Snippet(index) => {
                let Value::Bool(on) = value else { return Effect::None };
                let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
                    self.queue_fail(t("settings.plugins.onlyInVault"));
                    return Effect::None;
                };
                let installed = crate::vault_theme::installed_snippets(Some(&scope));
                let Some(name) = installed.get(index).cloned() else { return Effect::None };
                let mut profile = self.vault_profile.clone();
                let selected = profile.appearance.snippets.iter().any(|known| known == &name);
                if selected == on {
                    return Effect::None;
                }
                if on {
                    profile.appearance.snippets.push(name);
                } else {
                    profile.appearance.snippets.retain(|known| known != &name);
                }
                if let Err(error) = profile.save(&scope) {
                    report!("theme profile save failed: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                self.vault_profile = profile;
                let (snippets, issues) = crate::vault_theme::load_snippets(
                    Some(&scope),
                    &self.vault_profile.appearance.snippets,
                );
                for issue in issues {
                    report!("CSS snippet: {issue}");
                }
                self.vault_snippets = snippets;
                Effect::Restyle(false, true)
            }
            Setter::PanelTab(key) => {
                let Value::Bool(on) = value else { return Effect::None };
                let mut config = self.workspace.core.settings.get_config();
                let mut tabs = crate::links::Mode::visible(&config);
                if on {
                    if !tabs.iter().any(|mode| mode.key() == key) {
                        tabs = crate::links::Mode::ALL.into_iter().filter(|mode| mode.key() == key || tabs.contains(mode)).collect();
                    }
                } else {
                    if tabs.len() <= 1 {
                        return Effect::None;
                    }
                    tabs.retain(|mode| mode.key() != key);
                }
                let next: Vec<String> = tabs.into_iter().map(|mode| mode.key().to_owned()).collect();
                if config.ui.panel_tabs == next {
                    return Effect::None;
                }
                config.ui.panel_tabs = next;
                if let Err(error) = self.workspace.core.settings.update_config(config) {
                    report!("settings save failed: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                Effect::Everything
            }
            Setter::HomePage => {
                let (Value::Text(page), Some(root)) = (value, self.tree.root()) else { return Effect::None };
                if let Err(error) = self.workspace.core.ui_state.set_home_page(&root.to_string_lossy(), page.trim()) {
                    report!("домашняя страница не сохранена: {error:?}");
                    self.queue_fail(format!("{error:?}"));
                }
                self.refresh_home();
                Effect::None
            }
            Setter::Microphone | Setter::Playback => self.choose_dictation_device(matches!(setter, Setter::Microphone), value),
            Setter::PluginSearch => {
                let Value::Text(query) = value else { return Effect::None };
                if self.plugin_search == query {
                    return Effect::None;
                }
                self.plugin_search = query;
                Effect::Content
            }
            Setter::PluginTab => {
                let Value::Index(index) = value else { return Effect::None };
                let tab = if index == 1 { PluginTab::Advanced } else { PluginTab::Available };
                if self.plugin_tab == tab && self.plugin_page.is_none() {
                    return Effect::None;
                }
                self.plugin_tab = tab;
                self.plugin_page = None;
                self.plugin_search.clear();
                Effect::Content
            }
            Setter::GithubRepo => {
                if let Value::Text(repo) = value {
                    self.github_repo = repo;
                }
                Effect::None
            }
            Setter::GithubToken => Effect::None,
            Setter::PluginEnabled(index) => {
                let Some(info) = self.installed_plugins.get(index).cloned() else { return Effect::None };
                let Value::Bool(enabled) = value else { return Effect::None };
                if info.enabled == enabled {
                    return Effect::None;
                }
                let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
                    report!("Плагины можно включать только в базе");
                    self.queue_fail(t("settings.plugins.onlyInVault"));
                    return Effect::None;
                };
                let mut profile = self.vault_profile.clone();
                if enabled && profile.plugins.safe_mode && info.source != crate::plugins::PluginSource::BuiltIn {
                    profile.plugins.enable(&info.id);
                } else {
                    profile.plugins.enabled.retain(|id| id != &info.id);
                    profile.plugins.disabled.retain(|id| id != &info.id);
                    if enabled {
                        if profile.plugins.enabled.is_empty() {
                            if crate::vault_profile::default_off(&info.id) {
                                // Turning on an opt-in plugin needs an explicit allowlist:
                                // include every built-in currently enabled plus this one.
                                profile.plugins.enabled = self
                                    .installed_plugins
                                    .iter()
                                    .filter(|plugin| plugin.source == crate::plugins::PluginSource::BuiltIn && plugin.enabled)
                                    .map(|plugin| plugin.id.clone())
                                    .collect();
                                if !profile.plugins.enabled.iter().any(|id| id == &info.id) {
                                    profile.plugins.enabled.push(info.id.clone());
                                }
                            }
                        } else {
                            profile.plugins.enabled.push(info.id.clone());
                        }
                    } else {
                        profile.plugins.disabled.push(info.id.clone());
                    }
                }
                if let Err(error) = profile.save(&scope) {
                    report!("Не удалось сохранить профиль базы: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                self.vault_profile = profile;
                self.record_plugin_journal(
                    &info.id,
                    &info.version,
                    info.source,
                    if enabled {
                        crate::plugins::PluginJournalEvent::Enabled
                    } else {
                        crate::plugins::PluginJournalEvent::Disabled
                    },
                    &[],
                    None,
                );
                self.install_plugins();
                Effect::Everything
            }
            Setter::PluginSafeMode => {
                let Value::Bool(on) = value else { return Effect::None };
                let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
                    report!("Безопасный режим доступен только в базе");
                    self.queue_fail(t("settings.plugins.onlyInVault"));
                    return Effect::None;
                };
                let mut profile = self.vault_profile.clone();
                if profile.plugins.safe_mode == on {
                    return Effect::None;
                }
                profile.plugins.safe_mode = on;
                if let Err(error) = profile.save(&scope) {
                    report!("Не удалось сохранить профиль базы: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                self.vault_profile = profile;
                self.record_plugin_journal(
                    "vault",
                    "",
                    crate::plugins::PluginSource::VaultPack,
                    crate::plugins::PluginJournalEvent::SafeMode,
                    &[],
                    Some(if on { "enabled" } else { "disabled" }),
                );
                self.install_plugins();
                Effect::Everything
            }
            Setter::Plugin(index) => {
                let Some(setting) = self
                    .plugin_host
                    .plugin_settings()
                    .into_iter()
                    .nth(index)
                else {
                    return Effect::None;
                };
                let value = match (setting.value, value) {
                    (SettingValue::Bool(_), Value::Bool(value)) => SettingValue::Bool(value),
                    (SettingValue::Text(_), Value::Index(index)) if !setting.choices.is_empty() => {
                        let Some(choice) = setting.choices.get(index) else {
                            return Effect::None;
                        };
                        SettingValue::Text(choice.value.clone())
                    }
                    (SettingValue::Text(_), Value::Text(value)) => SettingValue::Text(value),
                    (SettingValue::Number(_), Value::Number(value)) => SettingValue::Number(value),
                    _ => return Effect::None,
                };
                if let Err(error) =
                    self.plugin_host
                        .set_plugin_setting(&setting.plugin, &setting.key, value)
                {
                    report!("{error}");
                    self.queue_fail(&error);
                    return Effect::Content;
                }
                self.save_plugin_settings();
                Effect::Content
            }
            Setter::VaultSync(set) => {
                let Some(root) = self.tree.root().map(Path::to_path_buf) else { return Effect::None };
                self.update_sync(&root, |sync| set(sync, &value));
                Effect::Content
            }
            Setter::Config(set) => {
                let core = &self.workspace.core;
                let before = core.settings.get_config();
                let mut after = before.clone();
                set(&mut after, &value);
                let dictation_changed = before.dictation.show_button != after.dictation.show_button || before.dictation.source != after.dictation.source;
                let language_changed = before.ui.language != after.ui.language;
                let colors_changed = before.ui.theme != after.ui.theme
                    || before.ui.night != after.ui.night
                    || before.ui.primary_color != after.ui.primary_color
                    || before.ui.contrast != after.ui.contrast;
                let density_changed = before.ui.density != after.ui.density;
                let progress_changed = before.reading.show_progress != after.reading.show_progress;
                let exceptions_changed = before.editor.spellcheck_exceptions != after.editor.spellcheck_exceptions;
                let mermaid_style_changed = before.editor.mermaid_connectors != after.editor.mermaid_connectors
                    || before.editor.mermaid_shadows != after.editor.mermaid_shadows
                    || before.editor.mermaid_line_width != after.editor.mermaid_line_width
                    || before.editor.mermaid_density != after.editor.mermaid_density
                    || before.editor.mermaid_gradients != after.editor.mermaid_gradients
                    || before.editor.mermaid_corners != after.editor.mermaid_corners;
                let note_changed = before.editor.inline_title != after.editor.inline_title
                    || before.editor.show_counter != after.editor.show_counter
                    || before.editor.show_reading_time != after.editor.show_reading_time
                    || before.editor.yaml_properties != after.editor.yaml_properties
                    || mermaid_style_changed;
                let fonts_changed = before.ui.font != after.ui.font
                    || before.editor.font != after.editor.font
                    || before.editor.line_height != after.editor.line_height
                    || before.editor.max_width_ch != after.editor.max_width_ch
                    || before.reading != after.reading;
                let mcp_changed = before.mcp != after.mcp;
                let plugins_changed = before.plugins.dev_folder != after.plugins.dev_folder;
                let retention = before.trash.retention_days != after.trash.retention_days || before.history.retention_days != after.history.retention_days;
                let analysis_changed = before.analysis != after.analysis || before.search != after.search;
                let methods_toggled = crate::links::Method::enabled(&before).is_empty() != crate::links::Method::enabled(&after).is_empty();
                let smart = crate::ui::editor::Smart::from_config(&after);
                let smart_changed = smart != crate::ui::editor::Smart::from_config(&before);
                crate::ui::motion::apply(after.ui.animations, &after.ui.motion);
                let rows_changed = before.ui.animations != after.ui.animations
                    || before.ui.motion != after.ui.motion
                    || (before.ui.theme == "night") != (after.ui.theme == "night")
                    || before.analysis.enable_bm25f != after.analysis.enable_bm25f
                    || before.updates.auto != after.updates.auto
                    || before.templates.folder != after.templates.folder
                    || before.dictation.model != after.dictation.model
                    || mcp_changed
                    || retention;
                let exceptions = after.editor.spellcheck_exceptions.clone();
                if let Err(error) = core.settings.update_config(after) {
                    report!("настройки не сохранены: {error}");
                    self.queue_fail(error);
                    return Effect::None;
                }
                if mermaid_style_changed {
                    let updated = core.settings.get_config();
                    crate::ui::editor::set_appearance_from_settings(&updated.editor);
                }
                if exceptions_changed {
                    crate::spellcheck::set_exceptions(exceptions);
                }
                if mcp_changed {
                    core.apply_mcp_settings();
                }
                if retention {
                    self.cleanup_retention();
                }
                if plugins_changed {
                    self.install_plugins();
                }
                if language_changed || methods_toggled || plugins_changed {
                    Effect::Everything
                } else if density_changed {
                    Effect::Density
                } else if progress_changed || note_changed {
                    Effect::Note
                } else if fonts_changed || colors_changed {
                    Effect::Restyle(fonts_changed, rows_changed)
                } else if dictation_changed {
                    Effect::Dictation
                } else if rows_changed {
                    Effect::Content
                } else if analysis_changed {
                    Effect::Panel
                } else if smart_changed {
                    Effect::Smart(smart)
                } else if exceptions_changed {
                    Effect::Repaint
                } else {
                    Effect::None
                }
            }
        }
    }

    pub(super) fn refresh_analysis(&mut self, root: &mut RenderRoot) {
        if self.panel_mode() == crate::links::Mode::Analysis {
            self.request_panel(root);
        }
    }
}

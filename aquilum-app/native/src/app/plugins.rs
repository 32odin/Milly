//! Running plugin commands from the UI.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use masonry::app::RenderRoot;

use super::{App, Outcome};

/// Debounce before rebuilding the plugin host after a Lua pack file changed on
/// disk (W7.58). Editors often write a file in several steps.
const PLUGIN_RELOAD_DELAY: Duration = Duration::from_millis(400);
/// Upper bound on follow-up events processed by one drain (the kernel also
/// stops per-chain cycles and depth).
const MAX_PLUGIN_EVENTS_PER_FLUSH: usize = 128;

impl App {
    /// Whether a discovered plugin is enabled and has no load/activation error.
    pub(in crate::app) fn plugin_enabled(&self, id: &str) -> bool {
        self.installed_plugins
            .iter()
            .any(|plugin| plugin.id == id && plugin.enabled && plugin.error.is_none())
    }

    /// Normalized vault folder for daily notes from the plugin setting.
    pub(in crate::app) fn daily_notes_folder(&self) -> String {
        let value = self
            .plugin_host
            .plugin_settings()
            .into_iter()
            .find(|setting| {
                setting.plugin == crate::plugins::DAILY_PLUGIN_ID
                    && setting.key == crate::plugins::DAILY_FOLDER_KEY
            })
            .map(|setting| setting.value);
        crate::plugins::daily_folder_from(value.as_ref())
    }

    /// Whether the active note is a dated daily note in the configured folder
    /// (or the legacy root daily note while the default folder is selected).
    pub(in crate::app) fn is_daily_note(&self) -> bool {
        if !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) {
            return false;
        }
        let (Some(root), Some(note)) = (self.tree.root(), self.note.as_ref()) else { return false };
        let folder = self.daily_notes_folder();
        let folder_path = root.join(&folder);
        let in_folder = note.path.parent() == Some(folder_path.as_path());
        let legacy = folder == crate::plugins::DAILY_FOLDER_DEFAULT && note.path.parent() == Some(root);
        if !(in_folder || legacy) {
            return false;
        }
        note.path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .is_some_and(|stem| crate::app::feed_page::parse_date_stem(stem).is_some())
    }

    /// Rebuild the plugin host for the current vault (ADR-0022).
    ///
    /// Vaults own their own profile: a home vault and a work vault can enable
    /// different plugins and themes. Rebuilding instead of deactivating keeps
    /// subscriptions, views and commands from leaking between vaults.
    pub(in crate::app) fn install_plugins(&mut self) {
        let secrets = self.secrets.values();
        let dev_folder = self
            .workspace
            .core
            .settings
            .get_config()
            .plugins
            .dev_folder
            .trim()
            .to_owned();
        let dev_path = (!dev_folder.is_empty()).then(|| PathBuf::from(dev_folder));
        let (mut runtime, findings) = crate::plugins::build_runtime(
            Arc::clone(&self.workspace.core),
            self.workspace.root.folder(),
            self.workspace.data_dir.clone(),
            &self.vault_profile.plugins,
            &secrets,
            dev_path.as_deref(),
        );
        let cache = crate::plugin_cache::PackageCache::new(&self.workspace.data_dir);
        for plugin in &mut runtime.plugins {
            if plugin.source == crate::plugins::PluginSource::Dev {
                continue;
            }
            plugin.cached_version = cache
                .previous(&plugin.id, &plugin.version)
                .map(|cached| cached.version);
        }
        for finding in findings {
            report!("{finding}");
        }
        for (level, message) in runtime.host.messages() {
            report!("Плагин {level:?}: {message}");
        }
        if runtime.registry.is_empty() {
            report!("Плагины не активированы");
        }
        report!("Активных плагинов: {}", runtime.host.commands().len());
        self.plugin_registry.deactivate(&mut self.plugin_host);
        self.plugin_registry = runtime.registry;
        self.plugin_host = runtime.host;
        self.installed_plugins = runtime.plugins;
        // The embed resolver snapshots the block-renderer registry when built.
        // Rebuild it on plugin changes so enabled/disabled renderers (Math,
        // Bases, Canvas, third-party blocks) take effect in the open note.
        self.embeds = None;
        if self.plugin_page.as_deref().is_some_and(|id| !self.installed_plugins.iter().any(|plugin| plugin.id == id)) {
            self.plugin_page = None;
            self.plugin_tab = Default::default();
        }
        self.plugin_menu.clear();
        self.view_buttons.clear();
        self.ribbon_buttons.clear();
    }

    pub(in crate::app) fn record_plugin_journal(
        &self,
        plugin: &str,
        version: &str,
        source: crate::plugins::PluginSource,
        event: crate::plugins::PluginJournalEvent,
        permissions: &[&str],
        message: Option<&str>,
    ) {
        crate::plugins::PluginJournal::open(&self.workspace.data_dir).record(
            plugin,
            version,
            source.key(),
            event,
            permissions,
            message,
        );
    }

    /// Dangerous permissions that still need a confirmation before enabling
    /// `index` in a safe-mode vault. `None` means the switch can flip directly.
    pub(in crate::app) fn pending_enable_permissions(&self, index: usize) -> Option<Vec<String>> {
        if !self.vault_profile.plugins.safe_mode {
            return None;
        }
        let info = self.installed_plugins.get(index)?;
        if info.source == crate::plugins::PluginSource::BuiltIn || info.missing_permissions.is_empty() {
            return None;
        }
        Some(info.missing_permissions.clone())
    }

    /// Apply a confirmed enable/grant: store dangerous grants and optionally
    /// add the plugin to the explicit allowlist.
    pub(in crate::app) fn confirm_plugin_permissions(&mut self, index: usize, enable: bool) -> bool {
        let Some(info) = self.installed_plugins.get(index).cloned() else {
            return false;
        };
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            self.queue_fail(crate::i18n::t("settings.plugins.onlyInVault"));
            return false;
        };
        let dangerous: Vec<&str> = crate::plugins::dangerous_ids(&info.permissions);
        let mut profile = self.vault_profile.clone();
        profile.plugins.grant(&info.id, &dangerous);
        if enable {
            profile.plugins.enable(&info.id);
        }
        if let Err(error) = profile.save(&scope) {
            report!("Не удалось сохранить профиль базы: {error}");
            self.queue_fail(error);
            return false;
        }
        self.vault_profile = profile;
        let source = info.source;
        self.record_plugin_journal(
            &info.id,
            &info.version,
            source,
            crate::plugins::PluginJournalEvent::Granted,
            &dangerous,
            None,
        );
        if enable && !info.enabled {
            self.record_plugin_journal(
                &info.id,
                &info.version,
                source,
                crate::plugins::PluginJournalEvent::Enabled,
                &dangerous,
                None,
            );
        }
        self.install_plugins();
        true
    }

    /// After an explicit install/update, safe-mode profiles grant the package's
    /// dangerous permissions (the user just confirmed them) and enable it.
    pub(in crate::app) fn activate_installed_package(&mut self, id: &str, source: crate::plugins::PluginSource) {
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            return;
        };
        let path = scope
            .join(crate::vault_profile::FOLDER)
            .join("plugins")
            .join(id)
            .join("manifest.toml");
        let Ok(manifest) = milly_api::Manifest::load(&path) else {
            return;
        };
        if self.vault_profile.plugins.safe_mode {
            let dangerous = crate::plugins::dangerous_ids(&manifest.permissions);
            let mut profile = self.vault_profile.clone();
            profile.plugins.grant(&manifest.id, &dangerous);
            profile.plugins.enable(&manifest.id);
            if let Err(error) = profile.save(&scope) {
                report!("Не удалось сохранить профиль базы: {error}");
                return;
            }
            self.vault_profile = profile;
            if !dangerous.is_empty() {
                self.record_plugin_journal(
                    &manifest.id,
                    &manifest.version,
                    source,
                    crate::plugins::PluginJournalEvent::Granted,
                    &dangerous,
                    None,
                );
            }
        }
    }

    /// Schedule a debounced plugin host rebuild after a vault pack file
    /// changed on disk (W7.58). Repeated writes reset the deadline.
    pub(in crate::app) fn schedule_plugin_reload(&mut self) {
        self.plugin_reload_due = Some(Instant::now() + PLUGIN_RELOAD_DELAY);
    }

    /// Rebuild the plugin host from disk (W7.58): pending settings are flushed
    /// first, open notes stay untouched, and a broken pack only marks itself
    /// as failed without taking the other plugins down.
    pub(in crate::app) fn reload_plugins_live(&mut self, root: &mut RenderRoot) {
        self.save_plugin_settings();
        self.install_plugins();
        self.replace_root(root);
        self.refresh_section(root, crate::ui::settings::schema::Section::Plugins);
    }

    /// Reload saved plugin settings when `.milly/plugin-settings.json` changed
    /// on disk outside the app (for example after sync). The app's own writes
    /// match the running host values and are ignored (W7.59).
    pub(in crate::app) fn reload_plugin_settings_if_changed(&mut self, root: &mut RenderRoot) {
        let scope = self
            .workspace
            .root
            .folder()
            .unwrap_or(&self.workspace.data_dir)
            .to_path_buf();
        let (mut saved, error) = crate::plugin_settings::load(&scope);
        if let Some(error) = error {
            report!("{error}");
            return;
        }
        let mut current = self.plugin_host.plugin_setting_values();
        let order = |value: &milly_kernel::PluginSettingValue| {
            (value.plugin.clone(), value.key.clone())
        };
        saved.sort_by_key(order);
        current.sort_by_key(order);
        if saved == current {
            return;
        }
        self.install_plugins();
        self.replace_root(root);
        self.refresh_section(root, crate::ui::settings::schema::Section::Plugins);
        self.emit_plugin_event(root, milly_api::EventKind::SettingsChanged, None);
    }

    /// Persist plugin settings after a command or the settings UI changed one.
    pub(in crate::app) fn save_plugin_settings(&mut self) {
        if !self.plugin_host.settings_changed() {
            return;
        }
        let scope = self
            .workspace
            .root
            .folder()
            .unwrap_or(&self.workspace.data_dir);
        match crate::plugin_settings::save(scope, &self.plugin_host.plugin_setting_values()) {
            Ok(()) => self.plugin_host.clear_settings_changed(),
            Err(error) => report!("{error}"),
        }
    }

    /// Store or clear an app-level secret setting and publish it to the running
    /// host. The vault settings file only ever receives the `secret:<key>`
    /// reference from the kernel snapshot.
    pub(in crate::app) fn set_plugin_secret(&mut self, index: usize, value: Option<&str>) -> Result<(), String> {
        let Some(setting) = self.plugin_host.plugin_settings().into_iter().nth(index) else {
            return Err("plugin setting was not found".into());
        };
        if !setting.secret {
            return Err(format!("{} is not a secret setting", setting.key));
        }
        match value.filter(|secret| !secret.is_empty()) {
            Some(secret) => {
                self.secrets.set(&setting.key, secret)?;
                self.plugin_host.set_secret(&setting.key, Some(secret));
            }
            None => {
                self.secrets.remove(&setting.key)?;
                self.plugin_host.set_secret(&setting.key, None);
            }
        }
        self.plugin_host.mark_settings_changed();
        self.save_plugin_settings();
        Ok(())
    }

    /// Reload `<vault>/.milly/vault.toml` after a watcher event. A malformed
    /// file keeps the current profile and is reported instead of silently
    /// resetting the vault to defaults.
    pub(in crate::app) fn reload_vault_profile(&mut self, root: &mut RenderRoot) {
        let (profile, error) =
            crate::vault_profile::VaultProfile::load(self.workspace.root.folder());
        if let Some(error) = error {
            report!("Профиль vault не загружен: {error}");
            return;
        }
        let (theme, snippets, theme_error) = crate::vault_theme::load_with_snippets(
            self.workspace.root.folder(),
            &profile.appearance,
        );
        if let Some(error) = theme_error {
            report!("Тема vault не загружена: {error}");
        }
        if profile == self.vault_profile && theme == self.vault_theme && snippets == self.vault_snippets {
            return;
        }
        self.vault_profile = profile;
        self.vault_theme = theme;
        self.vault_snippets = snippets;
        self.install_plugins();
        self.replace_root(root);
    }

    /// Active plugin command specs with the current note context installed
    /// for availability checks.
    pub(in crate::app) fn plugin_command_specs(&mut self) -> Vec<milly_api::CommandSpec> {
        let note = self.note.as_ref().map(|note| note.path.display().to_string());
        self.plugin_host.editor_queue().set_note(note);
        self.plugin_host.commands().list().into_iter().cloned().collect()
    }

    /// Run a command from the note actions menu by its index in
    /// [`App::plugin_menu`] and honour the note the plugin asks to open.
    pub(in crate::app) fn run_plugin_command(
        &mut self,
        root: &mut RenderRoot,
        index: usize,
    ) -> Outcome {
        let Some(id) = self.plugin_menu.get(index).cloned() else {
            return Outcome::default();
        };
        self.run_plugin_command_id(root, &id)
    }

    /// Run a plugin command by id (ribbon button, file or note menu).
    pub(in crate::app) fn run_plugin_command_id(
        &mut self,
        root: &mut RenderRoot,
        id: &str,
    ) -> Outcome {
        self.run_plugin_command_at(root, id, None)
    }

    /// Like [`run_plugin_command_id`], with an optional target path that
    /// replaces the active note in `ctx.note_path` (file context menu).
    pub(in crate::app) fn run_plugin_command_at(
        &mut self,
        root: &mut RenderRoot,
        id: &str,
        target: Option<&Path>,
    ) -> Outcome {
        self.run_plugin_command_at_with(root, id, target, false, None)
    }

    pub(in crate::app) fn run_plugin_command_feedback(
        &mut self,
        root: &mut RenderRoot,
        id: &str,
    ) -> Outcome {
        self.run_plugin_command_at_with(root, id, None, true, None)
    }

    pub(in crate::app) fn run_plugin_command_feedback_args(
        &mut self,
        root: &mut RenderRoot,
        id: &str,
        argument: Option<&str>,
    ) -> Outcome {
        self.run_plugin_command_at_with(root, id, None, true, argument)
    }

    fn run_plugin_command_at_with(
        &mut self,
        root: &mut RenderRoot,
        id: &str,
        target: Option<&Path>,
        feedback: bool,
        argument: Option<&str>,
    ) -> Outcome {
        let id = id.to_owned();
        let path = match target {
            Some(path) => Some(path.display().to_string()),
            None => self
                .note
                .as_ref()
                .map(|note| note.path.display().to_string()),
        };
        self.plugin_host.editor_queue().set_note(path);
        self.plugin_host.speech_queue().set_context(
            self.spoken.active(),
            self.spoken.paused(),
            self.dictation.ready(),
            self.workspace.core.settings.get_config().dictation.source,
        );
        self.sync_plugin_document();
        let Some(result) = self.plugin_host.run_with_argument(&id, argument) else {
            return Outcome::default();
        };
        self.apply_editor_actions(root);
        self.apply_document_opens(root);
        self.save_plugin_settings();
        for action in self.plugin_host.speech_queue().take_actions() {
            match action {
                milly_api::SpeechAction::Toggle => self.toggle_dictation(root, "плагин"),
                milly_api::SpeechAction::Pause => {
                    if self.spoken.active() {
                        self.dictation.pause();
                    }
                }
                milly_api::SpeechAction::Resume => {
                    if self.spoken.active() {
                        self.resume_dictation(root);
                    }
                }
            }
        }
        match result {
            Ok(done) => {
                if let Some(message) = done.message {
                    report!("{message}");
                    if feedback {
                        self.notify_info(root, message);
                    }
                }
                if let Some(relative) = done.open
                    && let Some(scope) = self.plugin_host.vault_root()
                {
                    // Daily notes open as regular tabs and reuse today's tab;
                    // other plugin commands keep the active-tab behavior.
                    let new_tab = id == crate::plugins::DAILY_OPEN_COMMAND;
                    let title = self.open_at(root, scope.join(relative), new_tab, None);
                    return Outcome {
                        title,
                        ..Outcome::default()
                    };
                }
                if let Some(tab) = done.tab {
                    let opened = self.open_plugin_tab(root, tab.as_str());
                    return Outcome {
                        title: opened,
                        ..Outcome::default()
                    };
                }
                if let Some(scene) = done.scene {
                    self.open_plugin_scene(root, scene);
                }
            }
            Err(error) => {
                report!("команда {id} не выполнена: {error}");
                if feedback {
                    self.fail(root, error);
                }
            }
        }
        Outcome::default()
    }

    pub(in crate::app) fn reload_plugin_view(&mut self, root: &mut RenderRoot) {
        if self.active_preview_scene().is_some() {
            if !self.refresh_preview(root) {
                self.canvas_selection = None;
            }
            return;
        }
        let Some(file) = self.plugin_view_file.clone() else {
            return;
        };
        if let Some(super::Popup::PluginView { layer }) = self.popup.take() {
            root.remove_layer(layer);
        }
        let opened = if file
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("base"))
        {
            self.open_base(root, &file)
        } else if file
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
        {
            self.open_canvas(root, &file)
        } else {
            false
        };
        if !opened {
            self.plugin_view_file = None;
            self.canvas_selection = None;
        }
    }

    fn write_canvas_update(
        &mut self,
        root: &mut RenderRoot,
        file: &Path,
        old: &str,
        updated: String,
        push_undo: bool,
    ) -> bool {
        if updated == old {
            self.reload_plugin_view(root);
            return true;
        }
        if !self.write_previewed(root, file, &updated, old) {
            return false;
        }
        if push_undo {
            self.canvas_undo.push(old.to_owned());
            if self.canvas_undo.len() > 50 {
                self.canvas_undo.remove(0);
            }
            self.canvas_redo.clear();
        }
        self.reload_plugin_view(root);
        true
    }

    /// Write a file only when it still matches the text the update was built from.
    fn write_previewed(
        &mut self,
        root: &mut RenderRoot,
        file: &Path,
        updated: &str,
        old: &str,
    ) -> bool {
        let base_hash = aquilum_core::files::document::hash_bytes(old.as_bytes());
        match aquilum_core::files::document::write_content_atomic(
            file,
            &updated,
            Some(&base_hash),
        ) {
            Ok(_) => true,
            Err(error) => {
                let name = file.display().to_string();
                let reason = error.to_string();
                self.notify_error(
                    root,
                    crate::i18n::t_with("error.saveFailedFile", &[("name", name.as_str()), ("error", reason.as_str())]),
                );
                false
            }
        }
    }

    pub(in crate::app) fn canvas_drag(
        &mut self,
        root: &mut RenderRoot,
        hit: &str,
        dx: f64,
        dy: f64,
    ) {
        if !self.plugin_enabled("milly.canvas") {
            self.reload_plugin_view(root);
            return;
        }
        let Some(file) = self
            .active_preview_scene()
            .or_else(|| self.plugin_view_file.clone())
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
            })
        else {
            return;
        };
        let Some(node) = hit
            .strip_prefix("canvas:")
            .and_then(|rest| rest.split('|').next())
            .filter(|node| !node.starts_with("edge:"))
        else {
            return;
        };
        let Ok(old) = std::fs::read_to_string(&file) else {
            return;
        };
        match milly_plugin_canvas::move_node(&old, node, dx, dy) {
            Ok(updated) => {
                self.canvas_selection = Some(node.to_owned());
                self.write_canvas_update(root, &file, &old, updated, true);
            }
            Err(error) => self.notify_error(root, error),
        }
    }

    fn canvas_history_step(&mut self, root: &mut RenderRoot, file: &Path, undo: bool) {
        let target = if undo {
            self.canvas_undo.last().cloned()
        } else {
            self.canvas_redo.last().cloned()
        };
        let Some(target) = target else {
            return;
        };
        let Ok(current) = std::fs::read_to_string(file) else {
            return;
        };
        if !self.write_canvas_update(root, file, &current, target, false) {
            return;
        }
        if undo {
            self.canvas_undo.pop();
            self.canvas_redo.push(current);
        } else {
            self.canvas_redo.pop();
            self.canvas_undo.push(current);
        }
    }

    pub(in crate::app) fn canvas_action(
        &mut self,
        root: &mut RenderRoot,
        action: &str,
        source: Option<&Path>,
    ) -> Outcome {
        if !self.plugin_enabled("milly.canvas") {
            self.reload_plugin_view(root);
            return Outcome::default();
        }
        let Some(file) = source
            .filter(|path| {
                path.extension()
                    .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
            })
            .map(Path::to_path_buf)
            .or_else(|| {
                self.active_preview_scene()
                    .or_else(|| self.plugin_view_file.clone())
                    .filter(|path| {
                        path.extension()
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
                    })
            })
        else {
            return Outcome::default();
        };
        if action == "undo" || action == "redo" {
            self.canvas_history_step(root, &file, action == "undo");
            return Outcome::default();
        }
        let Ok(old) = std::fs::read_to_string(&file) else {
            return Outcome::default();
        };
        let parsed = match milly_plugin_canvas::parse(&old) {
            Ok(canvas) => canvas,
            Err(error) => {
                self.notify_error(root, error);
                return Outcome::default();
            }
        };
        let left = parsed.nodes.iter().map(|node| node.x).fold(0.0, f64::min).min(0.0);
        let top = parsed
            .nodes
            .iter()
            .map(|node| node.y + node.height)
            .fold(0.0, f64::max)
            + 20.0;
        let result = match action {
            "add-text" => milly_plugin_canvas::add_text_node(&old, left, top, "New text", 200.0, 80.0)
                .map(|(updated, id)| {
                    self.canvas_selection = Some(id);
                    Some(updated)
                }),
            "add-link" => milly_plugin_canvas::add_link_node(
                &old,
                left,
                top,
                "https://example.com",
                200.0,
                80.0,
            )
            .map(|(updated, id)| {
                self.canvas_selection = Some(id);
                Some(updated)
            }),
            "add-note" => {
                let relative = self.note.as_ref().and_then(|note| {
                    self.tree.root().and_then(|root| {
                        aquilum_core::search::paths::strip_root(root, &note.path)
                            .map(aquilum_core::search::paths::slash_path)
                    })
                });
                let file = relative.unwrap_or_else(|| "Note.md".to_owned());
                milly_plugin_canvas::add_file_node(&old, left, top, &file, 220.0, 120.0).map(
                    |(updated, id)| {
                        self.canvas_selection = Some(id);
                        Some(updated)
                    },
                )
            }
            "add-edge" => {
                let from = self
                    .canvas_selection
                    .as_deref()
                    .filter(|id| !id.starts_with("edge:"))
                    .filter(|id| parsed.nodes.iter().any(|node| node.id == *id))
                    .map(str::to_owned)
                    .or_else(|| parsed.nodes.first().map(|node| node.id.clone()));
                let to = from.as_ref().and_then(|from| {
                    parsed
                        .nodes
                        .iter()
                        .find(|node| &node.id != from)
                        .map(|node| node.id.clone())
                });
                match (from, to) {
                    (Some(from), Some(to)) => {
                        milly_plugin_canvas::add_edge(&old, &from, &to, None).map(|(updated, id)| {
                            self.canvas_selection = Some(format!("edge:{id}"));
                            Some(updated)
                        })
                    }
                    _ => Err("Add at least two nodes before creating an edge".to_owned()),
                }
            }
            "delete" => {
                let Some(selected) = self.canvas_selection.take() else {
                    self.notify_info(root, crate::i18n::t("canvas.selectFirst"));
                    return Outcome::default();
                };
                if let Some(edge) = selected.strip_prefix("edge:") {
                    milly_plugin_canvas::delete_edge(&old, edge).map(Some)
                } else {
                    milly_plugin_canvas::delete_node(&old, &selected).map(Some)
                }
            }
            _ => return Outcome::default(),
        };
        match result {
            Ok(Some(updated)) => {
                self.write_canvas_update(root, &file, &old, updated, true);
            }
            Ok(None) => {}
            Err(error) => self.notify_error(root, error),
        }
        Outcome::default()
    }

    pub(in crate::app) fn update_canvases_for_moves(
        &mut self,
        root: &mut RenderRoot,
        moves: &[(String, String)],
    ) {
        let Some(vault) = self.tree.root().map(Path::to_path_buf) else {
            return;
        };
        let canonical_root = aquilum_core::search::paths::canonical_path(&vault);
        let mut relative = Vec::new();
        for (from, to) in moves {
            if let (Some(from), Some(to)) = (
                aquilum_core::search::paths::strip_root(&vault, Path::new(from)),
                aquilum_core::search::paths::strip_root(&vault, Path::new(to)),
            ) {
                relative.push((
                    aquilum_core::search::paths::slash_path(from),
                    aquilum_core::search::paths::slash_path(to),
                ));
            }
        }
        if relative.is_empty() {
            return;
        }
        let mut canvases = Vec::new();
        collect_canvas_files(&vault, &mut canvases);
        for file in canvases {
            let resolved = match aquilum_core::search::paths::resolve_inside(&canonical_root, &file) {
                Ok(resolved) => resolved,
                Err(error) => {
                    self.notify_error(root, format!("canvas {}: {error}", file.display()));
                    continue;
                }
            };
            let Ok(mut text) = std::fs::read_to_string(&resolved) else {
                continue;
            };
            let original_hash = aquilum_core::files::document::hash_bytes(text.as_bytes());
            let mut changed = false;
            for (old, new) in &relative {
                match milly_plugin_canvas::rename_file_links(&text, old, new) {
                    Ok(Some(updated)) => {
                        text = updated;
                        changed = true;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        self.notify_error(root, format!("canvas {}: {error}", resolved.display()))
                    }
                }
            }
            if !changed {
                continue;
            }
            if let Err(error) = aquilum_core::files::document::write_content_atomic(
                &resolved,
                &text,
                Some(&original_hash),
            ) {
                self.notify_error(root, format!("canvas {}: {error}", resolved.display()));
            }
        }
    }

    /// Show a scene a plugin command returned. Plugins never touch Masonry:
    /// the neutral display list is painted by [`crate::ui::plugin_view`].
    pub(in crate::app) fn open_plugin_scene(
        &mut self,
        root: &mut RenderRoot,
        scene: milly_api::Scene,
    ) {
        self.open_plugin_scene_from(root, scene, None);
    }

    pub(in crate::app) fn open_plugin_scene_from(
        &mut self,
        root: &mut RenderRoot,
        scene: milly_api::Scene,
        file: Option<PathBuf>,
    ) {
        let view = crate::ui::plugin_view::PluginView::new(scene);
        self.plugin_view_file = file;
        self.show_layer(root, view, masonry::kurbo::Point::ORIGIN, |layer| {
            super::Popup::PluginView { layer }
        });
    }

    /// Resolve `vault:` image sources of a file-backed scene against the vault
    /// root and the file's own folder.
    pub(in crate::app) fn resolve_scene_images(&self, scene: &mut milly_api::Scene, file: &Path) {
        let mut roots: Vec<PathBuf> = self.tree.root().map(Path::to_path_buf).into_iter().collect();
        if let Some(parent) = file.parent() {
            roots.push(parent.to_path_buf());
        }
        resolve_scene_items(&mut scene.items, &roots);
    }

    /// Activate a click inside a plugin scene: link nodes open their URL,
    /// file/text nodes open the referenced vault note/file.
    pub(in crate::app) fn open_plugin_hit(
        &mut self,
        root: &mut RenderRoot,
        hit: &str,
        source: Option<&Path>,
    ) -> Outcome {
        if let Some(rest) = hit.strip_prefix("canvas:") {
            if let Some(action) = rest.strip_prefix("action:") {
                let outcome = self.canvas_action(root, action, source);
                if !matches!(self.popup, Some(super::Popup::PluginView { .. })) {
                    self.reload_plugin_view(root);
                }
                return outcome;
            }
            let (node, action) = rest.split_once('|').unwrap_or((rest, "select"));
            if action == "select" {
                self.canvas_selection = Some(node.to_owned());
                self.reload_plugin_view(root);
                return Outcome::default();
            }
            return self.open_plugin_hit(root, action, source);
        }
        if hit == "refresh" {
            return Outcome::default();
        }
        if let Some(command) = hit.strip_prefix("command:") {
            let (id, argument) = command
                .split_once('|')
                .map_or((command, None), |(id, argument)| (id, Some(argument)));
            return self.run_plugin_command_feedback_args(root, id, argument);
        }
        if let Some(rest) = hit.strip_prefix("task:") {
            let Some((path, line)) = rest.rsplit_once('|') else {
                return Outcome::default();
            };
            let Ok(line) = line.parse::<usize>() else {
                return Outcome::default();
            };
            self.toggle_task_in_file(root, path, line);
            return Outcome::default();
        }
        if let Some(url) = hit.strip_prefix("url:") {
            let url = url.trim();
            if url.starts_with("http://") || url.starts_with("https://") || url.starts_with("mailto:") {
                crate::system::open_url(url);
            }
            return Outcome::default();
        }
        if let Some(view) = hit.strip_prefix("base:view:") {
            let Some(file) = source.filter(|path| {
                path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("base"))
            }) else {
                return Outcome::default();
            };
            let Ok(text) = std::fs::read_to_string(file) else {
                self.notify_error(
                    root,
                    crate::i18n::t_with(
                        "canvas.readFailed",
                        &[("path", &file.display().to_string())],
                    ),
                );
                return Outcome::default();
            };
            let patch = milly_plugin_bases::BasePatch {
                view: Some(view.trim().to_ascii_lowercase()),
                ..milly_plugin_bases::BasePatch::default()
            };
            match milly_plugin_bases::write_base(&text, &patch) {
                Ok(updated) => {
                    if updated != text && !self.write_previewed(root, file, &updated, &text) {
                        return Outcome::default();
                    }
                    let _ = self.open_base(root, file);
                }
                Err(error) => self.notify_error(root, error),
            }
            return Outcome::default();
        }
        if let Some(rest) = hit.strip_prefix("property:") {
            let (note_path, _property) = rest.split_once(':').unwrap_or((rest, ""));
            let Some(path) = self.resolve_plugin_path(note_path, source) else {
                self.notify_error(
                    root,
                    crate::i18n::t_with("canvas.fileNotFound", &[("path", note_path)]),
                );
                return Outcome::default();
            };
            let title = self.open_at(root, path, self.plugin_tab_active(), None);
            self.interface.set_panel_mode("properties");
            self.request_panel(root);
            return Outcome { title, ..Outcome::default() };
        }
        let Some(relative) = hit.strip_prefix("open:") else {
            return Outcome::default();
        };
        let Some(path) = self.resolve_plugin_path(relative, source) else {
            self.notify_error(
                root,
                crate::i18n::t_with("canvas.fileNotFound", &[("path", relative)]),
            );
            return Outcome::default();
        };
        let opens_tab = aquilum_core::search::paths::is_markdown(&path)
            || aquilum_core::search::paths::is_plain_text(&path)
            || path.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case("base") || extension.eq_ignore_ascii_case("canvas")
            })
            || super::book::is_book(&path);
        if opens_tab {
            let title = self.open_at(root, path, self.plugin_tab_active(), None);
            return Outcome { title, ..Outcome::default() };
        }
        crate::system::open(&path.to_string_lossy());
        Outcome::default()
    }

    pub(in crate::app) fn resolve_plugin_path(&self, relative: &str, source: Option<&Path>) -> Option<PathBuf> {
        let relative = relative.trim().replace('\\', "/");
        if relative.is_empty() || relative.starts_with('/') || relative.contains("..") {
            return None;
        }
        let mut roots: Vec<PathBuf> = self.tree.root().map(Path::to_path_buf).into_iter().collect();
        if let Some(parent) = source.and_then(Path::parent) {
            roots.push(parent.to_path_buf());
        }
        for root in roots {
            let candidate = root.join(&relative);
            if !candidate.is_file() {
                continue;
            }
            let canonical = candidate.canonicalize().ok()?;
            let root_canonical = root.canonicalize().unwrap_or(root);
            if canonical.starts_with(&root_canonical) {
                return Some(canonical);
            }
        }
        None
    }

    /// Publish the active tab to plugins (ADR-0021). Called before a command so
    /// its `DocumentApi::active` sees the same document as the UI.
    pub(super) fn sync_plugin_document(&self) {
        self.plugin_host.document_queue().set_active(self.plugin_document());
    }

    fn plugin_document(&self) -> Option<milly_api::DocumentInfo> {
        let scope = self.plugin_host.vault_root()?;
        if let Some(reader) = &self.reader {
            return Some(reader.info(&scope));
        }
        let note = self.note.as_ref()?;
        let path = &note.path;
        Some(milly_api::DocumentInfo {
            path: path.strip_prefix(&scope).unwrap_or(path).to_string_lossy().replace('\\', "/"),
            title: path.file_stem().map_or_else(String::new, |stem| stem.to_string_lossy().into_owned()),
            format: path.extension().and_then(|extension| extension.to_str()).unwrap_or("md").to_ascii_lowercase(),
            pages: 0,
            position: 0.0,
        })
    }

    /// Open documents a plugin queued through `DocumentApi::open`. The host
    /// resolves them inside the active scope and reports a missing path instead
    /// of failing the whole command.
    fn apply_document_opens(&mut self, root: &mut RenderRoot) {
        let opens = self.plugin_host.document_queue().take_open();
        if opens.is_empty() {
            return;
        }
        let Some(scope) = self.plugin_host.vault_root() else {
            return;
        };
        for relative in opens {
            let path = scope.join(&relative);
            if !path.exists() {
                report!("Document not found: {relative}");
                continue;
            }
            if !self.open_at(root, path, false, None) {
                report!("Document could not be opened: {relative}");
            }
        }
    }

    /// Run an app event, then apply whatever its handlers queued. Notes opened
    /// from a handler are resolved inside the active scope like command opens;
    /// follow-up events are queued rather than dispatched inside the handler.
    pub(in crate::app) fn emit_plugin_event(
        &mut self,
        root: &mut RenderRoot,
        kind: milly_api::EventKind,
        path: Option<String>,
    ) {
        self.emit_plugin_event_from(root, kind, path, None);
    }

    /// Emit an event that carries a previous path (renames).
    pub(in crate::app) fn emit_plugin_event_from(
        &mut self,
        root: &mut RenderRoot,
        kind: milly_api::EventKind,
        path: Option<String>,
        from: Option<String>,
    ) {
        self.emit_plugin_event_with(root, kind, path, from, milly_api::EventOrigin::App);
    }

    /// Emit the paired open/active-document events, preserving the causal
    /// parent when a plugin handler opened the document asynchronously.
    pub(in crate::app) fn emit_note_opened_events(&mut self, root: &mut RenderRoot, path: String) {
        let parent = self.plugin_events.pending_open_parent.take();
        for kind in [
            milly_api::EventKind::NoteOpened,
            milly_api::EventKind::ActiveDocumentChanged,
        ] {
            let mut event = milly_api::Event::new(kind).with_path(path.clone());
            if let Some(parent) = &parent {
                event = event.caused_by(parent);
            }
            self.queue_plugin_event(root, event);
        }
    }

    /// Emit a structural event observed by the file watcher.
    pub(in crate::app) fn emit_watcher_event(
        &mut self,
        root: &mut RenderRoot,
        kind: milly_api::EventKind,
        path: Option<String>,
    ) {
        self.emit_watcher_event_from(root, kind, path, None);
    }

    /// Emit a watcher event that carries a previous path (renames).
    pub(in crate::app) fn emit_watcher_event_from(
        &mut self,
        root: &mut RenderRoot,
        kind: milly_api::EventKind,
        path: Option<String>,
        from: Option<String>,
    ) {
        self.emit_plugin_event_with(
            root,
            kind,
            path,
            from,
            milly_api::EventOrigin::Watcher,
        );
    }

    fn emit_plugin_event_with(
        &mut self,
        root: &mut RenderRoot,
        kind: milly_api::EventKind,
        path: Option<String>,
        from: Option<String>,
        origin: milly_api::EventOrigin,
    ) {
        let mut event = milly_api::Event::new(kind).with_origin(origin);
        if let Some(path) = path {
            event = event.with_path(path);
        }
        if let Some(from) = from {
            event = event.with_from(from);
        }
        if kind == milly_api::EventKind::NoteSaved
            && let Some(parent) = self.plugin_events.pending_save_parent.take()
        {
            event = event.caused_by(&parent);
        }
        self.queue_plugin_event(root, event);
    }

    /// Emit an event before the render root exists (startup/profile reload);
    /// its queued handler actions are applied on the next flush.
    pub(in crate::app) fn emit_deferred_plugin_event(
        &mut self,
        kind: milly_api::EventKind,
        path: Option<String>,
    ) {
        let mut event = milly_api::Event::new(kind);
        if let Some(path) = path {
            event = event.with_path(path);
        }
        self.plugin_host.emit_event(event.clone());
        self.plugin_events.deferred_parent = Some(event);
    }

    fn queue_plugin_event(&mut self, root: &mut RenderRoot, mut event: milly_api::Event) {
        if let Some(parent) = self.plugin_events.active_parent.clone() {
            event = event.caused_by(&parent);
        }
        self.plugin_events.queue.push_back(event);
        if !self.plugin_events.draining && self.plugin_events.active_parent.is_none() {
            self.drain_plugin_events(root);
        }
    }

    fn drain_plugin_events(&mut self, root: &mut RenderRoot) {
        if self.plugin_events.draining {
            return;
        }
        self.plugin_events.draining = true;
        let mut processed = 0usize;
        while let Some(event) = self.plugin_events.queue.pop_front() {
            processed += 1;
            if processed > MAX_PLUGIN_EVENTS_PER_FLUSH {
                report!("plugin event limit reached; dropping remaining queued events");
                self.plugin_events.queue.clear();
                break;
            }
            let parent = event.clone();
            self.plugin_host.emit_event(event);
            self.plugin_events.active_parent = Some(parent);
            self.apply_plugin_event_actions(root);
            self.plugin_events.active_parent = None;
        }
        self.plugin_events.draining = false;
    }

    fn apply_plugin_event_actions(&mut self, root: &mut RenderRoot) {
        for notice in self.plugin_host.take_notices() {
            report!("{notice}");
        }
        let edited = self.apply_editor_actions(root);
        self.apply_document_opens(root);
        if edited && let Some(parent) = self.plugin_events.active_parent.clone() {
            self.plugin_events.pending_save_parent = Some(parent);
        }
    }

    /// Drain event-handler actions and surface their messages. Called after an
    /// event and once per core wake so a startup `WorkspaceChanged` handler is
    /// applied after the root exists.
    pub(in crate::app) fn flush_plugin_event_actions(
        &mut self,
        root: &mut RenderRoot,
        _kind: Option<milly_api::EventKind>,
    ) {
        self.plugin_events.active_parent = self.plugin_events.deferred_parent.take();
        self.apply_plugin_event_actions(root);
        self.plugin_events.active_parent = None;
        self.drain_plugin_events(root);
    }

    /// Rebuild the shell after an event updated a registered view. Called at the
    /// end of a core wake or tick, never inside the event callback.
    pub(in crate::app) fn refresh_event_views(&mut self, root: &mut RenderRoot) {
        if self.plugin_host.take_views_changed() {
            self.replace_root(root);
        }
    }

    /// Apply edits a plugin command or event queued against the active editor.
    fn apply_editor_actions(&mut self, root: &mut RenderRoot) -> bool {
        let edits = self.plugin_host.editor_queue().take();
        if edits.is_empty() {
            return false;
        }
        let Some(ids) = &self.note_ids else {
            report!("плагин просил изменить текст, но заметка не открыта");
            return false;
        };
        ids.body.edit(root, |mut editor| {
            for edit in edits {
                match edit {
                    milly_kernel::TextEdit::Insert(text) => {
                        crate::ui::editor::TextEditor::insert_text(&mut editor, &text);
                    }
                    milly_kernel::TextEdit::Replace { range, text } => {
                        // Select the range (snapped to char boundaries) and replace
                        // it, so an off-boundary or out-of-range value cannot panic.
                        let len = editor.widget.len();
                        let start = range.start.min(len);
                        let end = range.end.min(len).max(start);
                        crate::ui::editor::TextEditor::select_byte_range(&mut editor, start, end);
                        crate::ui::editor::TextEditor::insert_text(&mut editor, &text);
                    }
                }
            }
        });
        true
    }
}

fn collect_canvas_files(root: &Path, out: &mut Vec<PathBuf>) {
    let Ok(canonical_root) = std::fs::canonicalize(root) else {
        return;
    };
    let mut visited = HashSet::new();
    collect_canvas_dir(root, &canonical_root, &mut visited, out);
}

fn collect_canvas_dir(
    dir: &Path,
    root: &Path,
    visited: &mut HashSet<PathBuf>,
    out: &mut Vec<PathBuf>,
) {
    let Ok(canonical_dir) = std::fs::canonicalize(dir) else {
        return;
    };
    if !canonical_dir.starts_with(root) || !visited.insert(canonical_dir) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() {
            continue;
        }
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        if kind.is_dir() {
            collect_canvas_dir(&path, root, visited, out);
        } else if kind.is_file()
            && path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
        {
            if let Ok(canonical) = std::fs::canonicalize(&path)
                && canonical.starts_with(root)
            {
                out.push(canonical);
            }
        }
    }
}

fn resolve_scene_items(items: &mut [milly_api::SceneItem], roots: &[PathBuf]) {
    for item in items {
        match item {
            milly_api::SceneItem::Group { items, .. } => resolve_scene_items(items, roots),
            milly_api::SceneItem::Image { source, .. } => {
                let Some(relative) = source.strip_prefix("vault:") else {
                    continue;
                };
                let relative = relative.replace('\\', "/");
                if relative.contains("..") || relative.starts_with('/') {
                    continue;
                }
                for root in roots {
                    let candidate = root.join(&relative);
                    if !candidate.is_file() {
                        continue;
                    }
                    if let Ok(canonical) = candidate.canonicalize() {
                        let root_canonical = root.canonicalize().unwrap_or_else(|_| root.clone());
                        if canonical.starts_with(&root_canonical) {
                            *source = canonical.to_string_lossy().into_owned();
                            break;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

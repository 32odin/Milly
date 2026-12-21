use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;

use masonry::app::RenderRoot;

use super::*;
use crate::app::jobs;
use crate::app::CatalogEvent;
use crate::plugin_catalog::{Catalog, CatalogEntry, CatalogTrust, InstallRequest};
use crate::plugin_cache::{PackageCache, sha256};
use crate::plugin_lock::PluginSource;
use crate::ui::settings::schema::{CatalogPresetRow, CatalogRow, CatalogStatus, CatalogThemeRow};

fn catalog_install_setup(
    app: &mut App,
    id: &str,
) -> Result<(CatalogEntry, PathBuf, CatalogTrust, PackageCache), ()> {
    let Some(entry) = app
        .catalog_data
        .as_ref()
        .and_then(|catalog| catalog.plugins.iter().find(|entry| entry.id == id))
        .cloned()
    else {
        app.catalog.error = Some(format!("plugin not in catalog: {id}"));
        return Err(());
    };
    let Some(scope) = app.workspace.root.folder().map(Path::to_path_buf) else {
        app.catalog.error = Some("no vault is open".into());
        return Err(());
    };
    let config = app.workspace.core.settings.get_config().plugins;
    let trust = CatalogTrust {
        public_key: Some(config.effective_trust_key().to_owned()),
        require_signature: config.require_signature,
    };
    let cache = crate::plugin_cache::PackageCache::new(&app.workspace.data_dir);
    Ok((entry, scope, trust, cache))
}

fn catalog_install_request<'a>(
    entry: &'a CatalogEntry,
    trust: &'a CatalogTrust,
    bytes: &'a [u8],
) -> InstallRequest<'a> {
    InstallRequest {
        bytes,
        sha256: &entry.sha256,
        id: &entry.id,
        version: Some(&entry.version),
        signature: entry.signature.as_deref(),
        trust,
        allow_unverified_signature: false,
        source: PluginSource::Server,
        repo: None,
        tag: None,
        commit: None,
    }
}

fn install_catalog_bytes(
    scope: &Path,
    entry: &CatalogEntry,
    trust: &CatalogTrust,
    cache: &PackageCache,
    bytes: &[u8],
    store_cache: bool,
) -> Result<(), String> {
    let locked = crate::plugin_catalog::install_verified(
        scope,
        catalog_install_request(entry, trust, bytes),
    )?;
    if store_cache && let Err(error) = cache.store(&locked, bytes, entry.signature.as_deref()) {
        report!("plugin cache: {error}");
    }
    Ok(())
}

impl App {
    fn begin_catalog_install(&mut self, id: &str) -> (Sender<CatalogEvent>, String) {
        self.catalog.status = CatalogStatus::Installing(id.to_owned());
        self.catalog.error = None;
        (self.catalog_tx.clone(), id.to_owned())
    }

    fn begin_extension_install<T>(&mut self, entry: Option<T>, id: &str, kind: &str) -> Result<(T, Sender<CatalogEvent>, String), Effect> {
        let Some(entry) = entry else {
            self.catalog.error = Some(format!("{kind} not in catalog: {id}"));
            return Err(Effect::Content);
        };
        if self.workspace.root.folder().is_none() {
            self.catalog.error = Some("no vault is open".into());
            return Err(Effect::Content);
        }
        let (tx, installed) = self.begin_catalog_install(id);
        Ok((entry, tx, installed))
    }

    pub(in crate::app) fn refresh_catalog(&mut self) -> Effect {
        if matches!(&self.catalog.status, CatalogStatus::Loading) {
            return Effect::Content;
        }
        let url = self
            .workspace
            .core
            .settings
            .get_config()
            .plugins
            .effective_catalog_url()
            .to_owned();
        self.catalog.status = CatalogStatus::Loading;
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        let cache = crate::plugin_catalog::cache_dir(&self.workspace.data_dir);
        self.own(jobs::deliver(
            "plugin catalog",
            tx,
            &self.workspace.wake,
            move || {
                Some(CatalogEvent::Loaded(Catalog::fetch_cached(
                    &url,
                    Some(&cache),
                )))
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn install_catalog(&mut self, id: &str) -> Effect {
        let Ok((entry, scope, trust, cache)) = catalog_install_setup(self, id) else {
            return Effect::Content;
        };
        let profile = self.vault_profile.plugins.clone();
        let installed = self
            .installed_plugins
            .iter()
            .find(|plugin| plugin.id == id)
            .map(|plugin| plugin.permissions.clone());
        let (tx, installed_id) = self.begin_catalog_install(id);
        self.own(jobs::deliver(
            "plugin install",
            tx,
            &self.workspace.wake,
            move || {
                // Delta install: reuse an identical cached package instead
                // of downloading it again.
                let cached = crate::plugin_catalog::cached_package_bytes(&cache, &entry);
                let reused = cached.is_some();
                let bytes = match cached {
                    Some(bytes) => Ok(bytes),
                    None => entry.fetch_bytes(),
                };
                let result = bytes.and_then(|bytes| {
                    let manifest = crate::plugin_catalog::inspect_verified(&catalog_install_request(
                        &entry, &trust, &bytes,
                    ))?;
                    let needed = match &installed {
                        Some(previous) => {
                            let mut needed = crate::plugins::added_dangerous(previous, &manifest.permissions);
                            for permission in crate::plugins::missing_grants(&profile, &entry.id, &manifest.permissions) {
                                if !needed.contains(&permission) {
                                    needed.push(permission);
                                }
                            }
                            needed
                        }
                        None => crate::plugins::install_confirmation_permissions(&manifest.permissions),
                    };
                    if !needed.is_empty() {
                        return Ok(Some(CatalogEvent::Confirm {
                            id: installed_id.clone(),
                            manifest,
                            bytes,
                        }));
                    }
                    install_catalog_bytes(&scope, &entry, &trust, &cache, &bytes, !reused)?;
                    Ok(None)
                });
                Some(match result {
                    Ok(Some(event)) => event,
                    Ok(None) => CatalogEvent::Installed {
                        id: installed_id.clone(),
                        result: Ok(()),
                    },
                    Err(error) => CatalogEvent::Installed {
                        id: installed_id.clone(),
                        result: Err(error),
                    },
                })
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn confirm_catalog_install(&mut self, id: &str) -> Effect {
        let Some((pending, bytes, manifest)) = self.pending_catalog.take() else {
            return Effect::Content;
        };
        if pending != id {
            self.pending_catalog = Some((pending, bytes, manifest));
            return Effect::Content;
        }
        let Ok((entry, scope, trust, cache)) = catalog_install_setup(self, id) else {
            return Effect::Content;
        };
        let (tx, installed) = self.begin_catalog_install(id);
        self.own(jobs::deliver(
            "plugin install",
            tx,
            &self.workspace.wake,
            move || {
                let result = install_catalog_bytes(&scope, &entry, &trust, &cache, &bytes, true);
                Some(CatalogEvent::Installed { id: installed, result })
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn cancel_catalog_install(&mut self, id: &str) {
        if self
            .pending_catalog
            .as_ref()
            .is_some_and(|(pending, _, _)| pending == id)
        {
            self.pending_catalog = None;
        }
        self.catalog.status = if self.catalog_data.is_some() {
            CatalogStatus::Ready
        } else {
            CatalogStatus::Idle
        };
        self.catalog.error = None;
    }

    pub(in crate::app) fn install_theme(&mut self, id: &str) -> Effect {
        let entry = self
            .catalog_data
            .as_ref()
            .and_then(|catalog| catalog.themes.iter().find(|entry| entry.id == id))
            .cloned();
        let (entry, tx, installed) = match self.begin_extension_install(entry, id, "theme") {
            Ok(job) => job,
            Err(effect) => return effect,
        };
        self.own(jobs::deliver(
            "theme install",
            tx,
            &self.workspace.wake,
            move || {
                let result = entry.fetch_toml().and_then(|text| {
                    toml::from_str::<crate::vault_theme::VaultTheme>(&text)
                        .map_err(|error| format!("{}: {error}", entry.id))
                });
                Some(CatalogEvent::ThemeInstalled {
                    id: installed,
                    result,
                })
            },
        ));
        Effect::Content
    }

    fn finish_theme_install(
        &mut self,
        id: &str,
        theme: crate::vault_theme::VaultTheme,
    ) -> Result<(), String> {
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            return Err("no vault is open".into());
        };
        crate::vault_theme::save(&theme, &scope, id)?;
        let (mut profile, error) = crate::vault_profile::VaultProfile::load(Some(&scope));
        if let Some(error) = error {
            return Err(error);
        }
        profile.appearance.theme = Some(id.to_owned());
        profile.save(&scope)
    }

    pub(in crate::app) fn install_preset(&mut self, id: &str) -> Effect {
        let entry = self
            .catalog_data
            .as_ref()
            .and_then(|catalog| catalog.presets.iter().find(|entry| entry.id == id))
            .cloned();
        let (entry, tx, installed) = match self.begin_extension_install(entry, id, "preset") {
            Ok(job) => job,
            Err(effect) => return effect,
        };
        self.own(jobs::deliver(
            "preset install",
            tx,
            &self.workspace.wake,
            move || {
                let result = entry.fetch_profile();
                Some(CatalogEvent::PresetInstalled {
                    id: installed,
                    result,
                })
            },
        ));
        Effect::Content
    }

    fn finish_preset_install(
        &mut self,
        profile: &crate::vault_profile::VaultProfile,
    ) -> Result<(), String> {
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            return Err("no vault is open".into());
        };
        let mut profile = profile.clone();
        let current = &self.vault_profile.plugins;
        profile.plugins.safe_mode = current.safe_mode;
        if current.safe_mode {
            // A catalog preset may choose built-ins, but it cannot enable a
            // third-party pack or grant permissions without a confirmation.
            profile
                .plugins
                .enabled
                .retain(|id| milly_plugin_system::is_builtin_id(id) || current.enabled.iter().any(|known| known == id));
            profile.plugins.grants = current.grants.clone();
        }
        profile.save(&scope)
    }

    pub(in crate::app) fn start_theme_previews(&mut self) {
        let Some(catalog) = &self.catalog_data else {
            return;
        };
        let cache = crate::plugin_catalog::preview_cache_dir(&self.workspace.data_dir);
        let entries: Vec<_> = catalog
            .themes
            .iter()
            .filter(|entry| entry.preview.is_some())
            .cloned()
            .collect();
        for entry in entries {
            let path = match crate::plugin_catalog::preview_path(&cache, &entry.id) {
                Ok(path) => path,
                Err(error) => {
                    report!("{error}");
                    continue;
                }
            };
            if path.is_file() {
                self.catalog_previews.insert(entry.id.clone(), path);
                continue;
            }
            if self.catalog_previews.contains_key(&entry.id) {
                continue;
            }
            self.catalog_previews.insert(entry.id.clone(), path);
            let tx = self.catalog_tx.clone();
            let id = entry.id.clone();
            let cache = cache.clone();
            self.own(jobs::deliver(
                "theme preview",
                tx,
                &self.workspace.wake,
                move || {
                    let result = entry.fetch_preview(&cache);
                    Some(CatalogEvent::ThemePreview { id, result })
                },
            ));
        }
    }

    pub(in crate::app) fn refresh_catalog_views(&mut self, root: &mut RenderRoot) {
        self.catalog.entries = self.catalog_rows();
        self.catalog.themes = self.theme_rows();
        self.catalog.presets = self.preset_rows();
        if matches!(self.popup, Some(Popup::Extensions(_))) {
            self.refresh_extensions(root);
        } else {
            self.refresh_section(root, Section::Plugins);
        }
    }

    pub(in crate::app) fn theme_rows(&self) -> Vec<CatalogThemeRow> {
        let Some(catalog) = &self.catalog_data else {
            return Vec::new();
        };
        let root = self.workspace.root.folder();
        let active = self.vault_profile.appearance.theme.as_deref();
        catalog
            .themes
            .iter()
            .map(|entry| {
                let installed = root.is_some_and(|root| {
                    root.join(crate::vault_profile::FOLDER)
                        .join("themes")
                        .join(&entry.id)
                        .join(crate::vault_theme::FILE)
                        .is_file()
                });
                CatalogThemeRow {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    description: entry.description.clone().unwrap_or_default(),
                    mode: entry.mode.clone().unwrap_or_else(|| "light".into()),
                    preview: self.catalog_previews.get(&entry.id).filter(|path| path.is_file()).cloned(),
                    installed,
                    active: active == Some(entry.id.as_str()),
                }
            })
            .collect()
    }

    pub(in crate::app) fn preset_rows(&self) -> Vec<CatalogPresetRow> {
        let Some(catalog) = &self.catalog_data else {
            return Vec::new();
        };
        catalog
            .presets
            .iter()
            .map(|entry| CatalogPresetRow {
                id: entry.id.clone(),
                name: entry.name.clone(),
                description: entry.description.clone().unwrap_or_default(),
            })
            .collect()
    }

    pub(in crate::app) fn rollback_catalog(&mut self, id: &str, version: &str) -> Effect {
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            self.catalog.error = Some("no vault is open".into());
            return Effect::Content;
        };
        let cache = PackageCache::new(&self.workspace.data_dir);
        let Some(cached) = cache.entries(id).into_iter().find(|entry| entry.version == version) else {
            self.catalog.error = Some(format!("{id} {version} is not cached"));
            return Effect::Content;
        };
        let bytes = match std::fs::read(&cached.path) {
            Ok(bytes) if sha256(&bytes).eq_ignore_ascii_case(&cached.sha256) => bytes,
            Ok(_) => {
                self.catalog.error = Some(format!("{id} {version}: cache sha256 mismatch"));
                return Effect::Content;
            }
            Err(error) => {
                self.catalog.error = Some(format!("{}: {error}", cached.path.display()));
                return Effect::Content;
            }
        };
        let config = self.workspace.core.settings.get_config().plugins;
        let source = if cached.source == PluginSource::GitHub {
            PluginSource::GitHub
        } else {
            PluginSource::Server
        };
        let public_key = if source == PluginSource::Server {
            Some(config.effective_trust_key().to_owned())
        } else {
            // GitHub releases are a separate trust domain: only an explicitly
            // configured operator key applies there.
            let key = config.trust_key.trim();
            (!key.is_empty()).then(|| key.to_owned())
        };
        let trust = CatalogTrust {
            public_key,
            require_signature: config.require_signature && source == PluginSource::Server,
        };
        let id_owned = id.to_owned();
        let version_owned = version.to_owned();
        self.catalog.status = CatalogStatus::RollingBack(id_owned.clone());
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        let sha = cached.sha256;
        let repo = cached.repo;
        let tag = cached.tag;
        let commit = cached.commit;
        let signature = cached.signature;
        self.own(jobs::deliver(
            "plugin rollback",
            tx,
            &self.workspace.wake,
            move || {
                let result = crate::plugin_catalog::install_verified(
                    &scope,
                    InstallRequest {
                        bytes: &bytes,
                        sha256: &sha,
                        id: &id_owned,
                        version: Some(&version_owned),
                        signature: signature.as_deref(),
                        trust: &trust,
                        allow_unverified_signature: source == PluginSource::GitHub,
                        source,
                        repo: repo.as_deref(),
                        tag: tag.as_deref(),
                        commit: commit.as_deref(),
                    },
                )
                .map(|_| ());
                Some(CatalogEvent::RolledBack {
                    id: id_owned.clone(),
                    version: version_owned.clone(),
                    result,
                })
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn clear_catalog_cache(&mut self) -> Effect {
        match PackageCache::new(&self.workspace.data_dir)
            .clear()
            .and_then(|()| crate::plugin_github::clear_cache(&self.workspace.data_dir))
            .and_then(|()| crate::plugin_catalog::clear_cache(&self.workspace.data_dir))
        {
            Ok(()) => {
                self.catalog.error = None;
                self.catalog_previews.clear();
                self.catalog.entries = self.catalog_rows();
                self.catalog.themes = self.theme_rows();
                self.catalog.presets = self.preset_rows();
            }
            Err(error) => self.catalog.error = Some(error),
        }
        self.refresh_cache_stats();
        Effect::Content
    }

    fn catalog_result(&mut self, root: &mut RenderRoot, status: CatalogStatus, result: Result<(), String>) {
        match result {
            Ok(()) => {
                let installed_id = match &status {
                    CatalogStatus::Installed(id) | CatalogStatus::RolledBack { id, .. } => Some(id.clone()),
                    _ => None,
                };
                if let Some(id) = &installed_id {
                    self.activate_installed_package(id, crate::plugins::PluginSource::Server);
                }
                self.catalog.status = status;
                self.catalog.error = None;
                self.install_plugins();
                if let Some(id) = &installed_id {
                    let version = self
                        .installed_plugins
                        .iter()
                        .find(|plugin| &plugin.id == id)
                        .map(|plugin| plugin.version.clone())
                        .unwrap_or_default();
                    self.record_plugin_journal(
                        id,
                        &version,
                        crate::plugins::PluginSource::Server,
                        crate::plugins::PluginJournalEvent::Installed,
                        &[],
                        None,
                    );
                }
                self.refresh_cache_stats();
                self.replace_root(root);
            }
            Err(error) => {
                self.catalog.status = CatalogStatus::Idle;
                self.catalog.error = Some(error);
            }
        }
    }

    fn show_catalog_permissions_confirm(&mut self, root: &mut RenderRoot, id: &str, manifest: &milly_api::Manifest) {
        let installed = self
            .installed_plugins
            .iter()
            .find(|plugin| plugin.id == id)
            .cloned();
        let (title, description, confirm_label) = match installed {
            Some(plugin) => {
                let mut needed = crate::plugins::added_dangerous(&plugin.permissions, &manifest.permissions);
                for permission in crate::plugins::missing_grants(&self.vault_profile.plugins, id, &manifest.permissions) {
                    if !needed.contains(&permission) {
                        needed.push(permission);
                    }
                }
                let permissions = crate::plugin_update::labels(&needed);
                let description = crate::i18n::t_with(
                    "settings.plugins.updateConfirmDescription",
                    &[
                        ("id", id),
                        ("from", plugin.version.as_str()),
                        ("to", manifest.version.as_str()),
                        ("permissions", permissions.as_str()),
                    ],
                );
                (
                    t("settings.plugins.updateConfirmTitle"),
                    description,
                    t("settings.plugins.allowPermissions"),
                )
            }
            None => {
                let dangerous = crate::plugins::install_confirmation_permissions(&manifest.permissions);
                let permissions = crate::plugin_update::labels(&dangerous);
                let description = crate::i18n::t_with(
                    "settings.plugins.installPermissionsDescription",
                    &[
                        ("plugin", manifest.name.as_str()),
                        ("version", manifest.version.as_str()),
                        ("permissions", permissions.as_str()),
                    ],
                );
                (
                    t("settings.plugins.permissionsConfirmTitle"),
                    description,
                    t("settings.plugins.installAndAllow"),
                )
            }
        };
        let kind = crate::ui::settings::schema::ConfirmKind::CatalogInstallConfirm { id: id.to_owned() };
        let target = if matches!(&self.popup, Some(Popup::Settings { dialog, .. }) if dialog.confirm.is_none()) {
            Some(true)
        } else if matches!(&self.popup, Some(Popup::Extensions(ids)) if ids.confirm.is_none()) {
            Some(false)
        } else {
            None
        };
        let Some(is_settings) = target else {
            if self.popup.is_none() {
                self.ask_danger(
                    root,
                    super::super::confirm::Confirmed::CatalogInstall(id.to_owned()),
                    &title,
                    &description,
                    &t("common.cancel"),
                    &confirm_label,
                );
            }
            return;
        };
        let confirm = crate::app::confirm::add_confirm_dialog(
            root,
            &title,
            &description,
            &t("common.cancel"),
            &confirm_label,
        );
        if is_settings {
            if let Some(Popup::Settings { dialog, .. }) = &mut self.popup {
                dialog.confirm = Some((confirm, kind));
            }
        } else if let Some(Popup::Extensions(ids)) = &mut self.popup {
            ids.confirm = Some((confirm, kind));
        }
    }

    pub(super) fn refresh_cache_stats(&mut self) {
        let (count, bytes) = PackageCache::new(&self.workspace.data_dir).count_size();
        self.catalog.cache_count = count;
        self.catalog.cache_bytes = bytes;
    }

    pub(in crate::app) fn poll_catalog(&mut self, root: &mut RenderRoot) {
        let mut changed = false;
        let mut previews = false;
        while let Ok(event) = self.catalog_rx.try_recv() {
            changed = true;
            match event {
                CatalogEvent::Loaded(Ok(fetch)) => {
                    self.catalog_data = Some(fetch.catalog);
                    self.catalog.status = if fetch.unchanged {
                        CatalogStatus::UpToDate
                    } else {
                        CatalogStatus::Ready
                    };
                    self.catalog.error = None;
                    self.refresh_cache_stats();
                    previews = true;
                }
                CatalogEvent::Loaded(Err(error)) => {
                    self.catalog.status = CatalogStatus::Idle;
                    self.catalog.error = Some(error);
                }
                CatalogEvent::Confirm {
                    id,
                    manifest,
                    bytes,
                } => {
                    self.pending_catalog = Some((id.clone(), bytes, manifest.clone()));
                    self.catalog.status = if self.catalog_data.is_some() {
                        CatalogStatus::Ready
                    } else {
                        CatalogStatus::Idle
                    };
                    self.catalog.error = None;
                    self.show_catalog_permissions_confirm(root, &id, &manifest);
                }
                CatalogEvent::Installed { id, result } => {
                    self.catalog_result(root, CatalogStatus::Installed(id), result);
                }
                CatalogEvent::RolledBack { id, version, result } => {
                    self.catalog_result(root, CatalogStatus::RolledBack { id, version }, result);
                }
                CatalogEvent::ThemeInstalled { id, result } => {
                    match result.and_then(|theme| self.finish_theme_install(&id, theme)) {
                        Ok(()) => {
                            self.catalog.status = CatalogStatus::Installed(id);
                            self.catalog.error = None;
                            self.refresh_cache_stats();
                            self.reload_vault_profile(root);
                        }
                        Err(error) => {
                            self.catalog.status = CatalogStatus::Idle;
                            self.catalog.error = Some(error);
                        }
                    }
                }
                CatalogEvent::ThemePreview { id, result } => match result {
                    Ok(path) => {
                        self.catalog_previews.insert(id, path);
                    }
                    Err(_) => {
                        self.catalog_previews.remove(&id);
                    }
                },
                CatalogEvent::PresetInstalled { id, result } => {
                    match result.and_then(|profile| self.finish_preset_install(&profile)) {
                        Ok(()) => {
                            self.catalog.status = CatalogStatus::Installed(id);
                            self.catalog.error = None;
                            self.reload_vault_profile(root);
                        }
                        Err(error) => {
                            self.catalog.status = CatalogStatus::Idle;
                            self.catalog.error = Some(error);
                        }
                    }
                }
            }
        }
        if previews {
            self.start_theme_previews();
        }
        if changed {
            self.refresh_catalog_views(root);
        }
    }

    pub(super) fn catalog_rows(&self) -> Vec<CatalogRow> {
        let Some(catalog) = &self.catalog_data else {
            return Vec::new();
        };
        let root = self.workspace.root.folder();
        let cache = PackageCache::new(&self.workspace.data_dir);
        catalog
            .plugins
            .iter()
            .map(|entry| {
                let installed = root.and_then(|root| {
                    let path = root
                        .join(crate::vault_profile::FOLDER)
                        .join("plugins")
                        .join(&entry.id)
                        .join("manifest.toml");
                    milly_api::Manifest::load(&path).ok().map(|manifest| manifest.version)
                });
                let cached = installed.as_deref().and_then(|installed| cache.previous(&entry.id, installed)).map(|cached| cached.version);
                CatalogRow {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    version: entry.version.clone(),
                    description: entry.description.clone().unwrap_or_default(),
                    installed,
                    cached,
                }
            })
            .collect()
    }
}

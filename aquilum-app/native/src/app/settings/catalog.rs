use std::sync::mpsc::Sender;

use masonry::app::RenderRoot;

use super::*;
use crate::app::jobs;
use crate::app::CatalogEvent;
use crate::plugin_catalog::{Catalog, CatalogTrust, InstallRequest};
use crate::plugin_cache::{PackageCache, sha256};
use crate::plugin_lock::PluginSource;
use crate::ui::settings::schema::{CatalogRow, CatalogStatus, CatalogThemeRow};

impl App {
    fn begin_catalog_install(&mut self, id: &str) -> (Sender<CatalogEvent>, String) {
        self.catalog.status = CatalogStatus::Installing(id.to_owned());
        self.catalog.error = None;
        (self.catalog_tx.clone(), id.to_owned())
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
        let Some(entry) = self
            .catalog_data
            .as_ref()
            .and_then(|catalog| catalog.plugins.iter().find(|entry| entry.id == id))
            .cloned()
        else {
            self.catalog.error = Some(format!("plugin not in catalog: {id}"));
            return Effect::Content;
        };
        let Some(scope) = self.workspace.root.folder().map(Path::to_path_buf) else {
            self.catalog.error = Some("no vault is open".into());
            return Effect::Content;
        };
        let config = self.workspace.core.settings.get_config().plugins;
        let trust = CatalogTrust {
            public_key: Some(config.effective_trust_key().to_owned()),
            require_signature: config.require_signature,
        };
        let cache = crate::plugin_cache::PackageCache::new(&self.workspace.data_dir);
        let (tx, installed) = self.begin_catalog_install(id);
        self.own(jobs::deliver(
            "plugin install",
            tx,
            &self.workspace.wake,
            move || {
                let result = {
                    // Delta install: reuse an identical cached package instead
                    // of downloading it again.
                    let cached = crate::plugin_catalog::cached_package_bytes(&cache, &entry);
                    let reused = cached.is_some();
                    let bytes = match cached {
                        Some(bytes) => Ok(bytes),
                        None => entry.fetch_bytes(),
                    };
                    bytes.and_then(|bytes| {
                        let locked = crate::plugin_catalog::install_verified(
                            &scope,
                            InstallRequest {
                                bytes: &bytes,
                                sha256: &entry.sha256,
                                id: &entry.id,
                                version: Some(&entry.version),
                                signature: entry.signature.as_deref(),
                                trust: &trust,
                                allow_unverified_signature: false,
                                source: PluginSource::Server,
                                repo: None,
                                tag: None,
                                commit: None,
                            },
                        )?;
                        if !reused
                            && let Err(error) =
                                cache.store(&locked, &bytes, entry.signature.as_deref())
                        {
                            report!("plugin cache: {error}");
                        }
                        Ok(())
                    })
                };
                Some(CatalogEvent::Installed { id: installed, result })
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn install_theme(&mut self, id: &str) -> Effect {
        let Some(entry) = self
            .catalog_data
            .as_ref()
            .and_then(|catalog| catalog.themes.iter().find(|entry| entry.id == id))
            .cloned()
        else {
            self.catalog.error = Some(format!("theme not in catalog: {id}"));
            return Effect::Content;
        };
        if self.workspace.root.folder().is_none() {
            self.catalog.error = Some("no vault is open".into());
            return Effect::Content;
        }
        let (tx, installed) = self.begin_catalog_install(id);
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

    pub(in crate::app) fn refresh_catalog_views(&mut self, root: &mut RenderRoot) {
        self.catalog.entries = self.catalog_rows();
        self.catalog.themes = self.theme_rows();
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
                    installed,
                    active: active == Some(entry.id.as_str()),
                }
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

    pub(super) fn clear_catalog_cache(&mut self) -> Effect {
        match PackageCache::new(&self.workspace.data_dir)
            .clear()
            .and_then(|()| crate::plugin_github::clear_cache(&self.workspace.data_dir))
            .and_then(|()| crate::plugin_catalog::clear_cache(&self.workspace.data_dir))
        {
            Ok(()) => {
                self.catalog.error = None;
                self.catalog.entries = self.catalog_rows();
            }
            Err(error) => self.catalog.error = Some(error),
        }
        self.refresh_cache_stats();
        Effect::Content
    }

    fn catalog_result(&mut self, root: &mut RenderRoot, status: CatalogStatus, result: Result<(), String>) {
        match result {
            Ok(()) => {
                self.catalog.status = status;
                self.catalog.error = None;
                self.install_plugins();
                self.refresh_cache_stats();
                self.replace_root(root);
            }
            Err(error) => {
                self.catalog.status = CatalogStatus::Idle;
                self.catalog.error = Some(error);
            }
        }
    }

    pub(super) fn refresh_cache_stats(&mut self) {
        let (count, bytes) = PackageCache::new(&self.workspace.data_dir).count_size();
        self.catalog.cache_count = count;
        self.catalog.cache_bytes = bytes;
    }

    pub(in crate::app) fn poll_catalog(&mut self, root: &mut RenderRoot) {
        let mut changed = false;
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
                }
                CatalogEvent::Loaded(Err(error)) => {
                    self.catalog.status = CatalogStatus::Idle;
                    self.catalog.error = Some(error);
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
            }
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

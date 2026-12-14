use masonry::app::RenderRoot;

use super::*;
use crate::app::jobs;
use crate::app::CatalogEvent;
use crate::plugin_catalog::{Catalog, CatalogEntry, CatalogTrust};
use crate::plugin_cache::{PackageCache, sha256};
use crate::ui::settings::schema::{CatalogRow, CatalogStatus};

impl App {
    pub(super) fn refresh_catalog(&mut self) -> Effect {
        let url = self
            .workspace
            .core
            .settings
            .get_config()
            .plugins
            .catalog_url
            .trim()
            .to_owned();
        if url.is_empty() {
            self.catalog.error = Some(t("settings.plugins.catalogUrlHint"));
            self.catalog.status = CatalogStatus::Idle;
            return Effect::Content;
        }
        self.catalog.status = CatalogStatus::Loading;
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        self.own(jobs::deliver(
            "plugin catalog",
            tx,
            &self.workspace.wake,
            move || Some(CatalogEvent::Loaded(Catalog::fetch(&url))),
        ));
        Effect::Content
    }

    pub(super) fn install_catalog(&mut self, id: &str) -> Effect {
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
            public_key: (!config.trust_key.trim().is_empty()).then_some(config.trust_key),
            require_signature: config.require_signature,
        };
        let cache = crate::plugin_cache::PackageCache::new(&self.workspace.data_dir);
        self.catalog.status = CatalogStatus::Installing(id.to_owned());
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        let installed = id.to_owned();
        self.own(jobs::deliver(
            "plugin install",
            tx,
            &self.workspace.wake,
            move || {
                let result = entry.fetch_bytes().and_then(|bytes| {
                    entry.install_bytes(&scope, &bytes, &trust)?;
                    if let Err(error) = cache.store(&entry.id, &entry.version, &bytes, &entry.sha256, entry.signature.as_deref()) {
                        report!("plugin cache: {error}");
                    }
                    Ok(())
                });
                Some(CatalogEvent::Installed { id: installed, result })
            },
        ));
        Effect::Content
    }

    pub(super) fn rollback_catalog(&mut self, id: &str, version: &str) -> Effect {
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
        let trust = CatalogTrust {
            public_key: (!config.trust_key.trim().is_empty()).then_some(config.trust_key),
            require_signature: config.require_signature,
        };
        let entry = CatalogEntry {
            id: id.to_owned(),
            name: id.to_owned(),
            version: version.to_owned(),
            download: String::new(),
            sha256: cached.sha256,
            description: None,
            signature: cached.signature,
        };
        self.catalog.status = CatalogStatus::RollingBack(id.to_owned());
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        let installed = id.to_owned();
        let rolled = version.to_owned();
        self.own(jobs::deliver(
            "plugin rollback",
            tx,
            &self.workspace.wake,
            move || Some(CatalogEvent::RolledBack {
                id: installed,
                version: rolled,
                result: entry.install_bytes(&scope, &bytes, &trust),
            }),
        ));
        Effect::Content
    }

    pub(super) fn clear_catalog_cache(&mut self) -> Effect {
        if let Err(error) = PackageCache::new(&self.workspace.data_dir).clear() {
            self.catalog.error = Some(error);
        } else {
            self.catalog.error = None;
            self.catalog.entries = self.catalog_rows();
        }
        self.refresh_cache_stats();
        Effect::Content
    }

    fn refresh_cache_stats(&mut self) {
        let (count, bytes) = PackageCache::new(&self.workspace.data_dir).count_size();
        self.catalog.cache_count = count;
        self.catalog.cache_bytes = bytes;
    }

    pub(in crate::app) fn poll_catalog(&mut self, root: &mut RenderRoot) {
        while let Ok(event) = self.catalog_rx.try_recv() {
            match event {
                CatalogEvent::Loaded(Ok(catalog)) => {
                    self.catalog_data = Some(catalog);
                    self.catalog.status = CatalogStatus::Ready;
                    self.catalog.error = None;
                    self.catalog.entries = self.catalog_rows();
                    self.refresh_cache_stats();
                }
                CatalogEvent::Loaded(Err(error)) => {
                    self.catalog.status = CatalogStatus::Idle;
                    self.catalog.error = Some(error);
                }
                CatalogEvent::Installed { id, result } => match result {
                    Ok(()) => {
                        self.catalog.status = CatalogStatus::Installed(id);
                        self.catalog.error = None;
                        self.install_plugins();
                        self.catalog.entries = self.catalog_rows();
                        self.refresh_cache_stats();
                        self.replace_root(root);
                    }
                    Err(error) => {
                        self.catalog.status = CatalogStatus::Idle;
                        self.catalog.error = Some(error);
                    }
                },
                CatalogEvent::RolledBack { id, version, result } => match result {
                    Ok(()) => {
                        self.catalog.status = CatalogStatus::RolledBack { id, version };
                        self.catalog.error = None;
                        self.install_plugins();
                        self.catalog.entries = self.catalog_rows();
                        self.refresh_cache_stats();
                        self.replace_root(root);
                    }
                    Err(error) => {
                        self.catalog.status = CatalogStatus::Idle;
                        self.catalog.error = Some(error);
                    }
                },
            }
            self.refresh_section(root, Section::Plugins);
        }
    }

    fn catalog_rows(&self) -> Vec<CatalogRow> {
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

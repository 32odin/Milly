use masonry::app::RenderRoot;

use super::*;
use crate::app::jobs;
use crate::app::CatalogEvent;
use crate::plugin_catalog::{Catalog, CatalogTrust};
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
        self.catalog.status = CatalogStatus::Installing(id.to_owned());
        self.catalog.error = None;
        let tx = self.catalog_tx.clone();
        let installed = id.to_owned();
        self.own(jobs::deliver(
            "plugin install",
            tx,
            &self.workspace.wake,
            move || {
                Some(CatalogEvent::Installed {
                    id: installed,
                    result: entry.install(&scope, &trust),
                })
            },
        ));
        Effect::Content
    }

    pub(in crate::app) fn poll_catalog(&mut self, root: &mut RenderRoot) {
        while let Ok(event) = self.catalog_rx.try_recv() {
            match event {
                CatalogEvent::Loaded(Ok(catalog)) => {
                    self.catalog_data = Some(catalog);
                    self.catalog.status = CatalogStatus::Ready;
                    self.catalog.error = None;
                    self.catalog.entries = self.catalog_rows();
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
        catalog
            .plugins
            .iter()
            .map(|entry| CatalogRow {
                id: entry.id.clone(),
                name: entry.name.clone(),
                version: entry.version.clone(),
                description: entry.description.clone().unwrap_or_default(),
                installed: root.and_then(|root| {
                    let path = root
                        .join(crate::vault_profile::FOLDER)
                        .join("plugins")
                        .join(&entry.id)
                        .join("manifest.toml");
                    milly_api::Manifest::load(&path).ok().map(|manifest| manifest.version)
                }),
            })
            .collect()
    }
}

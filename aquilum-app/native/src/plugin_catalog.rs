//! Server plugin catalog and installer (ADR-0024).
//!
//! The catalog is JSON; a package is a JSON object with the manifest TOML and
//! the Lua source. The installer verifies the package SHA-256, writes the pack
//! into `<vault>/.milly/plugins/<id>/`, and pins it in `plugins.lock`.
//!
//! This module deliberately has no UI. The catalog browser/command will use the
//! same functions later.

use std::fs;
use std::io::Read;
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::plugin_lock::{PluginLock, PluginLockEntry, PluginSource};

#[derive(Clone, Debug, Deserialize)]
pub struct Catalog {
    #[serde(default)]
    pub plugins: Vec<CatalogEntry>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct CatalogEntry {
    pub id: String,
    pub name: String,
    pub version: String,
    pub download: String,
    pub sha256: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Package {
    manifest: String,
    main_lua: String,
}

impl Catalog {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| format!("catalog: {error}"))
    }

    pub fn fetch(url: &str) -> Result<Self, String> {
        let agent = aquilum_core::web_agent::agent(
            "plugin catalog",
            aquilum_core::web_agent::TRANSFER_TIMEOUT,
        );
        let response = agent.get(url).call().map_err(|error| error.to_string())?;
        let mut text = String::new();
        response
            .into_reader()
            .read_to_string(&mut text)
            .map_err(|error| error.to_string())?;
        Self::parse(&text)
    }
}

impl CatalogEntry {
    /// Download the package and install it into `scope`.
    pub fn install(&self, scope: &Path) -> Result<(), String> {
        let agent = aquilum_core::web_agent::agent(
            "plugin install",
            aquilum_core::web_agent::TRANSFER_TIMEOUT,
        );
        let response = agent
            .get(&self.download)
            .call()
            .map_err(|error| error.to_string())?;
        let mut bytes = Vec::new();
        response
            .into_reader()
            .read_to_end(&mut bytes)
            .map_err(|error| error.to_string())?;
        self.install_bytes(scope, &bytes)
    }

    /// Install already-downloaded package bytes. Used by the UI and tests.
    pub fn install_bytes(&self, scope: &Path, bytes: &[u8]) -> Result<(), String> {
        let actual = sha256(bytes);
        if !actual.eq_ignore_ascii_case(&self.sha256) {
            return Err(format!(
                "{}: sha256 mismatch (expected {}, got {actual})",
                self.id, self.sha256
            ));
        }
        if !safe_id(&self.id) {
            return Err(format!("unsafe plugin id: {}", self.id));
        }
        if crate::plugins::is_builtin_id(&self.id) {
            return Err(format!("plugin id is reserved by a built-in: {}", self.id));
        }
        let package: Package = serde_json::from_slice(bytes)
            .map_err(|error| format!("{}: package: {error}", self.id))?;
        let manifest = milly_api::Manifest::parse(&package.manifest)
            .map_err(|error| format!("{}: manifest: {error}", self.id))?;
        manifest
            .check(milly_api::API_VERSION)
            .map_err(|error| format!("{}: {error}", self.id))?;
        if manifest.id != self.id {
            return Err(format!(
                "{}: package manifest id is {}",
                self.id, manifest.id
            ));
        }
        if manifest.version != self.version {
            return Err(format!(
                "{}: package version {} does not match catalog {}",
                self.id, manifest.version, self.version
            ));
        }

        let folder = scope
            .join(crate::vault_profile::FOLDER)
            .join("plugins")
            .join(&self.id);
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        write_atomic(&folder.join("manifest.toml"), &package.manifest)?;
        write_atomic(&folder.join("main.lua"), &package.main_lua)?;

        let (mut lock, _) = PluginLock::load(Some(scope));
        lock.upsert(PluginLockEntry {
            id: self.id.clone(),
            version: self.version.clone(),
            source: PluginSource::Server,
            sha256: Some(actual),
        });
        lock.save(scope)?;
        Ok(())
    }
}

fn write_atomic(path: &Path, text: &str) -> Result<(), String> {
    let temp = path.with_file_name(format!(
        ".{}.tmp",
        path.file_name().unwrap_or_default().to_string_lossy()
    ));
    fs::write(&temp, text).map_err(|error| format!("{}: {error}", temp.display()))?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    fs::rename(&temp, path).map_err(|error| format!("{}: {error}", path.display()))
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn safe_id(id: &str) -> bool {
    !id.is_empty()
        && id != "."
        && id != ".."
        && !id.contains(['/', '\\'])
        && !id.starts_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    fn package(id: &str, version: &str, lua: &str) -> String {
        serde_json::json!({
            "manifest": format!(
                "id = \"{id}\"\nname = \"Demo\"\nversion = \"{version}\"\napi_version = 0\nentry = \"main.lua\"\n"
            ),
            "main_lua": lua,
        })
        .to_string()
    }

    fn entry(id: &str, version: &str, bytes: &[u8]) -> CatalogEntry {
        CatalogEntry {
            id: id.into(),
            name: "Demo".into(),
            version: version.into(),
            download: "https://example.invalid/demo.json".into(),
            sha256: sha256(bytes),
            description: None,
        }
    }

    #[test]
    fn a_package_is_installed_and_pinned() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = package("demo.lua", "0.1.0", "milly.log('hi')").into_bytes();
        let entry = entry("demo.lua", "0.1.0", &bytes);
        entry.install_bytes(vault.path(), &bytes).unwrap();

        let folder = vault.path().join(".milly/plugins/demo.lua");
        assert!(folder.join("manifest.toml").is_file());
        assert!(folder.join("main.lua").is_file());
        let (lock, error) = PluginLock::load(Some(vault.path()));
        assert_eq!(error, None);
        assert_eq!(lock.plugin.len(), 1);
        assert_eq!(lock.plugin[0].source, PluginSource::Server);
    }

    #[test]
    fn a_bad_hash_is_rejected() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = package("demo.lua", "0.1.0", "").into_bytes();
        let mut entry = entry("demo.lua", "0.1.0", &bytes);
        entry.sha256 = "00".repeat(32);
        let error = entry.install_bytes(vault.path(), &bytes).unwrap_err();
        assert!(error.contains("sha256 mismatch"));
        assert!(!vault.path().join(".milly/plugins/demo.lua").exists());
    }

    #[test]
    fn built_in_and_unsafe_ids_are_rejected() {
        let vault = tempfile::tempdir().unwrap();
        for id in ["milly.bases", "../escape", ".hidden"] {
            let bytes = package(id, "0.1.0", "").into_bytes();
            let entry = entry(id, "0.1.0", &bytes);
            assert!(entry.install_bytes(vault.path(), &bytes).is_err(), "{id}");
        }
    }
}

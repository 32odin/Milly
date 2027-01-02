//! Server plugin catalog and installer (ADR-0024, ADR-0032).
//!
//! The catalog is JSON; a package is a `.millypack` ZIP archive with the
//! manifest TOML, Lua source and assets, or the legacy JSON object with just
//! the manifest and Lua source. The installer verifies the package SHA-256,
//! atomically replaces `<vault>/.milly/plugins/<id>/`, and pins it in
//! `plugins.lock`.
//!
//! This module deliberately has no UI; Settings → Plugins uses the shared
//! installer for catalog and GitHub sources.

use std::io::Read;
use std::path::{Path, PathBuf};

use base64::Engine;
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::plugin_cache::{PackageCache, sha256 as sha256_bytes};
use crate::plugin_lock::{PluginLock, PluginLockEntry, PluginSource};

/// App-level HTTP cache for catalog responses (ETag / Last-Modified).
const CACHE_FOLDER: &str = "plugin-catalog-cache";
const MAX_CATALOG_BYTES: u64 = 8 * 1024 * 1024;
const MAX_PACKAGE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_THEME_BYTES: u64 = 64 * 1024;
const MAX_PRESET_BYTES: u64 = 64 * 1024;
const MAX_PREVIEW_BYTES: u64 = 2 * 1024 * 1024;
const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Result of a conditional catalog refresh (delta updates).
pub struct CatalogFetch {
    pub catalog: Catalog,
    /// `true` when the server answered 304 Not Modified and the cached copy
    /// was reused instead of downloading the catalog again.
    pub unchanged: bool,
}

/// Folder under app data that keeps the last catalog body and validators.
pub fn cache_dir(data_dir: &Path) -> PathBuf {
    data_dir.join(CACHE_FOLDER)
}

pub fn clear_cache(data_dir: &Path) -> Result<(), String> {
    crate::plugin_cache::remove_dir(&cache_dir(data_dir))
}

#[derive(Clone, Debug, Deserialize)]
pub struct Catalog {
    #[serde(default)]
    pub plugins: Vec<CatalogEntry>,
    #[serde(default)]
    pub themes: Vec<ThemeCatalogEntry>,
    #[serde(default)]
    pub presets: Vec<PresetCatalogEntry>,
}

/// Theme entry in the extensions catalog. The catalog also carries a
/// `preview` image URL and license for display in the Extensions window.
#[derive(Clone, Debug, Deserialize)]
pub struct ThemeCatalogEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub mode: Option<String>,
    pub download: String,
    #[serde(default)]
    pub preview: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

impl ThemeCatalogEntry {
    /// Download the theme TOML with the shared transfer timeout and size cap.
    pub fn fetch_toml(&self) -> Result<String, String> {
        let bytes = download_bytes(&self.download, "theme catalog", Some(MAX_THEME_BYTES))?;
        if bytes.len() as u64 > MAX_THEME_BYTES {
            return Err(format!(
                "{}: theme file is larger than {} KiB",
                self.id,
                MAX_THEME_BYTES / 1024
            ));
        }
        String::from_utf8(bytes).map_err(|error| format!("{}: {error}", self.id))
    }

    /// Download and cache the theme preview PNG. The path stays under
    /// `preview_cache_dir(data_dir)` and is derived only from the validated id.
    pub fn fetch_preview(&self, cache_dir: &Path) -> Result<PathBuf, String> {
        let url = self
            .preview
            .as_deref()
            .ok_or_else(|| format!("{}: preview is missing", self.id))?;
        let bytes = download_bytes(url, "theme preview", Some(MAX_PREVIEW_BYTES))?;
        if bytes.len() as u64 > MAX_PREVIEW_BYTES {
            return Err(format!(
                "{}: preview is larger than {} KiB",
                self.id,
                MAX_PREVIEW_BYTES / 1024
            ));
        }
        if !bytes.starts_with(PNG_SIGNATURE) {
            return Err(format!("{}: preview is not a PNG image", self.id));
        }
        let path = preview_path(cache_dir, &self.id)?;
        let parent = path
            .parent()
            .ok_or_else(|| format!("{}: preview path has no folder", self.id))?;
        std::fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        let temp = path.with_extension("tmp");
        std::fs::write(&temp, &bytes).map_err(|error| error.to_string())?;
        std::fs::rename(&temp, &path).map_err(|error| error.to_string())?;
        Ok(path)
    }
}

/// App-level cache folder for downloaded theme preview PNGs.
pub fn preview_cache_dir(data_dir: &Path) -> PathBuf {
    cache_dir(data_dir).join("previews")
}

pub fn preview_path(cache_dir: &Path, id: &str) -> Result<PathBuf, String> {
    let valid = !id.is_empty()
        && !id.starts_with('.')
        && id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'));
    if !valid {
        return Err(format!("unsafe theme id `{id}`"));
    }
    Ok(cache_dir.join(format!("{id}.png")))
}

/// Vault preset entry in the extensions catalog.
#[derive(Clone, Debug, Deserialize)]
pub struct PresetCatalogEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    pub download: String,
}

impl PresetCatalogEntry {
    /// Download and parse the preset `vault.toml`.
    pub fn fetch_profile(&self) -> Result<crate::vault_profile::VaultProfile, String> {
        let bytes = download_bytes(&self.download, "preset catalog", Some(MAX_PRESET_BYTES))?;
        if bytes.len() as u64 > MAX_PRESET_BYTES {
            return Err(format!(
                "{}: preset file is larger than {} KiB",
                self.id,
                MAX_PRESET_BYTES / 1024
            ));
        }
        let text = String::from_utf8(bytes).map_err(|error| format!("{}: {error}", self.id))?;
        parse_preset_profile(&self.id, &text)
    }
}

fn parse_preset_profile(
    id: &str,
    text: &str,
) -> Result<crate::vault_profile::VaultProfile, String> {
    let profile: crate::vault_profile::VaultProfile =
        toml::from_str(text).map_err(|error| format!("{id}: {error}"))?;
    if let Some(accent) = profile.appearance.accent.as_deref()
        && !valid_hex_color(accent)
    {
        return Err(format!("{id}: invalid accent color `{accent}`"));
    }
    for snippet in &profile.appearance.snippets {
        if snippet.is_empty()
            || snippet == "."
            || snippet == ".."
            || snippet.contains(['/', '\\'])
        {
            return Err(format!("{id}: invalid snippet name `{snippet}`"));
        }
    }
    Ok(profile)
}

fn valid_hex_color(text: &str) -> bool {
    text.strip_prefix('#')
        .is_some_and(|hex| hex.len() == 6 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

fn download_bytes(url: &str, purpose: &str, limit: Option<u64>) -> Result<Vec<u8>, String> {
    let agent = aquilum_core::web_agent::agent_for(purpose, aquilum_core::web_agent::TRANSFER_TIMEOUT, url);
    let response = agent.get(url).call().map_err(|error| error.to_string())?;
    let mut bytes = Vec::new();
    let mut reader = response.into_reader();
    match limit {
        Some(limit) => {
            reader
                .take(limit + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
        }
        None => {
            reader
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
        }
    }
    Ok(bytes)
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
    /// Detached minisign signature over the raw package bytes. Optional for
    /// transitional catalogs; `CatalogTrust::require_signature` can enforce it.
    #[serde(default)]
    pub signature: Option<String>,
}

/// Local trust policy for package verification. The public key is a base64
/// minisign key (raw `RWQ…` or a full key block).
#[derive(Clone, Debug, Default)]
pub struct CatalogTrust {
    pub public_key: Option<String>,
    pub require_signature: bool,
}

/// Inputs for one verified package install. Catalog and GitHub sources share
/// the same hash, signature, manifest and atomic-write checks.
pub struct InstallRequest<'a> {
    pub bytes: &'a [u8],
    pub sha256: &'a str,
    pub id: &'a str,
    pub version: Option<&'a str>,
    pub signature: Option<&'a str>,
    pub trust: &'a CatalogTrust,
    /// GitHub releases may be unsigned; a present signature still has to match
    /// a configured key.
    pub allow_unverified_signature: bool,
    pub source: PluginSource,
    pub repo: Option<&'a str>,
    pub tag: Option<&'a str>,
    pub commit: Option<&'a str>,
}

impl Catalog {
    pub fn parse(text: &str) -> Result<Self, String> {
        serde_json::from_str(text).map_err(|error| format!("catalog: {error}"))
    }

    pub fn fetch(url: &str) -> Result<Self, String> {
        Self::fetch_cached(url, None).map(|fetch| fetch.catalog)
    }

    /// Fetch the catalog with HTTP revalidation. When a cache folder is given
    /// and the server provided an ETag or Last-Modified validator, the next
    /// refresh sends `If-None-Match` / `If-Modified-Since` and a 304 response
    /// reuses the cached JSON instead of downloading it again (delta refresh).
    pub fn fetch_cached(url: &str, cache: Option<&Path>) -> Result<CatalogFetch, String> {
        let (cached, etag, modified) = match cache {
            Some(root) => read_cache(root, url),
            None => (None, None, None),
        };
        let agent = aquilum_core::web_agent::agent_for(
            "plugin catalog",
            aquilum_core::web_agent::TRANSFER_TIMEOUT,
            url,
        );
        let mut request = agent.get(url);
        if let Some(etag) = etag.as_deref() {
            request = request.set("If-None-Match", etag);
        }
        if let Some(modified) = modified.as_deref() {
            request = request.set("If-Modified-Since", modified);
        }
        let response = request.call().map_err(|error| error.to_string())?;
        let status = response.status();
        let new_etag = response.header("etag").map(str::to_owned);
        let new_modified = response.header("last-modified").map(str::to_owned);
        let bytes = if status == 304 {
            cached.ok_or_else(|| format!("catalog returned 304 without a cached copy for {url}"))?
        } else {
            let mut bytes = Vec::new();
            response
                .into_reader()
                .take(MAX_CATALOG_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(|error| error.to_string())?;
            if bytes.len() as u64 > MAX_CATALOG_BYTES {
                return Err(format!(
                    "catalog: response is larger than {} MiB",
                    MAX_CATALOG_BYTES / (1024 * 1024)
                ));
            }
            if let Some(root) = cache {
                store_cache(
                    root,
                    url,
                    &bytes,
                    new_etag.as_deref(),
                    new_modified.as_deref(),
                );
            }
            bytes
        };
        let text = String::from_utf8(bytes).map_err(|error| format!("catalog: {error}"))?;
        Ok(CatalogFetch {
            catalog: Self::parse(&text)?,
            unchanged: status == 304,
        })
    }
}

fn cache_file(root: &Path, url: &str) -> PathBuf {
    root.join(format!("{}.json", sha256_bytes(url.as_bytes())))
}

fn read_cache(root: &Path, url: &str) -> (Option<Vec<u8>>, Option<String>, Option<String>) {
    let path = cache_file(root, url);
    let Ok(body) = std::fs::read(&path) else {
        return (None, None, None);
    };
    let validator = |extension: &str| {
        std::fs::read_to_string(path.with_extension(extension))
            .ok()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
    };
    let etag = validator("etag");
    let modified = validator("modified");
    if etag.is_none() && modified.is_none() {
        return (None, None, None);
    }
    (Some(body), etag, modified)
}

fn store_cache(root: &Path, url: &str, body: &[u8], etag: Option<&str>, modified: Option<&str>) {
    if etag.is_none() && modified.is_none() {
        return;
    }
    let path = cache_file(root, url);
    if std::fs::create_dir_all(root).is_err() || std::fs::write(&path, body).is_err() {
        return;
    }
    let _ = std::fs::write(path.with_extension("etag"), etag.unwrap_or_default());
    let _ = std::fs::write(
        path.with_extension("modified"),
        modified.unwrap_or_default(),
    );
}

/// Return the bytes of a package already in the app-level cache when the
/// cached version and SHA-256 match the catalog entry. This lets reinstalls
/// and updates reuse an identical downloaded package (delta installs).
pub fn cached_package_bytes(cache: &PackageCache, entry: &CatalogEntry) -> Option<Vec<u8>> {
    let expected = entry.sha256.trim();
    let cached = cache.entries(&entry.id).into_iter().find(|package| {
        package.version == entry.version && package.sha256.eq_ignore_ascii_case(expected)
    })?;
    let bytes = std::fs::read(&cached.path).ok()?;
    sha256_bytes(&bytes)
        .eq_ignore_ascii_case(&cached.sha256)
        .then_some(bytes)
}

impl CatalogEntry {
    /// Download the package and install it into `scope`.
    pub fn fetch_bytes(&self) -> Result<Vec<u8>, String> {
        let bytes = download_bytes(&self.download, "plugin install", Some(MAX_PACKAGE_BYTES))?;
        if bytes.len() as u64 > MAX_PACKAGE_BYTES {
            return Err(format!(
                "{}: package is larger than {} MiB",
                self.id,
                MAX_PACKAGE_BYTES / 1024 / 1024
            ));
        }
        Ok(bytes)
    }

    /// Install already-downloaded package bytes. Used by the UI and tests.
    #[cfg(test)]
    pub fn install_bytes(
        &self,
        scope: &Path,
        bytes: &[u8],
        trust: &CatalogTrust,
    ) -> Result<(), String> {
        install_verified(
            scope,
            InstallRequest {
                bytes,
                sha256: &self.sha256,
                id: &self.id,
                version: Some(&self.version),
                signature: self.signature.as_deref(),
                trust,
                allow_unverified_signature: false,
                source: PluginSource::Server,
                repo: None,
                tag: None,
                commit: None,
            },
        )
        .map(|_| ())
    }
}

pub fn install_verified(
    scope: &Path,
    request: InstallRequest<'_>,
) -> Result<PluginLockEntry, String> {
    let checked = check_package(&request)?;
    crate::plugin_package::install(scope, &checked.manifest.id, &checked.package)
        .map_err(|error| format!("{}: {error}", checked.manifest.id))?;
    let locked = PluginLockEntry {
        id: checked.manifest.id.clone(),
        version: checked.manifest.version.clone(),
        source: request.source,
        sha256: Some(checked.sha256),
        repo: request.repo.map(str::to_owned),
        tag: request.tag.map(str::to_owned),
        commit: request.commit.map(str::to_owned),
    };
    let (mut lock, _) = PluginLock::load(Some(scope));
    lock.upsert(locked.clone());
    lock.save(scope)?;
    Ok(locked)
}

/// Verify a package the same way [`install_verified`] does without writing
/// anything to the vault. Used to show permission confirmations before install.
pub fn inspect_verified(request: &InstallRequest<'_>) -> Result<milly_api::Manifest, String> {
    Ok(check_package(request)?.manifest)
}

struct CheckedPackage {
    package: crate::plugin_package::Package,
    manifest: milly_api::Manifest,
    sha256: String,
}

fn check_package(request: &InstallRequest<'_>) -> Result<CheckedPackage, String> {
    let actual = sha256(request.bytes);
    if !actual.eq_ignore_ascii_case(request.sha256) {
        return Err(format!(
            "{}: sha256 mismatch (expected {}, got {actual})",
            request.id, request.sha256
        ));
    }
    match request.signature {
        Some(signature) => match request.trust.public_key.as_deref() {
            Some(key) => verify_signature(request.bytes, signature, key)
                .map_err(|error| format!("{}: signature: {error}", request.id))?,
            None if request.allow_unverified_signature => {}
            None => {
                return Err(format!("{}: signed package but no trust key", request.id));
            }
        },
        None if request.trust.require_signature => {
            return Err(format!("{}: unsigned package rejected", request.id));
        }
        None => {}
    }
    if !crate::plugin_package::safe_id(request.id) {
        return Err(format!("unsafe plugin id: {}", request.id));
    }
    if crate::is_builtin_id(request.id) {
        return Err(format!(
            "plugin id is reserved by a built-in: {}",
            request.id
        ));
    }
    let package = crate::plugin_package::Package::parse(request.bytes)
        .map_err(|error| format!("{}: {error}", request.id))?;
    let manifest = milly_api::Manifest::parse(package.manifest())
        .map_err(|error| format!("{}: manifest: {error}", request.id))?;
    manifest
        .check(milly_api::API_VERSION)
        .map_err(|error| format!("{}: {error}", request.id))?;
    if manifest.id != request.id {
        return Err(format!(
            "{}: package manifest id is {}",
            request.id, manifest.id
        ));
    }
    if let Some(version) = request.version
        && manifest.version != version
    {
        return Err(format!(
            "{}: package version {} does not match catalog {}",
            manifest.id, manifest.version, version
        ));
    }
    Ok(CheckedPackage {
        package,
        manifest,
        sha256: actual,
    })
}

pub fn verify_signature(data: &[u8], signature: &str, key: &str) -> Result<(), String> {
    let key_text = decoded_block(key);
    let key = if key_text.contains('\n') {
        minisign_verify::PublicKey::decode(&key_text)
    } else {
        minisign_verify::PublicKey::from_base64(key_text.trim())
    }
    .map_err(|error| error.to_string())?;
    let signature = minisign_verify::Signature::decode(&decoded_block(signature))
        .map_err(|error| error.to_string())?;
    key.verify(data, &signature, true)
        .map_err(|error| error.to_string())
}

/// Trust values may be raw minisign text or a base64-wrapped block.
fn decoded_block(text: &str) -> String {
    let trimmed = text.trim();
    base64::engine::general_purpose::STANDARD
        .decode(trimmed)
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok())
        .filter(|decoded| decoded.contains('\n'))
        .unwrap_or_else(|| trimmed.to_owned())
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};

    fn package(id: &str, version: &str, lua: &str) -> String {
        serde_json::json!({
            "manifest": format!(
                "id = \"{id}\"\nname = \"Demo\"\nversion = \"{version}\"\napi_version = 1\nentry = \"main.lua\"\n"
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
            signature: None,
        }
    }

    fn lock_entry(id: &str, version: &str, bytes: &[u8]) -> PluginLockEntry {
        PluginLockEntry {
            id: id.into(),
            version: version.into(),
            source: PluginSource::Server,
            sha256: Some(sha256(bytes)),
            repo: None,
            tag: None,
            commit: None,
        }
    }

    fn millypack(id: &str, version: &str, lua: &str, assets: &[(&str, &[u8])]) -> Vec<u8> {
        let manifest = format!(
            "id = \"{id}\"\nname = \"Demo\"\nversion = \"{version}\"\napi_version = 1\nentry = \"main.lua\"\n"
        );
        let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, data) in [
            ("manifest.toml", manifest.as_bytes()),
            ("main.lua", lua.as_bytes()),
        ] {
            writer
                .start_file(
                    name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
            writer.write_all(data).unwrap();
        }
        for (name, data) in assets {
            writer
                .start_file(
                    *name,
                    zip::write::SimpleFileOptions::default()
                        .compression_method(zip::CompressionMethod::Deflated),
                )
                .unwrap();
            writer.write_all(data).unwrap();
        }
        writer.finish().unwrap().into_inner()
    }

    #[test]
    fn a_package_is_installed_and_pinned() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = package("demo.lua", "0.1.0", "milly.log('hi')").into_bytes();
        let entry = entry("demo.lua", "0.1.0", &bytes);
        entry
            .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap();

        let folder = vault.path().join(".milly/plugins/demo.lua");
        assert!(folder.join("manifest.toml").is_file());
        assert!(folder.join("main.lua").is_file());
        let (lock, error) = PluginLock::load(Some(vault.path()));
        assert_eq!(error, None);
        assert_eq!(lock.plugin.len(), 1);
        assert_eq!(lock.plugin[0].source, PluginSource::Server);
    }

    #[test]
    fn a_millypack_installs_assets_and_metadata() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = millypack(
            "demo.lua",
            "0.2.0",
            "milly.log('zip')",
            &[
                ("assets/logo.png", b"png"),
                ("assets/fonts/ui.ttf", b"font"),
                ("signature.minisig", b"signature"),
                ("checksums.toml", b"checksum"),
            ],
        );
        let entry = entry("demo.lua", "0.2.0", &bytes);
        entry
            .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap();

        let folder = vault.path().join(".milly/plugins/demo.lua");
        assert_eq!(
            std::fs::read(folder.join("assets/logo.png")).unwrap(),
            b"png"
        );
        assert_eq!(
            std::fs::read(folder.join("assets/fonts/ui.ttf")).unwrap(),
            b"font"
        );
        assert_eq!(
            std::fs::read(folder.join("signature.minisig")).unwrap(),
            b"signature"
        );
        assert_eq!(
            std::fs::read(folder.join("checksums.toml")).unwrap(),
            b"checksum"
        );
    }

    #[test]
    fn an_update_replaces_assets_and_the_cache_restores_the_old_pack() {
        let vault = tempfile::tempdir().unwrap();
        let cache_dir = tempfile::tempdir().unwrap();
        let cache = crate::plugin_cache::PackageCache::new(cache_dir.path());
        let first = millypack(
            "demo.lua",
            "0.1.0",
            "milly.log('one')",
            &[("assets/old.bin", b"old")],
        );
        let first_entry = entry("demo.lua", "0.1.0", &first);
        first_entry
            .install_bytes(vault.path(), &first, &CatalogTrust::default())
            .unwrap();
        cache
            .store(&lock_entry("demo.lua", "0.1.0", &first), &first, None)
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(10));

        let second = millypack(
            "demo.lua",
            "0.2.0",
            "milly.log('two')",
            &[("assets/new.bin", b"new")],
        );
        let second_entry = entry("demo.lua", "0.2.0", &second);
        second_entry
            .install_bytes(vault.path(), &second, &CatalogTrust::default())
            .unwrap();
        cache
            .store(&lock_entry("demo.lua", "0.2.0", &second), &second, None)
            .unwrap();
        let folder = vault.path().join(".milly/plugins/demo.lua");
        assert!(!folder.join("assets/old.bin").exists());
        assert!(folder.join("assets/new.bin").is_file());

        let cached = cache.previous("demo.lua", "0.2.0").expect("previous pack");
        assert_eq!(cached.version, "0.1.0");
        let bytes = std::fs::read(&cached.path).unwrap();
        assert_eq!(sha256(&bytes), cached.sha256);
        let old = CatalogEntry {
            id: "demo.lua".into(),
            name: "Demo".into(),
            version: cached.version.clone(),
            download: String::new(),
            sha256: cached.sha256.clone(),
            description: None,
            signature: cached.signature.clone(),
        };
        old.install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap();
        assert!(folder.join("assets/old.bin").is_file());
        assert!(!folder.join("assets/new.bin").exists());
    }

    #[test]
    fn an_incompatible_api_version_is_rejected_before_writing() {
        let vault = tempfile::tempdir().unwrap();
        let manifest = format!(
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = {}\nentry = \"main.lua\"\n",
            milly_api::API_VERSION + 1
        );
        let bytes = crate::plugin_package::test_archive(&[
            ("manifest.toml", manifest.as_bytes()),
            ("main.lua", b""),
        ]);
        let entry = entry("demo.lua", "0.1.0", &bytes);
        let error = entry
            .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap_err();
        assert!(error.contains("API"), "{error}");
        assert!(!vault.path().join(".milly/plugins/demo.lua").exists());
    }

    #[test]
    fn an_unsafe_archive_entry_is_rejected_without_writing() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = millypack("demo.lua", "0.1.0", "", &[("../escape.txt", b"escape")]);
        let entry = entry("demo.lua", "0.1.0", &bytes);
        let error = entry
            .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap_err();
        assert!(error.contains("unsafe path component"), "{error}");
        assert!(!vault.path().join(".milly/plugins/demo.lua").exists());
        assert!(!vault.path().join(".milly/escape.txt").exists());
    }

    #[test]
    fn minisign_signatures_are_checked() {
        // Sample key/signature from minisign-verify's README, over b"test".
        let key = "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3";
        let signature = "untrusted comment: signature from minisign secret key\nRWQf6LRCGA9i59SLOFxz6NxvASXDJeRtuZykwQepbDEGt87ig1BNpWaVWuNrm73YiIiJbq71Wi+dP9eKL8OC351vwIasSSbXxwA=\ntrusted comment: timestamp:1555779966\tfile:test\nQtKMXWyYcwdpZAlPF7tE2ENJkRd1ujvKjlj1m9RtHTBnZPa5WKU5uWRs5GoP5M/VqE81QFuMKI5k/SfNQUaOAA==";
        assert!(verify_signature(b"test", signature, key).is_ok());
        assert!(verify_signature(b"tost", signature, key).is_err());
    }

    #[test]
    fn catalog_parses_optional_theme_entries() {
        let catalog = Catalog::parse(
            r#"{
                "plugins": [],
                "themes": [{
                    "id": "minimal-light",
                    "name": "Minimal Light",
                    "description": "A light palette",
                    "mode": "light",
                    "download": "https://example.test/themes/minimal-light/theme.toml",
                    "preview": "https://example.test/themes/minimal-light/preview.png",
                    "license": "MIT"
                }]
            }"#,
        )
        .unwrap();
        assert_eq!(catalog.themes.len(), 1);
        assert_eq!(catalog.themes[0].id, "minimal-light");
        assert_eq!(catalog.themes[0].mode.as_deref(), Some("light"));
        assert_eq!(catalog.themes[0].license.as_deref(), Some("MIT"));

        let legacy = Catalog::parse(r#"{"plugins": []}"#).unwrap();
        assert!(legacy.plugins.is_empty());
        assert!(legacy.themes.is_empty());
        assert!(legacy.presets.is_empty());

        let with_preset = Catalog::parse(
            r#"{
                "plugins": [],
                "presets": [{
                    "id": "focus",
                    "name": "Focused writing",
                    "description": "A calm dark profile",
                    "download": "https://example.test/presets/focus/vault.toml"
                }]
            }"#,
        )
        .unwrap();
        assert_eq!(with_preset.presets.len(), 1);
        assert_eq!(with_preset.presets[0].id, "focus");
        assert_eq!(
            preview_path(Path::new("cache"), "minimal-light").unwrap(),
            Path::new("cache/minimal-light.png")
        );
        assert!(preview_path(Path::new("cache"), "../escape").is_err());
    }

    #[test]
    fn preset_profiles_are_parsed_and_accent_checked() {
        let profile = parse_preset_profile(
            "focus",
            "[appearance]\ntheme = \"dark\"\naccent = \"#587382\"\n\n[plugins]\nenabled = [\"milly.core\"]\n",
        )
        .unwrap();
        assert_eq!(profile.appearance.theme.as_deref(), Some("dark"));
        assert_eq!(profile.appearance.accent.as_deref(), Some("#587382"));
        assert_eq!(profile.plugins.enabled, vec!["milly.core"]);

        let error = parse_preset_profile("bad", "[appearance]\naccent = \"red\"\n").unwrap_err();
        assert!(error.contains("invalid accent color"), "{error}");

        let with_snippets = parse_preset_profile(
            "focus",
            "[appearance]\nsnippets = [\"focus\"]\n",
        )
        .unwrap();
        assert_eq!(with_snippets.appearance.snippets, ["focus"]);
        let error = parse_preset_profile(
            "bad",
            "[appearance]\nsnippets = [\"../escape\"]\n",
        )
        .unwrap_err();
        assert!(error.contains("invalid snippet name"), "{error}");
    }

    #[test]
    fn unsigned_packages_can_be_rejected() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = package("demo.lua", "0.1.0", "").into_bytes();
        let entry = entry("demo.lua", "0.1.0", &bytes);
        let trust = CatalogTrust {
            public_key: None,
            require_signature: true,
        };
        let error = entry
            .install_bytes(vault.path(), &bytes, &trust)
            .unwrap_err();
        assert!(error.contains("unsigned package"));
    }

    #[test]
    fn a_bad_hash_is_rejected() {
        let vault = tempfile::tempdir().unwrap();
        let bytes = package("demo.lua", "0.1.0", "").into_bytes();
        let mut entry = entry("demo.lua", "0.1.0", &bytes);
        entry.sha256 = "00".repeat(32);
        let error = entry
            .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
            .unwrap_err();
        assert!(error.contains("sha256 mismatch"));
        assert!(!vault.path().join(".milly/plugins/demo.lua").exists());
    }

    #[test]
    fn built_in_and_unsafe_ids_are_rejected() {
        let vault = tempfile::tempdir().unwrap();
        for id in ["milly.bases", "../escape", ".hidden"] {
            let bytes = package(id, "0.1.0", "").into_bytes();
            let entry = entry(id, "0.1.0", &bytes);
            assert!(
                entry
                    .install_bytes(vault.path(), &bytes, &CatalogTrust::default())
                    .is_err(),
                "{id}"
            );
        }
    }

    #[test]
    fn the_catalog_http_cache_round_trips_and_clears() {
        let data = tempfile::tempdir().unwrap();
        let root = cache_dir(data.path());
        let url = "https://plugins.example/catalog.json";
        let body = br#"{"plugins":[]}"#;
        assert_eq!(read_cache(&root, url).0, None);
        store_cache(
            &root,
            url,
            body,
            Some("\"v1\""),
            Some("Mon, 01 Jan 2026 00:00:00 GMT"),
        );
        let (cached, etag, modified) = read_cache(&root, url);
        assert_eq!(cached.as_deref(), Some(&body[..]));
        assert_eq!(etag.as_deref(), Some("\"v1\""));
        assert_eq!(modified.as_deref(), Some("Mon, 01 Jan 2026 00:00:00 GMT"));
        // Without any validator the body is not considered cacheable.
        store_cache(
            &root,
            "https://plugins.example/other.json",
            body,
            None,
            None,
        );
        assert_eq!(
            read_cache(&root, "https://plugins.example/other.json").0,
            None
        );
        clear_cache(data.path()).unwrap();
        assert_eq!(read_cache(&root, url).0, None);
    }

    #[test]
    fn the_builtin_catalog_key_verifies_a_signed_package() {
        // Signed with the Milly catalog signing key over b"milly-catalog-probe".
        let signature = "untrusted comment: signature from minisign secret key\nRUTeyk78i+U1e8Ps4uIV71wCsyUzIf5rTyrmUD29tEFLxFWySIV0j8vi5DiWtQ9/n7jfK/9fvE9C2QhMe37BNRhecQM8XAVqmwI=\ntrusted comment: timestamp:1797689060\tfile:milly-catalog-probe.txt\thashed\ngSMbgN46C1F8LqPFiV8pv9rfbqH9x2DkK71aYrfo0JKSx0TdLjhi64bXi6PG0bRU9F0lF10tPLJ4ujfnkpBiAg==";
        let key = aquilum_core::settings::models::PRODUCTION_TRUST_KEY;
        let probe = verify_signature(b"milly-catalog-probe", signature, key);
        assert!(probe.is_ok(), "probe error: {probe:?}");
        assert!(verify_signature(b"milly-catalog-prob3", signature, key).is_err());
        let default = aquilum_core::settings::models::PluginsSettings::default();
        assert_eq!(default.effective_trust_key(), key);
        let custom = aquilum_core::settings::models::PluginsSettings {
            trust_key: "RWQcustom".into(),
            ..default
        };
        assert_eq!(custom.effective_trust_key(), "RWQcustom");
    }

    #[test]
    fn a_cached_package_is_reused_only_when_its_hash_matches() {
        let data = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(data.path());
        let bytes = millypack("demo.lua", "0.2.0", "milly.log('hi')", &[]);
        let locked = lock_entry("demo.lua", "0.2.0", &bytes);
        cache.store(&locked, &bytes, None).unwrap();
        let mut entry = entry("demo.lua", "0.2.0", &bytes);
        assert_eq!(
            cached_package_bytes(&cache, &entry).as_deref(),
            Some(&bytes[..])
        );
        entry.sha256 = "00".repeat(32);
        assert!(
            cached_package_bytes(&cache, &entry).is_none(),
            "a different digest must be downloaded again"
        );
        entry.sha256 = sha256(&bytes);
        entry.version = "0.3.0".into();
        assert!(
            cached_package_bytes(&cache, &entry).is_none(),
            "another version is not reused"
        );
    }
}

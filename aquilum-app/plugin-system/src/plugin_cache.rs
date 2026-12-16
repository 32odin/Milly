//! App-level cache of downloaded plugin packages (ADR-0024).
//!
//! The vault stays the source of truth and only holds the active pack. The cache
//! keeps the current and one previous package per plugin so an update can be
//! rolled back without a network round-trip. Source metadata (server or GitHub)
//! travels with each cached version so rollback keeps provenance. It never
//! travels with the vault.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::plugin_lock::{PluginLockEntry, PluginSource};

const FOLDER: &str = "plugin-cache";
// Historical file name: this stores the raw package bytes (ZIP or legacy JSON).
const PACKAGE: &str = "package.json";
const META: &str = "meta.json";

/// Remove an app-level cache folder; a missing folder is already clear.
pub fn remove_dir(root: &Path) -> Result<(), String> {
    match fs::remove_dir_all(root) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("{}: {error}", root.display())),
    }
}

pub struct PackageCache {
    root: PathBuf,
}

#[derive(Clone, Debug)]
pub struct CachedPackage {
    pub version: String,
    pub path: PathBuf,
    pub sha256: String,
    pub signature: Option<String>,
    pub source: PluginSource,
    pub repo: Option<String>,
    pub tag: Option<String>,
    pub commit: Option<String>,
    modified: SystemTime,
}

#[derive(Deserialize, Serialize)]
struct Meta {
    sha256: String,
    #[serde(default)]
    signature: Option<String>,
    #[serde(default)]
    source: Option<PluginSource>,
    #[serde(default)]
    repo: Option<String>,
    #[serde(default)]
    tag: Option<String>,
    #[serde(default)]
    commit: Option<String>,
}

impl PackageCache {
    pub fn new(data_dir: &Path) -> Self {
        PackageCache { root: data_dir.join(FOLDER) }
    }

    /// Cache an already verified package. Keeps at most two versions per plugin.
    pub fn store(&self, entry: &PluginLockEntry, bytes: &[u8], signature: Option<&str>) -> Result<(), String> {
        let Some(sha256) = entry.sha256.as_deref() else {
            return Err(format!("cache entry {} {} has no sha256", entry.id, entry.version));
        };
        if !crate::plugin_package::safe_id(&entry.id) || !safe_version(&entry.version) {
            return Err(format!("unsafe cache entry: {} {}", entry.id, entry.version));
        }
        let folder = self.root.join(&entry.id).join(&entry.version);
        fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        write_atomic(&folder.join(PACKAGE), bytes)?;
        let meta = Meta {
            sha256: sha256.to_ascii_lowercase(),
            signature: signature.map(str::to_owned),
            source: Some(entry.source),
            repo: entry.repo.clone(),
            tag: entry.tag.clone(),
            commit: entry.commit.clone(),
        };
        let text = serde_json::to_string(&meta).map_err(|error| error.to_string())?;
        write_atomic(&folder.join(META), text.as_bytes())?;
        self.prune(&entry.id);
        Ok(())
    }

    /// Oldest cached version below the installed one (the rollback target).
    pub fn previous(&self, id: &str, installed: &str) -> Option<CachedPackage> {
        let entries = self.entries(id);
        let installed_at = entries.iter().find(|entry| entry.version == installed)?.modified;
        entries
            .into_iter()
            .find(|entry| entry.version != installed && entry.modified < installed_at)
    }

    pub fn entries(&self, id: &str) -> Vec<CachedPackage> {
        let Ok(versions) = fs::read_dir(self.root.join(id)) else { return Vec::new() };
        let mut found: Vec<CachedPackage> = versions
            .filter_map(Result::ok)
            .filter(|entry| entry.file_type().is_ok_and(|kind| kind.is_dir()))
            .filter_map(|entry| {
                let folder = entry.path();
                let version = entry.file_name().to_string_lossy().into_owned();
                let path = folder.join(PACKAGE);
                let modified = fs::metadata(&folder).ok()?.modified().ok()?;
                let meta: Meta = serde_json::from_slice(&fs::read(folder.join(META)).ok()?).ok()?;
                Some(CachedPackage {
                    version,
                    path,
                    sha256: meta.sha256,
                    signature: meta.signature,
                    source: meta.source.unwrap_or(PluginSource::Server),
                    repo: meta.repo,
                    tag: meta.tag,
                    commit: meta.commit,
                    modified,
                })
            })
            .collect();
        found.sort_by_key(|entry| std::cmp::Reverse(entry.modified));
        found
    }

    fn prune(&self, id: &str) {
        let mut entries = self.entries(id);
        entries.sort_by_key(|entry| std::cmp::Reverse(entry.modified));
        for entry in entries.into_iter().skip(2) {
            if let Some(folder) = entry.path.parent() {
                let _ = fs::remove_dir_all(folder);
            }
        }
    }

    pub fn count_size(&self) -> (usize, u64) {
        let mut count = 0;
        let mut bytes = 0;
        let Ok(ids) = fs::read_dir(&self.root) else { return (0, 0) };
        for id in ids.filter_map(Result::ok) {
            let Ok(versions) = fs::read_dir(id.path()) else { continue };
            for version in versions.filter_map(Result::ok) {
                let path = version.path().join(PACKAGE);
                if let Ok(meta) = fs::metadata(&path) {
                    count += 1;
                    bytes += meta.len();
                }
            }
        }
        (count, bytes)
    }

    pub fn clear(&self) -> Result<(), String> {
        remove_dir(&self.root)
    }
}

fn safe_version(version: &str) -> bool {
    !version.is_empty() && version != "." && version != ".." && !version.contains(['/', '\\'])
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let temp = path.with_file_name(format!(".{}.tmp", path.file_name().unwrap_or_default().to_string_lossy()));
    fs::write(&temp, bytes).map_err(|error| format!("{}: {error}", temp.display()))?;
    if path.exists() {
        fs::remove_file(path).map_err(|error| format!("{}: {error}", path.display()))?;
    }
    fs::rename(&temp, path).map_err(|error| format!("{}: {error}", path.display()))
}

pub fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, version: &str, sha256: &str) -> PluginLockEntry {
        PluginLockEntry {
            id: id.into(),
            version: version.into(),
            source: PluginSource::Server,
            sha256: Some(sha256.into()),
            repo: None,
            tag: None,
            commit: None,
        }
    }

    #[test]
    fn the_cache_keeps_two_versions_and_finds_the_previous_one() {
        let dir = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(dir.path());
        for (version, body) in [("1.0.0", "one"), ("1.1.0", "two"), ("1.2.0", "three")] {
            let sha = sha256(body.as_bytes());
            cache.store(&entry("demo.pack", version, &sha), body.as_bytes(), None).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        let entries = cache.entries("demo.pack");
        assert_eq!(entries.len(), 2, "two newest versions stay");
        assert_eq!(entries[0].version, "1.2.0");
        assert_eq!(entries[1].version, "1.1.0");
        assert_eq!(cache.previous("demo.pack", "1.2.0").map(|entry| entry.version), Some("1.1.0".to_owned()));
        assert!(cache.previous("demo.pack", "1.1.0").is_none(), "rollback only goes backwards");
        assert_eq!(cache.count_size().0, 2);
        cache.clear().unwrap();
        assert!(cache.entries("demo.pack").is_empty());
    }

    #[test]
    fn unsafe_ids_and_versions_stay_out_of_the_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(dir.path());
        assert!(cache.store(&entry("../escape", "1.0.0", "00"), b"x", None).is_err());
        assert!(cache.store(&entry("demo.pack", "../1.0.0", "00"), b"x", None).is_err());
    }

    #[test]
    fn github_source_metadata_survives_the_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache = PackageCache::new(dir.path());
        let body = b"package";
        let sha = sha256(body);
        let mut source = entry("demo.pack", "1.0.0", &sha);
        source.source = PluginSource::GitHub;
        source.repo = Some("owner/repo".into());
        source.tag = Some("v1.0.0".into());
        source.commit = Some("abc123".into());
        cache.store(&source, body, Some("signature")).unwrap();
        let cached = cache.entries("demo.pack").pop().unwrap();
        assert_eq!(cached.source, PluginSource::GitHub);
        assert_eq!(cached.repo.as_deref(), Some("owner/repo"));
        assert_eq!(cached.tag.as_deref(), Some("v1.0.0"));
        assert_eq!(cached.commit.as_deref(), Some("abc123"));
        assert_eq!(cached.signature.as_deref(), Some("signature"));
    }
}

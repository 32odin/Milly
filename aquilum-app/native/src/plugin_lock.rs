//! Per-vault plugin lock (ADR-0024).
//!
//! `<vault>/.milly/plugins.lock` pins the plugin set used by that vault, so a
//! base/view does not silently change when another device has a newer build.

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const FOLDER: &str = ".milly";
pub const FILE: &str = "plugins.lock";

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub enum PluginSource {
    #[serde(rename = "builtin", alias = "built-in")]
    BuiltIn,
    #[serde(rename = "vault")]
    Vault,
    #[serde(rename = "server")]
    Server,
    #[serde(rename = "github")]
    GitHub,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct PluginLockEntry {
    pub id: String,
    pub version: String,
    pub source: PluginSource,
    #[serde(default)]
    pub sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
pub struct PluginLock {
    #[serde(default)]
    pub plugin: Vec<PluginLockEntry>,
}

impl PluginLock {
    pub fn path(scope: &Path) -> PathBuf {
        scope.join(FOLDER).join(FILE)
    }

    pub fn is_path(path: &Path) -> bool {
        path.file_name().is_some_and(|name| name == FILE)
            && path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == FOLDER)
    }

    /// Load the lock. A missing file is an empty lock; a malformed file is
    /// reported and ignored so it cannot block opening the vault.
    pub fn load(scope: Option<&Path>) -> (Self, Option<String>) {
        let Some(scope) = scope else {
            return (Self::default(), None);
        };
        let path = Self::path(scope);
        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(lock) => (lock, None),
                Err(error) => (
                    Self::default(),
                    Some(format!("{}: {error}", path.display())),
                ),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => (Self::default(), None),
            Err(error) => (
                Self::default(),
                Some(format!("{}: {error}", path.display())),
            ),
        }
    }

    /// Insert or replace one pinned entry.
    pub fn upsert(&mut self, entry: PluginLockEntry) {
        match self.plugin.iter_mut().find(|known| known.id == entry.id) {
            Some(known) => *known = entry,
            None => self.plugin.push(entry),
        }
    }

    /// Write the lock atomically inside the vault.
    pub fn save(&self, scope: &Path) -> Result<(), String> {
        let path = Self::path(scope);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).map_err(|error| error.to_string())?;
        let temp = path.with_file_name(format!(".{FILE}.tmp"));
        fs::write(&temp, text).map_err(|error| format!("{}: {error}", temp.display()))?;
        if path.exists() {
            fs::remove_file(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        }
        fs::rename(&temp, &path).map_err(|error| format!("{}: {error}", path.display()))
    }

    /// Compare the lock with the active `(id, version)` pairs. Empty means the
    /// active set satisfies every pinned entry.
    pub fn drift(&self, active: &[(String, String)]) -> Vec<String> {
        let mut findings = Vec::new();
        for pinned in &self.plugin {
            match active.iter().find(|(id, _)| id == &pinned.id) {
                None => findings.push(format!(
                    "plugins.lock pins {} {}, but the plugin is not active",
                    pinned.id, pinned.version
                )),
                Some((_, version)) if version != &pinned.version => findings.push(format!(
                    "plugins.lock pins {} {}, active is {version}",
                    pinned.id, pinned.version
                )),
                Some(_) => {}
            }
        }
        findings
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lock(text: &str) -> PluginLock {
        toml::from_str(text).unwrap()
    }

    #[test]
    fn a_lock_records_source_version_and_hash() {
        let lock = lock(
            r#"
            [[plugin]]
            id = "milly.bases"
            version = "0.1.0"
            source = "builtin"

            [[plugin]]
            id = "milly.calendar"
            version = "0.2.1"
            source = "server"
            sha256 = "abc"
            "#,
        );
        assert_eq!(lock.plugin.len(), 2);
        assert_eq!(lock.plugin[0].source, PluginSource::BuiltIn);
        assert_eq!(lock.plugin[1].source, PluginSource::Server);
        assert_eq!(lock.plugin[1].sha256.as_deref(), Some("abc"));
    }

    #[test]
    fn drift_reports_missing_and_version_mismatch() {
        let lock = lock(
            r#"
            [[plugin]]
            id = "milly.bases"
            version = "0.1.0"
            source = "builtin"

            [[plugin]]
            id = "milly.calendar"
            version = "0.2.1"
            source = "server"
            "#,
        );
        let findings = lock.drift(&[("milly.bases".into(), "0.1.0".into())]);
        assert_eq!(findings.len(), 1);
        assert!(findings[0].contains("milly.calendar"));
        assert!(lock
            .drift(&[
                ("milly.bases".into(), "0.1.0".into()),
                ("milly.calendar".into(), "0.2.1".into()),
            ])
            .is_empty());
    }

    #[test]
    fn a_github_lock_records_repo_tag_and_commit() {
        let lock = lock(
            r#"
            [[plugin]]
            id = "demo.lua"
            version = "0.2.0"
            source = "github"
            sha256 = "abc"
            repo = "owner/repo"
            tag = "v0.2.0"
            commit = "0123456789abcdef"
            "#,
        );
        assert_eq!(lock.plugin[0].source, PluginSource::GitHub);
        assert_eq!(lock.plugin[0].repo.as_deref(), Some("owner/repo"));
        assert_eq!(lock.plugin[0].tag.as_deref(), Some("v0.2.0"));
        assert_eq!(
            lock.plugin[0].commit.as_deref(),
            Some("0123456789abcdef")
        );
        let text = toml::to_string_pretty(&lock).unwrap();
        assert!(text.contains("source = \"github\""));
        assert!(text.contains("repo = \"owner/repo\""));
    }

    #[test]
    fn only_the_lock_file_is_recognised() {
        assert!(PluginLock::is_path(Path::new("/vault/.milly/plugins.lock")));
        assert!(!PluginLock::is_path(Path::new("/vault/.milly/vault.toml")));
    }
}

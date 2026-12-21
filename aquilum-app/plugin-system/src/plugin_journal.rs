//! Local plugin permissions and launch journal.
//!
//! Stored as `plugin-journal.json` in the app data directory (never synced
//! with a vault), newest first, cap [`JOURNAL_LIMIT`], rewritten atomically.

use aquilum_core::state_file;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

pub const JOURNAL_FILE: &str = "plugin-journal.json";
pub const JOURNAL_LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PluginJournalEvent {
    Activated,
    Denied,
    Failed,
    Granted,
    Installed,
    Enabled,
    Disabled,
    SafeMode,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PluginJournalEntry {
    pub id: u64,
    pub plugin: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub source: String,
    pub event: PluginJournalEvent,
    #[serde(default)]
    pub permissions: Vec<String>,
    pub at_ms: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

pub struct PluginJournal {
    path: PathBuf,
    entries: Mutex<Vec<PluginJournalEntry>>,
}

impl PluginJournal {
    pub fn open(data_dir: &Path) -> Self {
        let path = data_dir.join(JOURNAL_FILE);
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut entries: Vec<PluginJournalEntry> = state_file::load(&path).unwrap_or_default();
        entries.truncate(JOURNAL_LIMIT);
        Self {
            path,
            entries: Mutex::new(entries),
        }
    }

    pub fn entries(&self) -> Vec<PluginJournalEntry> {
        self.lock().clone()
    }

    pub fn clear(&self) {
        let mut entries = self.lock();
        entries.clear();
        self.save(&entries);
    }

    pub fn record(
        &self,
        plugin: &str,
        version: &str,
        source: &str,
        event: PluginJournalEvent,
        permissions: &[&str],
        message: Option<&str>,
    ) -> PluginJournalEntry {
        let mut entries = self.lock();
        let next_id = entries
            .iter()
            .map(|entry| entry.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let entry = PluginJournalEntry {
            id: next_id,
            plugin: plugin.to_owned(),
            version: version.to_owned(),
            source: source.to_owned(),
            event,
            permissions: permissions.iter().map(|id| (*id).to_owned()).collect(),
            at_ms: now_ms(),
            message: message.map(str::to_owned),
        };
        entries.insert(0, entry.clone());
        entries.truncate(JOURNAL_LIMIT);
        self.save(&entries);
        entry
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Vec<PluginJournalEntry>> {
        self.entries
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    fn save(&self, entries: &[PluginJournalEntry]) {
        if let Err(error) = state_file::save(&self.path, &entries) {
            eprintln!("[aquilum:plugins] journal not saved: {error}");
        }
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|since| since.as_millis() as i64)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journal_survives_a_restart_and_keeps_newest_first() {
        let directory = tempfile::tempdir().unwrap();
        let journal = PluginJournal::open(directory.path());
        journal.record(
            "milly.bases",
            "0.1.0",
            "builtin",
            PluginJournalEvent::Activated,
            &["vault_read"],
            None,
        );
        let denied = journal.record(
            "demo.lua",
            "1.0.0",
            "vault",
            PluginJournalEvent::Denied,
            &["vault_write"],
            Some("permissions are not confirmed"),
        );
        assert_eq!(denied.id, 2);
        drop(journal);

        let reopened = PluginJournal::open(directory.path());
        let entries = reopened.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].plugin, "demo.lua");
        assert_eq!(entries[0].event, PluginJournalEvent::Denied);
        assert_eq!(
            entries[0].message.as_deref(),
            Some("permissions are not confirmed")
        );
        assert!(entries[0].at_ms > 0);
        assert_eq!(entries[1].event, PluginJournalEvent::Activated);
        reopened.clear();
        drop(reopened);
        assert!(PluginJournal::open(directory.path()).entries().is_empty());
    }

    #[test]
    fn the_journal_is_capped_without_reusing_ids() {
        let directory = tempfile::tempdir().unwrap();
        let journal = PluginJournal::open(directory.path());
        for _ in 0..(JOURNAL_LIMIT + 2) {
            journal.record(
                "demo.lua",
                "1.0.0",
                "vault",
                PluginJournalEvent::Activated,
                &[],
                None,
            );
        }
        let entries = journal.entries();
        assert_eq!(entries.len(), JOURNAL_LIMIT);
        assert_eq!(entries[0].id, (JOURNAL_LIMIT + 2) as u64);
        assert_eq!(entries.last().map(|entry| entry.id), Some(3));
    }
}

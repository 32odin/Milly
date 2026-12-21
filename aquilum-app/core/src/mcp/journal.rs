//! Local MCP action journal and confirmation requests.
//!
//! The journal lives in `mcp-journal.json` under the app data directory, holds
//! the most recent tool calls (newest first) and is rewritten atomically after
//! each change so it survives a restart. Dangerous tool calls create a pending
//! entry, emit `CoreEvent::McpConfirmation` and wait for the host to approve or
//! deny them; nothing is written to the vault while the call is pending.

use super::diff::McpFileDiff;
use crate::state_file;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const JOURNAL_LIMIT: usize = 200;
pub const CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(120);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum McpJournalStatus {
    Pending,
    Ok,
    Failed,
    Denied,
}

/// One recorded MCP action: which tool ran, where, which files it touched and
/// when, plus its confirmation/execution outcome.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpJournalEntry {
    pub id: u64,
    pub tool: String,
    pub context: String,
    #[serde(default)]
    pub files: Vec<String>,
    pub at_ms: i64,
    pub status: McpJournalStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// Snapshots for rolling back an applied action while files still match.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rollback: Vec<McpRollbackFile>,
}

impl McpJournalEntry {
    pub fn can_rollback(&self) -> bool {
        self.status == McpJournalStatus::Ok && !self.rollback.is_empty()
    }
}

/// Pre-action snapshot of one file for hash-checked journal rollback.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpRollbackFile {
    pub root: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub after_hash: Option<String>,
}

/// Host-facing request to approve or deny a dangerous MCP tool call.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpConfirmationRequest {
    pub id: u64,
    pub tool: String,
    pub context: String,
    pub files: Vec<String>,
    pub at_ms: i64,
    /// Proposed file diffs; empty for operations without a textual preview.
    #[serde(default)]
    pub changes: Vec<McpFileDiff>,
}

pub(crate) enum ConfirmationOutcome {
    Approved,
    ApprovedFragments(Vec<u64>),
    Denied,
    TimedOut,
    Unavailable,
}

struct JournalData {
    next_id: u64,
    entries: VecDeque<McpJournalEntry>,
}

pub(crate) struct McpJournal {
    path: PathBuf,
    data: Mutex<JournalData>,
}

impl McpJournal {
    pub fn open(data_dir: &Path) -> Self {
        let path = data_dir.join("mcp-journal.json");
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let mut entries: Vec<McpJournalEntry> = state_file::load(&path).unwrap_or_default();
        for entry in &mut entries {
            if entry.status == McpJournalStatus::Pending {
                entry.status = McpJournalStatus::Failed;
                entry.error = Some("действие прервано перезапуском Milly".to_owned());
            }
        }
        entries.truncate(JOURNAL_LIMIT);
        let next_id = entries
            .iter()
            .map(|entry| entry.id)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        Self {
            path,
            data: Mutex::new(JournalData {
                next_id,
                entries: entries.into(),
            }),
        }
    }

    pub fn entries(&self) -> Vec<McpJournalEntry> {
        self.lock().entries.iter().cloned().collect()
    }

    pub fn clear(&self) {
        let mut data = self.lock();
        data.entries.clear();
        data.next_id = 1;
        self.save(&data);
    }

    pub fn record(
        &self,
        tool: &str,
        context: &str,
        files: Vec<String>,
        status: McpJournalStatus,
        error: Option<String>,
    ) -> McpJournalEntry {
        let mut data = self.lock();
        let entry = McpJournalEntry {
            id: data.next_id,
            tool: tool.to_owned(),
            context: context.to_owned(),
            files: files,
            at_ms: milly_time::now_ms(),
            status,
            error,
            rollback: Vec::new(),
        };
        data.next_id = entry.id.saturating_add(1);
        data.entries.push_front(entry.clone());
        while data.entries.len() > JOURNAL_LIMIT {
            data.entries.pop_back();
        }
        self.save(&data);
        entry
    }

    pub fn finish(
        &self,
        id: u64,
        status: McpJournalStatus,
        files: Vec<String>,
        error: Option<String>,
    ) {
        let mut data = self.lock();
        let Some(entry) = data.entries.iter_mut().find(|entry| entry.id == id) else {
            return;
        };
        entry.status = status;
        entry.error = error;
        if !files.is_empty() {
            entry.files = files;
        }
        self.save(&data);
    }

    pub fn set_rollback(&self, id: u64, rollback: Vec<McpRollbackFile>) {
        let mut data = self.lock();
        if let Some(entry) = data.entries.iter_mut().find(|entry| entry.id == id) {
            entry.rollback = rollback;
            self.save(&data);
        }
    }

    pub fn rollback_files(&self, id: u64) -> Option<Vec<McpRollbackFile>> {
        let data = self.lock();
        data.entries
            .iter()
            .find(|entry| entry.id == id && entry.can_rollback())
            .map(|entry| entry.rollback.clone())
    }

    pub fn clear_rollback(&self, id: u64) {
        let mut data = self.lock();
        if let Some(entry) = data.entries.iter_mut().find(|entry| entry.id == id) {
            if !entry.rollback.is_empty() {
                entry.rollback.clear();
                self.save(&data);
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, JournalData> {
        self.data.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn save(&self, data: &JournalData) {
        let entries: Vec<&McpJournalEntry> = data.entries.iter().collect();
        if let Err(error) = state_file::save(&self.path, &entries) {
            eprintln!("[aquilum:mcp] журнал не сохранён: {error}");
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Decision {
    ApproveAll,
    ApproveFragments(Vec<u64>),
    Deny,
}

impl Decision {
    fn outcome(&self) -> ConfirmationOutcome {
        match self {
            Decision::ApproveAll => ConfirmationOutcome::Approved,
            Decision::ApproveFragments(accepted) => {
                ConfirmationOutcome::ApprovedFragments(accepted.clone())
            }
            Decision::Deny => ConfirmationOutcome::Denied,
        }
    }
}

struct PendingConfirmation {
    decision: Mutex<Option<Decision>>,
    changed: Condvar,
}

pub(crate) struct Confirmations {
    pending: Mutex<std::collections::HashMap<u64, Arc<PendingConfirmation>>>,
}

impl Confirmations {
    pub fn new() -> Self {
        Self {
            pending: Mutex::new(std::collections::HashMap::new()),
        }
    }

    pub fn wait(
        &self,
        request: McpConfirmationRequest,
        emit: impl FnOnce(McpConfirmationRequest),
    ) -> ConfirmationOutcome {
        let entry = Arc::new(PendingConfirmation {
            decision: Mutex::new(None),
            changed: Condvar::new(),
        });
        self.lock().insert(request.id, Arc::clone(&entry));
        emit(request.clone());
        let deadline = Instant::now() + CONFIRMATION_TIMEOUT;
        let outcome = loop {
            let decision = entry
                .decision
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            if let Some(decision) = decision.as_ref() {
                break decision.outcome();
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break ConfirmationOutcome::TimedOut;
            }
            let (decision, _) = entry
                .changed
                .wait_timeout(decision, remaining)
                .unwrap_or_else(|error| error.into_inner());
            if let Some(decision) = decision.as_ref() {
                break decision.outcome();
            }
        };
        self.lock().remove(&request.id);
        outcome
    }

    pub fn answer(&self, id: u64, approved: bool) -> bool {
        self.answer_decision(id, if approved { Decision::ApproveAll } else { Decision::Deny })
    }

    pub fn answer_fragments(&self, id: u64, accepted: Vec<u64>) -> bool {
        self.answer_decision(id, Decision::ApproveFragments(accepted))
    }

    fn answer_decision(&self, id: u64, chosen: Decision) -> bool {
        let Some(entry) = self.lock().get(&id).cloned() else {
            return false;
        };
        let mut decision = entry
            .decision
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        if decision.is_some() {
            return false;
        }
        *decision = Some(chosen);
        entry.changed.notify_all();
        true
    }

    pub fn cancel_all(&self) {
        let pending: Vec<Arc<PendingConfirmation>> = self.lock().values().cloned().collect();
        for entry in pending {
            let mut decision = entry
                .decision
                .lock()
                .unwrap_or_else(|error| error.into_inner());
            if decision.is_none() {
                *decision = Some(Decision::Deny);
            }
            entry.changed.notify_all();
        }
    }

    fn lock(
        &self,
    ) -> std::sync::MutexGuard<'_, std::collections::HashMap<u64, Arc<PendingConfirmation>>> {
        self.pending
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journal_survives_a_restart_and_interrupted_pending_entries_are_marked_failed() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        let pending = journal.record(
            "create_note",
            "D:/vault",
            vec!["Новая.md".to_owned()],
            McpJournalStatus::Pending,
            None,
        );
        assert_eq!(pending.id, 1);
        journal.finish(
            pending.id,
            McpJournalStatus::Ok,
            vec!["Новая.md".to_owned()],
            None,
        );
        let second = journal.record(
            "delete_note",
            "D:/vault",
            vec!["Старая.md".to_owned()],
            McpJournalStatus::Pending,
            None,
        );
        assert_eq!(second.id, 2);
        drop(journal);

        let reopened = McpJournal::open(directory.path());
        let entries = reopened.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, 2);
        assert_eq!(entries[0].tool, "delete_note");
        assert_eq!(
            entries[0].status,
            McpJournalStatus::Failed,
            "pending entry from a crashed run is not left waiting"
        );
        assert_eq!(entries[1].status, McpJournalStatus::Ok);
        assert_eq!(entries[1].files, ["Новая.md"]);
        let third = reopened.record(
            "update_note",
            "D:/vault",
            vec![],
            McpJournalStatus::Ok,
            None,
        );
        assert_eq!(third.id, 3, "ids continue after the persisted entries");

        reopened.clear();
        drop(reopened);
        assert!(McpJournal::open(directory.path()).entries().is_empty());
    }

    #[test]
    fn the_journal_is_capped_without_reusing_ids() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        for _ in 0..(JOURNAL_LIMIT + 5) {
            journal.record("list_notes", "vault", vec![], McpJournalStatus::Ok, None);
        }
        let entries = journal.entries();
        assert_eq!(entries.len(), JOURNAL_LIMIT);
        assert_eq!(
            entries.first().map(|entry| entry.id),
            Some((JOURNAL_LIMIT + 5) as u64)
        );
        assert_eq!(entries.last().map(|entry| entry.id), Some(6));
    }
}

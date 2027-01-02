//! Local MCP action journal and confirmation requests.
//!
//! The journal lives in `mcp-journal.sqlite3` under the app data directory.
//! SQLite transactions give every process a stable auto-incremented id and keep
//! concurrent GUI/CLI instances from overwriting each other's entries. A
//! per-instance owner lock lets another process distinguish a live pending
//! confirmation from an interrupted action left by a crashed run.

use super::diff::McpFileDiff;
use crate::state_file;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

pub const JOURNAL_LIMIT: usize = 200;
pub const CONFIRMATION_TIMEOUT: Duration = Duration::from_secs(120);
pub const JOURNAL_FILE: &str = "mcp-journal.sqlite3";
const LEGACY_FILE: &str = "mcp-journal.json";
const OWNER_PREFIX: &str = "mcp-journal-owner-";
const BUSY_TIMEOUT: Duration = Duration::from_secs(5);
const ROLLBACK_TTL_MS: i64 = 7 * 24 * 60 * 60 * 1000;
const ROLLBACK_MAX_BYTES: usize = 8 * 1024 * 1024;
const ROLLBACK_TOTAL_BYTES: i64 = 16 * 1024 * 1024;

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
    /// What the call changes besides the files, by argument name: the new
    /// title, the destination, the number of files removed for good.
    #[serde(default)]
    pub details: Vec<(String, String)>,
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

struct JournalDb {
    connection: Option<Connection>,
    error: Option<String>,
}

struct OwnerLease {
    id: String,
    path: PathBuf,
    file: Mutex<Option<File>>,
}

impl OwnerLease {
    fn release(&self) {
        let mut file = self.file.lock().unwrap_or_else(|error| error.into_inner());
        file.take();
        drop(file);
        if !self.path.as_os_str().is_empty() {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

impl Drop for OwnerLease {
    fn drop(&mut self) {
        self.release();
    }
}

pub(crate) struct McpJournal {
    data_dir: PathBuf,
    path: PathBuf,
    owner: OwnerLease,
    db: Mutex<JournalDb>,
}

fn status_text(status: McpJournalStatus) -> &'static str {
    match status {
        McpJournalStatus::Pending => "pending",
        McpJournalStatus::Ok => "ok",
        McpJournalStatus::Failed => "failed",
        McpJournalStatus::Denied => "denied",
    }
}

fn parse_status(text: &str) -> McpJournalStatus {
    match text {
        "pending" => McpJournalStatus::Pending,
        "ok" => McpJournalStatus::Ok,
        "denied" => McpJournalStatus::Denied,
        _ => McpJournalStatus::Failed,
    }
}

fn owner_path(data_dir: &Path, owner: &str) -> PathBuf {
    data_dir.join(format!("{OWNER_PREFIX}{owner}.lock"))
}

fn acquire_owner(data_dir: &Path) -> Result<OwnerLease, String> {
    let id = uuid::Uuid::new_v4().to_string();
    let path = owner_path(data_dir, &id);
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .open(&path)
        .map_err(|error| format!("MCP journal owner lock {}: {error}", path.display()))?;
    file.try_lock()
        .map_err(|error| format!("MCP journal owner lock {}: {error}", path.display()))?;
    Ok(OwnerLease {
        id,
        path,
        file: Mutex::new(Some(file)),
    })
}

fn owner_lock_held(data_dir: &Path, owner: &str) -> bool {
    let path = owner_path(data_dir, owner);
    let Ok(file) = OpenOptions::new().read(true).write(true).open(&path) else {
        return false;
    };
    match file.try_lock() {
        Err(TryLockError::WouldBlock) => true,
        Ok(()) => {
            drop(file);
            let _ = std::fs::remove_file(path);
            false
        }
        Err(TryLockError::Error(_)) => false,
    }
}

fn db_error(path: &Path, error: impl std::fmt::Display) -> String {
    format!("MCP journal {}: {error}", path.display())
}

fn open_database(path: &Path) -> Result<Connection, String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("MCP journal folder {}: {error}", parent.display()))?;
    }
    let connection = crate::sqlite::open(path).map_err(|error| db_error(path, error))?;
    connection
        .busy_timeout(BUSY_TIMEOUT)
        .map_err(|error| db_error(path, error))?;
    connection
        .execute_batch(
            "CREATE TABLE IF NOT EXISTS journal (
                 id INTEGER PRIMARY KEY AUTOINCREMENT,
                 tool TEXT NOT NULL,
                 context TEXT NOT NULL,
                 files TEXT NOT NULL,
                 at_ms INTEGER NOT NULL,
                 status TEXT NOT NULL,
                 error TEXT,
                 rollback TEXT NOT NULL DEFAULT '[]',
                 owner TEXT
             );",
        )
        .map_err(|error| db_error(path, error))?;
    Ok(connection)
}

impl JournalDb {
    fn connection(&mut self, path: &Path) -> Result<&mut Connection, String> {
        if let Some(error) = &self.error {
            return Err(error.clone());
        }
        self.connection
            .as_mut()
            .ok_or_else(|| db_error(path, "connection is not available"))
    }
}

impl McpJournal {
    pub fn open(data_dir: &Path) -> Self {
        let path = data_dir.join(JOURNAL_FILE);
        let mut errors = Vec::new();
        let owner = match acquire_owner(data_dir) {
            Ok(owner) => owner,
            Err(error) => {
                errors.push(error);
                OwnerLease {
                    id: uuid::Uuid::new_v4().to_string(),
                    path: PathBuf::new(),
                    file: Mutex::new(None),
                }
            }
        };
        let connection = match open_database(&path) {
            Ok(connection) => Some(connection),
            Err(error) => {
                errors.push(error);
                None
            }
        };
        let journal = Self {
            data_dir: data_dir.to_path_buf(),
            path,
            owner,
            db: Mutex::new(JournalDb {
                connection,
                error: (!errors.is_empty()).then(|| errors.join("; ")),
            }),
        };
        let ready = {
            let guard = journal.db.lock().unwrap_or_else(|error| error.into_inner());
            guard.error.is_none()
        };
        if ready {
            if let Err(error) = journal.mark_stale_pending() {
                journal.db.lock().unwrap_or_else(|error| error.into_inner()).error = Some(error);
            } else if let Err(error) = journal.migrate_legacy() {
                journal.db.lock().unwrap_or_else(|error| error.into_inner()).error = Some(error);
            } else if let Err(error) = journal.expire_rollbacks() {
                journal.db.lock().unwrap_or_else(|error| error.into_inner()).error = Some(error);
            }
        }
        journal
    }

    fn mark_stale_pending(&self) -> Result<(), String> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        let pending = {
            let mut statement = connection
                .prepare("SELECT id, owner FROM journal WHERE status = 'pending'")
                .map_err(|error| db_error(&self.path, error))?;
            let rows = statement
                .query_map([], |row| {
                    Ok((row.get::<_, i64>(0)?, row.get::<_, Option<String>>(1)?))
                })
                .map_err(|error| db_error(&self.path, error))?;
            let pending = rows
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| db_error(&self.path, error))?;
            pending
        };
        for (id, owner) in pending {
            let alive = owner
                .as_deref()
                .is_some_and(|owner| owner_lock_held(&self.data_dir, owner));
            if !alive {
                connection
                    .execute(
                        "UPDATE journal SET status = 'failed', error = ?1, owner = NULL WHERE id = ?2 AND status = 'pending'",
                        params!["действие прервано перезапуском Milly", id],
                    )
                    .map_err(|error| db_error(&self.path, error))?;
            }
        }
        Ok(())
    }

    fn migrate_legacy(&self) -> Result<(), String> {
        let legacy = self.data_dir.join(LEGACY_FILE);
        if !legacy.is_file() {
            return Ok(());
        }
        let Some(entries) = state_file::load::<Vec<McpJournalEntry>>(&legacy) else {
            return Ok(());
        };
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        let count: i64 = connection
            .query_row("SELECT COUNT(*) FROM journal", [], |row| row.get(0))
            .map_err(|error| db_error(&self.path, error))?;
        if count == 0 {
            let transaction = connection
                .transaction()
                .map_err(|error| db_error(&self.path, error))?;
            for entry in entries.into_iter().take(JOURNAL_LIMIT) {
                let files = serde_json::to_string(&entry.files).map_err(|error| error.to_string())?;
                let rollback =
                    serde_json::to_string(&entry.rollback).map_err(|error| error.to_string())?;
                transaction
                    .execute(
                        "INSERT OR IGNORE INTO journal (id, tool, context, files, at_ms, status, error, rollback, owner) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, NULL)",
                        params![
                            entry.id as i64,
                            entry.tool,
                            entry.context,
                            files,
                            entry.at_ms,
                            status_text(entry.status),
                            entry.error,
                            rollback
                        ],
                    )
                    .map_err(|error| db_error(&self.path, error))?;
                if entry.status == McpJournalStatus::Pending {
                    transaction
                        .execute(
                            "UPDATE journal SET status = 'failed', error = ?1 WHERE id = ?2 AND status = 'pending'",
                            params!["действие прервано перезапуском Milly", entry.id as i64],
                        )
                        .map_err(|error| db_error(&self.path, error))?;
                }
            }
            transaction
                .commit()
                .map_err(|error| db_error(&self.path, error))?;
        }
        drop(guard);
        let _ = std::fs::remove_file(legacy);
        Ok(())
    }

    fn expire_rollbacks(&self) -> Result<(), String> {
        let cutoff = milly_time::now_ms().saturating_sub(ROLLBACK_TTL_MS);
        self.with_connection(|connection| {
            connection
                .execute(
                    "UPDATE journal SET rollback = '[]' WHERE rollback != '[]' AND at_ms < ?1",
                    params![cutoff],
                )
                .map_err(|error| db_error(&self.path, error))?;
            Ok(())
        })
    }

    pub fn close(&self) {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        guard.connection.take();
        drop(guard);
        self.owner.release();
    }

    pub fn entries(&self) -> Vec<McpJournalEntry> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let Ok(connection) = guard.connection(&self.path) else {
            return Vec::new();
        };
        let Ok(mut statement) = connection.prepare(
            "SELECT id, tool, context, files, at_ms, status, error, rollback FROM journal ORDER BY id DESC LIMIT ?1",
        ) else {
            return Vec::new();
        };
        let rows = statement.query_map(params![JOURNAL_LIMIT as i64], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, i64>(4)?,
                row.get::<_, String>(5)?,
                row.get::<_, Option<String>>(6)?,
                row.get::<_, String>(7)?,
            ))
        });
        let Ok(rows) = rows else {
            return Vec::new();
        };
        rows.flatten()
            .map(
                |(id, tool, context, files, at_ms, status, error, rollback)| McpJournalEntry {
                    id: id as u64,
                    tool,
                    context,
                    files: serde_json::from_str(&files).unwrap_or_default(),
                    at_ms,
                    status: parse_status(&status),
                    error,
                    rollback: serde_json::from_str(&rollback).unwrap_or_default(),
                },
            )
            .collect()
    }

    pub fn clear(&self) {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let result = (|| -> Result<(), String> {
            let connection = guard.connection(&self.path)?;
            connection
                .execute_batch("DELETE FROM journal; DELETE FROM sqlite_sequence WHERE name = 'journal';")
                .map_err(|error| db_error(&self.path, error))
        })();
        if let Err(error) = result {
            eprintln!("[aquilum:mcp] {error}");
        }
    }

    fn with_connection<T>(
        &self,
        work: impl FnOnce(&mut Connection) -> Result<T, String>,
    ) -> Result<T, String> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        work(connection)
    }

    pub fn record(
        &self,
        tool: &str,
        context: &str,
        files: Vec<String>,
        status: McpJournalStatus,
        error: Option<String>,
    ) -> Result<McpJournalEntry, String> {
        let at_ms = milly_time::now_ms();
        let files_json = serde_json::to_string(&files).map_err(|error| error.to_string())?;
        let entry_error = error.clone();
        let id = self.with_connection(|connection| {
            let transaction = connection
                .transaction()
                .map_err(|error| db_error(&self.path, error))?;
            transaction
                .execute(
                    "INSERT INTO journal (tool, context, files, at_ms, status, error, rollback, owner) VALUES (?1, ?2, ?3, ?4, ?5, ?6, '[]', ?7)",
                    params![
                        tool,
                        context,
                        files_json,
                        at_ms,
                        status_text(status),
                        error,
                        self.owner.id
                    ],
                )
                .map_err(|error| db_error(&self.path, error))?;
            let id = transaction.last_insert_rowid() as u64;
            transaction
                .execute(
                    "DELETE FROM journal WHERE id NOT IN (SELECT id FROM journal ORDER BY id DESC LIMIT ?1)",
                    params![JOURNAL_LIMIT as i64],
                )
                .map_err(|error| db_error(&self.path, error))?;
            transaction
                .commit()
                .map_err(|error| db_error(&self.path, error))?;
            Ok(id)
        })?;
        Ok(McpJournalEntry {
            id,
            tool: tool.to_owned(),
            context: context.to_owned(),
            files,
            at_ms,
            status,
            error: entry_error,
            rollback: Vec::new(),
        })
    }

    pub fn finish(
        &self,
        id: u64,
        status: McpJournalStatus,
        files: Vec<String>,
        error: Option<String>,
    ) -> Result<(), String> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        if files.is_empty() {
            connection
                .execute(
                    "UPDATE journal SET status = ?1, error = ?2, owner = NULL WHERE id = ?3",
                    params![status_text(status), error, id as i64],
                )
                .map_err(|error| db_error(&self.path, error))?;
        } else {
            let files = serde_json::to_string(&files).map_err(|error| error.to_string())?;
            connection
                .execute(
                    "UPDATE journal SET status = ?1, error = ?2, files = ?3, owner = NULL WHERE id = ?4",
                    params![status_text(status), error, files, id as i64],
                )
                .map_err(|error| db_error(&self.path, error))?;
        }
        Ok(())
    }

    pub fn set_rollback(&self, id: u64, rollback: Vec<McpRollbackFile>) -> Result<(), String> {
        let mut serialized = serde_json::to_string(&rollback).map_err(|error| error.to_string())?;
        if serialized.len() > ROLLBACK_MAX_BYTES {
            eprintln!(
                "[aquilum:mcp] rollback for journal entry {id} exceeds {} bytes and was omitted",
                ROLLBACK_MAX_BYTES
            );
            serialized = "[]".to_owned();
        }
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        connection
            .execute(
                "UPDATE journal SET rollback = ?1 WHERE id = ?2",
                params![serialized, id as i64],
            )
            .map_err(|error| db_error(&self.path, error))?;
        let stale = {
            let mut statement = connection
                .prepare(
                    "SELECT id, length(rollback) FROM journal WHERE rollback != '[]' ORDER BY id DESC",
                )
                .map_err(|error| db_error(&self.path, error))?;
            let mut rows = statement
                .query([])
                .map_err(|error| db_error(&self.path, error))?;
            let mut total = 0i64;
            let mut stale = Vec::new();
            while let Some(row) = rows.next().map_err(|error| db_error(&self.path, error))? {
                let entry_id: i64 = row.get(0).map_err(|error| db_error(&self.path, error))?;
                let length: i64 = row.get(1).map_err(|error| db_error(&self.path, error))?;
                total = total.saturating_add(length);
                if total > ROLLBACK_TOTAL_BYTES {
                    stale.push(entry_id);
                }
            }
            stale
        };
        for entry_id in stale {
            connection
                .execute(
                    "UPDATE journal SET rollback = '[]' WHERE id = ?1",
                    params![entry_id],
                )
                .map_err(|error| db_error(&self.path, error))?;
        }
        Ok(())
    }

    pub fn rollback_files(&self, id: u64) -> Result<Option<Vec<McpRollbackFile>>, String> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        let row = connection
            .query_row(
                "SELECT status, rollback FROM journal WHERE id = ?1",
                params![id as i64],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            )
            .optional()
            .map_err(|error| db_error(&self.path, error))?;
        let Some((status, rollback)) = row else {
            return Ok(None);
        };
        if parse_status(&status) != McpJournalStatus::Ok {
            return Ok(None);
        }
        let files: Vec<McpRollbackFile> = serde_json::from_str(&rollback).unwrap_or_default();
        Ok((!files.is_empty()).then_some(files))
    }

    pub fn clear_rollback(&self, id: u64) -> Result<(), String> {
        let mut guard = self.db.lock().unwrap_or_else(|error| error.into_inner());
        let connection = guard.connection(&self.path)?;
        connection
            .execute(
                "UPDATE journal SET rollback = '[]' WHERE id = ?1",
                params![id as i64],
            )
            .map_err(|error| db_error(&self.path, error))?;
        Ok(())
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
        let pending = journal
            .record(
                "create_note",
                "D:/vault",
                vec!["Новая.md".to_owned()],
                McpJournalStatus::Pending,
                None,
            )
            .unwrap();
        assert_eq!(pending.id, 1);
        journal
            .finish(
                pending.id,
                McpJournalStatus::Ok,
                vec!["Новая.md".to_owned()],
                None,
            )
            .unwrap();
        let second = journal
            .record(
                "delete_note",
                "D:/vault",
                vec!["Старая.md".to_owned()],
                McpJournalStatus::Pending,
                None,
            )
            .unwrap();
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
        let third = reopened
            .record("update_note", "D:/vault", vec![], McpJournalStatus::Ok, None)
            .unwrap();
        assert_eq!(third.id, 3, "ids continue after the persisted entries");

        reopened.clear();
        drop(reopened);
        assert!(McpJournal::open(directory.path()).entries().is_empty());
    }

    #[test]
    fn two_live_journals_share_ids_and_do_not_fail_each_others_pending_actions() {
        let directory = tempfile::tempdir().unwrap();
        let first = McpJournal::open(directory.path());
        let pending = first
            .record(
                "update_note",
                "vault",
                vec!["A.md".to_owned()],
                McpJournalStatus::Pending,
                None,
            )
            .unwrap();
        let second = McpJournal::open(directory.path());
        assert_eq!(
            second.entries()[0].status,
            McpJournalStatus::Pending,
            "a live process keeps its pending confirmation"
        );
        let other = second
            .record("list_notes", "vault", vec![], McpJournalStatus::Ok, None)
            .unwrap();
        assert_eq!(other.id, 2, "ids are allocated by the database");
        assert_eq!(second.entries().len(), 2);
        second
            .finish(pending.id, McpJournalStatus::Ok, vec!["A.md".to_owned()], None)
            .unwrap();
        assert_eq!(first.entries()[1].status, McpJournalStatus::Ok);
        drop(first);
        drop(second);

        let recovered = McpJournal::open(directory.path());
        assert_eq!(recovered.entries().len(), 2);
    }

    #[test]
    fn a_damaged_journal_reports_write_failures() {
        let directory = tempfile::tempdir().unwrap();
        std::fs::write(directory.path().join(JOURNAL_FILE), "not a database").unwrap();
        let journal = McpJournal::open(directory.path());
        let error = journal
            .record("update_note", "vault", vec![], McpJournalStatus::Pending, None)
            .unwrap_err();
        assert!(error.contains("MCP journal"), "{error}");
        assert!(journal.entries().is_empty());
    }

    #[test]
    fn the_journal_is_capped_without_reusing_ids() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        for _ in 0..(JOURNAL_LIMIT + 5) {
            journal
                .record("list_notes", "vault", vec![], McpJournalStatus::Ok, None)
                .unwrap();
        }
        let entries = journal.entries();
        assert_eq!(entries.len(), JOURNAL_LIMIT);
        assert_eq!(
            entries.first().map(|entry| entry.id),
            Some((JOURNAL_LIMIT + 5) as u64)
        );
        assert_eq!(entries.last().map(|entry| entry.id), Some(6));
    }

    #[test]
    fn oversized_rollback_snapshots_are_not_persisted() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        let entry = journal
            .record("update_note", "vault", vec![], McpJournalStatus::Ok, None)
            .unwrap();
        journal
            .set_rollback(
                entry.id,
                vec![McpRollbackFile {
                    root: "vault".to_owned(),
                    path: "note.md".to_owned(),
                    before: Some("x".repeat(ROLLBACK_MAX_BYTES + 1)),
                    after_hash: None,
                }],
            )
            .unwrap();
        assert!(journal.rollback_files(entry.id).unwrap().is_none());
    }

    #[test]
    fn rollback_snapshots_are_bounded_in_total_size() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        let snapshot = |size: usize| {
            vec![McpRollbackFile {
                root: "vault".to_owned(),
                path: "note.md".to_owned(),
                before: Some("x".repeat(size)),
                after_hash: None,
            }]
        };
        let mut ids = Vec::new();
        for _ in 0..3 {
            let entry = journal
                .record("update_note", "vault", vec![], McpJournalStatus::Ok, None)
                .unwrap();
            journal
                .set_rollback(entry.id, snapshot(6 * 1024 * 1024))
                .unwrap();
            ids.push(entry.id);
        }
        assert!(journal.rollback_files(ids[0]).unwrap().is_none());
        assert!(journal.rollback_files(ids[1]).unwrap().is_some());
        assert!(journal.rollback_files(ids[2]).unwrap().is_some());
    }

    #[test]
    fn rollback_snapshots_expire_after_the_retention_period() {
        let directory = tempfile::tempdir().unwrap();
        let journal = McpJournal::open(directory.path());
        let entry = journal
            .record("update_note", "vault", vec![], McpJournalStatus::Ok, None)
            .unwrap();
        journal
            .set_rollback(
                entry.id,
                vec![McpRollbackFile {
                    root: "vault".to_owned(),
                    path: "note.md".to_owned(),
                    before: Some("before".to_owned()),
                    after_hash: None,
                }],
            )
            .unwrap();
        journal
            .with_connection(|connection| {
                connection
                    .execute(
                        "UPDATE journal SET at_ms = ?1 WHERE id = ?2",
                        params![milly_time::now_ms() - ROLLBACK_TTL_MS - 1, entry.id as i64],
                    )
                    .map_err(|error| db_error(&journal.path, error))?;
                Ok(())
            })
            .unwrap();
        journal.expire_rollbacks().unwrap();
        assert!(journal.rollback_files(entry.id).unwrap().is_none());
    }

    #[test]
    fn legacy_json_journal_is_migrated_once() {
        let directory = tempfile::tempdir().unwrap();
        let legacy = vec![McpJournalEntry {
            id: 7,
            tool: "create_note".to_owned(),
            context: "vault".to_owned(),
            files: vec!["A.md".to_owned()],
            at_ms: 10,
            status: McpJournalStatus::Ok,
            error: None,
            rollback: Vec::new(),
        }];
        state_file::save(&directory.path().join(LEGACY_FILE), &legacy).unwrap();
        let journal = McpJournal::open(directory.path());
        assert_eq!(journal.entries(), legacy);
        assert!(!directory.path().join(LEGACY_FILE).exists());
        assert_eq!(
            journal
                .record("list_notes", "vault", vec![], McpJournalStatus::Ok, None)
                .unwrap()
                .id,
            8
        );
    }
}

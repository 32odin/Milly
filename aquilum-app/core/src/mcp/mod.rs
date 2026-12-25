pub mod active;
pub mod bridge;
mod diff;
mod journal;
mod profile;
mod protocol;
mod server;
mod stdio;
#[cfg(test)]
mod tests;
mod tools;
mod vault;

pub use diff::{McpDiffFragment, McpFileChangeKind, McpFileDiff};
pub use journal::{
    McpConfirmationRequest, McpJournalEntry, McpJournalStatus, McpRollbackFile,
    CONFIRMATION_TIMEOUT, JOURNAL_LIMIT,
};
pub use stdio::run_stdio_bridge;
pub use tools::{call as invoke, call_confirmed as invoke_confirmed, definitions as tool_definitions};

use crate::app_core::{Core, CoreEvent};
use crate::settings::models::McpSettings;
use journal::{ConfirmationOutcome, Confirmations, McpJournal};
use serde::Serialize;
use server::RunningServer;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct McpStatus {
    pub running: bool,
    pub port: u16,
    pub executable: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Default)]
struct ServerState {
    running: Option<RunningServer>,
    port: u16,
    token: String,
    error: Option<String>,
}

impl ServerState {
    fn status(&self) -> McpStatus {
        McpStatus {
            running: self.running.is_some(),
            port: self.port,
            executable: std::env::var_os("APPIMAGE")
                .map(std::path::PathBuf::from)
                .or_else(|| std::env::current_exe().ok())
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_default(),
            error: self.error.clone(),
        }
    }
}

pub struct McpServer {
    state: Mutex<ServerState>,
    journal: McpJournal,
    confirmations: Confirmations,
}

impl McpServer {
    pub fn new(app_data_dir: &Path) -> Self {
        Self {
            state: Mutex::new(ServerState::default()),
            journal: McpJournal::open(app_data_dir),
            confirmations: Confirmations::new(),
        }
    }

    pub fn apply(&self, core: &Arc<Core>, settings: &McpSettings) -> McpStatus {
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        let token = settings.token.trim().to_owned();
        let wanted = settings.enabled && !token.is_empty();
        let reconfigured = state.port != settings.port || state.token != token;

        if state.running.is_some() && (!wanted || reconfigured) {
            self.confirmations.cancel_all();
            if let Some(running) = state.running.take() {
                running.stop();
            }
        }

        state.port = settings.port;
        state.token = token.clone();
        state.error = None;

        if !wanted {
            if settings.enabled {
                state.error = Some("Не задан токен доступа".to_owned());
            }
            return state.status();
        }

        if state.running.is_none() {
            let weak = Arc::downgrade(core);
            let caller: server::SharedToolCaller = Arc::new(move |name: &str, arguments: &serde_json::Value| {
                let core = weak.upgrade().ok_or_else(|| "Приложение завершается".to_owned())?;
                tools::call(&core, name, arguments)
            });
            match RunningServer::start(settings.port, token, caller) {
                Ok(running) => {
                    state.port = running.port();
                    state.running = Some(running);
                }
                Err(error) => {
                    state.error = Some(format!("Порт {} недоступен: {error}", settings.port))
                }
            }
        }
        state.status()
    }

    pub fn status(&self) -> McpStatus {
        self.state
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .status()
    }

    /// Recent MCP actions, newest first.
    pub fn journal(&self) -> Vec<McpJournalEntry> {
        self.journal.entries()
    }

    pub fn clear_journal(&self) {
        self.journal.clear();
    }

    /// Approve or deny a pending dangerous tool call. Returns false when the
    /// request already timed out, was answered, or was cancelled.
    pub fn answer_confirmation(&self, id: u64, approved: bool) -> bool {
        self.confirmations.answer(id, approved)
    }

    /// Approve only the listed diff fragments of a pending call; returning
    /// false when the request already got an answer.
    pub fn answer_confirmation_fragments(&self, id: u64, accepted: Vec<u64>) -> bool {
        self.confirmations.answer_fragments(id, accepted)
    }

    pub(crate) fn record_journal(
        &self,
        tool: &str,
        context: &str,
        files: Vec<String>,
        status: McpJournalStatus,
        error: Option<String>,
    ) -> (u64, i64) {
        let entry = self.journal.record(tool, context, files, status, error);
        (entry.id, entry.at_ms)
    }

    pub(crate) fn finish_journal(
        &self,
        id: u64,
        status: McpJournalStatus,
        files: Vec<String>,
        error: Option<String>,
    ) {
        self.journal.finish(id, status, files, error);
    }

    pub(crate) fn set_journal_rollback(&self, id: u64, rollback: Vec<McpRollbackFile>) {
        self.journal.set_rollback(id, rollback);
    }

    /// Roll back an applied journal action when every touched file still has
    /// the hash recorded right after that action. Progress is persisted after
    /// each restored file and already-restored files are skipped, so a retry
    /// resumes an interrupted rollback instead of conflicting with itself.
    pub fn rollback(&self, core: &Core, id: u64) -> Result<Vec<String>, String> {
        let files = self
            .journal
            .rollback_files(id)
            .ok_or_else(|| "У этого действия нет доступного отката".to_owned())?;
        let mut pending = Vec::new();
        for file in &files {
            match rollback_state(file)? {
                RollbackState::Done => {}
                RollbackState::Pending => pending.push(file.clone()),
            }
        }
        if pending.is_empty() {
            self.journal.clear_rollback(id);
            core.emit(CoreEvent::McpJournalChanged);
            return Ok(Vec::new());
        }
        // Drop files that were already restored (for example after a crash
        // before the journal save) and persist the remaining work up front.
        self.journal.set_rollback(id, pending.clone());
        let mut touched = Vec::new();
        while let Some(file) = pending.first().cloned() {
            let path = Path::new(&file.path);
            apply_rollback(core, &file).map_err(|error| {
                core.emit(CoreEvent::McpJournalChanged);
                rollback_error(path, error)
            })?;
            pending.remove(0);
            touched.push(path.to_string_lossy().into_owned());
            if pending.is_empty() {
                self.journal.clear_rollback(id);
            } else {
                self.journal.set_rollback(id, pending.clone());
            }
        }
        core.emit(CoreEvent::McpJournalChanged);
        Ok(touched)
    }

    pub(crate) fn ask_confirmation(
        &self,
        core: &Core,
        request: McpConfirmationRequest,
    ) -> ConfirmationOutcome {
        if !core.interactive() {
            return ConfirmationOutcome::Unavailable;
        }
        self.confirmations.wait(request, |request| {
            core.emit(CoreEvent::McpConfirmation(request));
        })
    }

    pub fn shutdown(&self) {
        self.confirmations.cancel_all();
        let mut state = self.state.lock().unwrap_or_else(|error| error.into_inner());
        if let Some(running) = state.running.take() {
            running.stop();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RollbackState {
    Pending,
    Done,
}

fn rollback_hash(path: &Path) -> Result<Option<String>, String> {
    match crate::files::document::hash_file(path) {
        Ok(hash) => Ok(Some(hash)),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!(
            "Файл «{}» недоступен для отката: {error}",
            path.display()
        )),
    }
}

fn rollback_before_hash(file: &McpRollbackFile) -> Option<String> {
    file.before
        .as_deref()
        .map(|before| crate::files::document::hash_bytes(before.as_bytes()))
}

fn rollback_state(file: &McpRollbackFile) -> Result<RollbackState, String> {
    let path = Path::new(&file.path);
    let before = rollback_before_hash(file);
    match (&file.before, &file.after_hash) {
        (Some(_), Some(after)) => match rollback_hash(path)? {
            Some(current) if current == *after => Ok(RollbackState::Pending),
            Some(current) if before.as_deref() == Some(current.as_str()) => {
                Ok(RollbackState::Done)
            }
            Some(_) => Err(format!(
                "Конфликт: файл «{}» изменился после действия — откат невозможен",
                path.display()
            )),
            None => Err(format!(
                "Файл «{}» недоступен для отката",
                path.display()
            )),
        },
        (None, Some(after)) => match rollback_hash(path)? {
            None => Ok(RollbackState::Done),
            Some(current) if current == *after => Ok(RollbackState::Pending),
            Some(_) => Err(format!(
                "Конфликт: файл «{}» изменился после действия — откат невозможен",
                path.display()
            )),
        },
        (Some(_), None) => match rollback_hash(path)? {
            None => Ok(RollbackState::Pending),
            Some(current) if before.as_deref() == Some(current.as_str()) => {
                Ok(RollbackState::Done)
            }
            Some(_) => Err(format!(
                "Конфликт: файл «{}» уже существует — откат невозможен",
                path.display()
            )),
        },
        (None, None) => Ok(RollbackState::Done),
    }
}

fn apply_rollback(core: &Core, file: &McpRollbackFile) -> Result<(), String> {
    let path = Path::new(&file.path);
    match (&file.before, &file.after_hash) {
        (Some(content), Some(hash)) => {
            crate::files::gate::write(
                core,
                path,
                content,
                Some(hash),
                crate::history::Source::Agent,
                None,
            )
            .map(|_| ())
            .map_err(|error| error.to_string())
        }
        (None, Some(_)) => crate::files::gate::trash(core, Path::new(&file.root), path)
            .map(|_| ())
            .map_err(|error| error.to_string()),
        (Some(content), None) => {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            crate::files::gate::create(core, path, content, crate::history::Source::Agent, None)
                .map(|_| ())
                .map_err(|error| error.to_string())
        }
        (None, None) => Ok(()),
    }
}

fn rollback_error(path: &Path, error: impl std::fmt::Display) -> String {
    format!("Откат не выполнен для «{}»: {error}", path.display())
}

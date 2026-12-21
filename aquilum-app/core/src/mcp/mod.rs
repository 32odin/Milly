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
    /// the hash recorded right after that action.
    pub fn rollback(&self, core: &Core, id: u64) -> Result<Vec<String>, String> {
        let files = self
            .journal
            .rollback_files(id)
            .ok_or_else(|| "У этого действия нет доступного отката".to_owned())?;
        for file in &files {
            let path = Path::new(&file.path);
            match &file.after_hash {
                Some(expected) => {
                    let current = crate::files::document::hash_file(path).map_err(|error| {
                        format!(
                            "Файл «{}» недоступен для отката: {error}",
                            path.display()
                        )
                    })?;
                    if current != *expected {
                        return Err(format!(
                            "Конфликт: файл «{}» изменился после действия — откат невозможен",
                            path.display()
                        ));
                    }
                }
                None => {
                    if path.exists() {
                        return Err(format!(
                            "Конфликт: файл «{}» уже существует — откат невозможен",
                            path.display()
                        ));
                    }
                }
            }
        }
        let mut touched = Vec::new();
        for file in &files {
            let path = Path::new(&file.path);
            match (&file.before, &file.after_hash) {
                (Some(content), Some(hash)) => {
                    crate::files::gate::write(core, path, content, Some(hash), crate::history::Source::Agent, None)
                        .map_err(|error| rollback_error(path, error))?;
                }
                (None, Some(_)) => {
                    crate::files::gate::trash(core, Path::new(&file.root), path)
                        .map_err(|error| rollback_error(path, error))?;
                }
                (Some(content), None) => {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    crate::files::gate::create(core, path, content, crate::history::Source::Agent, None)
                        .map_err(|error| rollback_error(path, error))?;
                }
                (None, None) => continue,
            }
            touched.push(path.to_string_lossy().into_owned());
        }
        self.journal.clear_rollback(id);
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

fn rollback_error(path: &Path, error: impl std::fmt::Display) -> String {
    format!("Откат не выполнен для «{}»: {error}", path.display())
}

pub mod active;
pub mod bridge;
mod journal;
mod profile;
mod protocol;
mod server;
mod stdio;
#[cfg(test)]
mod tests;
mod tools;
mod vault;

pub use journal::{
    McpConfirmationRequest, McpJournalEntry, McpJournalStatus, CONFIRMATION_TIMEOUT,
    JOURNAL_LIMIT,
};
pub use stdio::run_stdio_bridge;
pub use tools::{call as invoke, definitions as tool_definitions};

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

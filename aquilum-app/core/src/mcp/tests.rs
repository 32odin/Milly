use super::{invoke, McpConfirmationRequest, McpJournalStatus};
use crate::app_core::{Core, CoreEvent, EventSink};
use serde_json::json;
use std::collections::VecDeque;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

struct Host {
    interactive: bool,
    requests: Mutex<VecDeque<McpConfirmationRequest>>,
    ready: Condvar,
}

impl Host {
    fn new(interactive: bool) -> Arc<Self> {
        Arc::new(Self {
            interactive,
            requests: Mutex::new(VecDeque::new()),
            ready: Condvar::new(),
        })
    }

    fn next_request(&self, timeout: Duration) -> Option<McpConfirmationRequest> {
        let deadline = Instant::now() + timeout;
        let mut requests = self
            .requests
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        loop {
            if let Some(request) = requests.pop_front() {
                return Some(request);
            }
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                return None;
            }
            let (next, _) = self
                .ready
                .wait_timeout(requests, remaining)
                .unwrap_or_else(|error| error.into_inner());
            requests = next;
        }
    }
}

impl EventSink for Host {
    fn interactive(&self) -> bool {
        self.interactive
    }

    fn emit(&self, event: CoreEvent) {
        match event {
            CoreEvent::Settle(done) => {
                let _ = done.send(());
            }
            CoreEvent::McpConfirmation(request) => {
                self.requests
                    .lock()
                    .unwrap_or_else(|error| error.into_inner())
                    .push_back(request);
                self.ready.notify_all();
            }
            _ => {}
        }
    }
}

struct Fixture {
    _directory: tempfile::TempDir,
    vault: PathBuf,
    core: Arc<Core>,
    host: Arc<Host>,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        self.core.shutdown();
    }
}

fn open_data(data: &Path, host: Arc<Host>) -> Arc<Core> {
    Core::open(data, host as Arc<dyn EventSink>)
}

fn configure(core: &Core, vault: &Path, confirm_writes: bool) {
    core.ui_state
        .resolve_workspace(&vault.to_string_lossy(), 0)
        .unwrap();
    let mut config = core.settings.get_config();
    config.mcp.allow_write = true;
    config.mcp.confirm_writes = confirm_writes;
    core.settings.update_config(config).unwrap();
}

fn fixture(interactive: bool) -> Fixture {
    let directory = tempfile::tempdir().unwrap();
    let root = crate::search::paths::canonical_path(directory.path());
    let vault = root.join("База");
    let data = root.join("data");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&data).unwrap();
    let host = Host::new(interactive);
    let core = open_data(&data, Arc::clone(&host));
    configure(&core, &vault, true);
    Fixture {
        _directory: directory,
        vault,
        core,
        host,
    }
}

#[test]
fn a_dangerous_call_waits_for_confirmation_and_writes_the_journal() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Заметка.md");
    fs::write(&note, "старое\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Заметка",
        "mode": "append",
        "content": "новое",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert_eq!(request.tool, "update_note");
    assert_eq!(request.files, ["Заметка"]);
    assert!(
        request.context.contains("База"),
        "context: {}",
        request.context
    );
    assert!(request.at_ms > 0);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "старое\n",
        "the note must not change before approval"
    );
    let recorded = fixture.core.mcp.journal();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].id, request.id);
    assert_eq!(recorded[0].status, McpJournalStatus::Pending);
    assert_eq!(recorded[0].files, ["Заметка"]);

    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    assert!(
        !fixture.core.mcp.answer_confirmation(request.id, true),
        "a second answer is rejected"
    );
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(fs::read_to_string(&note).unwrap(), "старое\n\nновое");

    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "update_note");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert_eq!(entry.error, None);
    assert!(
        entry.files.iter().any(|path| path == "Заметка.md"),
        "{:?}",
        entry.files
    );
    assert!(entry.at_ms >= request.at_ms);
}

#[test]
fn a_denied_call_is_not_executed_and_is_recorded_as_denied() {
    let fixture = fixture(true);
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "path": "Нет.md",
        "content": "текст",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "create_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert_eq!(request.tool, "create_note");
    assert!(!fixture.vault.join("Нет.md").exists());
    assert!(fixture.core.mcp.answer_confirmation(request.id, false));
    let error = call.join().unwrap().unwrap_err();
    assert!(error.contains("отклонено"), "{error}");
    assert!(
        !fixture.vault.join("Нет.md").exists(),
        "denied call must not write the note"
    );

    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.status, McpJournalStatus::Denied);
    assert_eq!(entry.files, ["Нет.md"]);
    assert!(entry
        .error
        .as_deref()
        .is_some_and(|message| message.contains("отклонено")));
}

#[test]
fn without_an_interactive_host_write_tools_are_not_silently_executed() {
    let fixture = fixture(false);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let error = invoke(
        &fixture.core,
        "create_note",
        &json!({ "workspace": workspace, "path": "Тайно.md", "content": "текст", "open": false }),
    )
    .unwrap_err();
    assert!(error.contains("недоступно"), "{error}");
    assert!(!fixture.vault.join("Тайно.md").exists());
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "create_note");
    assert_eq!(entry.status, McpJournalStatus::Denied);
}

#[test]
fn an_external_edit_during_confirmation_is_kept_when_the_call_is_approved() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Общая.md");
    fs::write(&note, "начало\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Общая",
        "mode": "append",
        "content": "от агента",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    fs::write(&note, "начало\n\nправка пользователя\n").unwrap();
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "начало\n\nправка пользователя\n\nот агента",
        "the agent edit must apply on top of the newer external text"
    );
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.status, McpJournalStatus::Ok);
}

#[test]
fn the_journal_survives_a_restart_and_can_be_cleared() {
    let directory = tempfile::tempdir().unwrap();
    let root = crate::search::paths::canonical_path(directory.path());
    let vault = root.join("База");
    let data = root.join("data");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&data).unwrap();

    let host = Host::new(false);
    let core = open_data(&data, Arc::clone(&host));
    configure(&core, &vault, false);
    let workspace = vault.to_string_lossy().into_owned();
    let created = invoke(
        &core,
        "create_note",
        &json!({ "workspace": workspace, "path": "Постоянная.md", "content": "текст", "open": false }),
    )
    .unwrap();
    assert_eq!(created["created"], true);
    let listed = invoke(&core, "list_notes", &json!({ "workspace": workspace })).unwrap();
    assert_eq!(listed["total"], 1);

    let entries = core.mcp.journal();
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].tool, "list_notes");
    assert_eq!(entries[1].tool, "create_note");
    assert_eq!(entries[1].status, McpJournalStatus::Ok);
    assert_eq!(entries[1].files, ["Постоянная.md"]);
    assert!(entries[1].context.contains("База"));
    assert!(entries[1].at_ms > 0);
    core.shutdown();
    drop(core);
    drop(host);

    let reopened = open_data(&data, Host::new(false));
    let entries = reopened.mcp.journal();
    assert_eq!(entries.len(), 2);
    assert!(entries.iter().any(|entry| {
        entry.tool == "create_note"
            && entry.status == McpJournalStatus::Ok
            && entry.files.iter().any(|path| path == "Постоянная.md")
    }));
    reopened.mcp.clear_journal();
    reopened.shutdown();
    drop(reopened);

    let reopened = open_data(&data, Host::new(false));
    assert!(
        reopened.mcp.journal().is_empty(),
        "clearing the journal persists too"
    );
    reopened.shutdown();
}

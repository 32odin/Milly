use super::{
    invoke, invoke_confirmed, McpConfirmationRequest, McpFileChangeKind, McpJournalStatus,
    McpRollbackFile,
};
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
fn a_confirmation_says_what_a_call_without_a_preview_will_do() {
    let fixture = fixture(true);
    fs::write(fixture.vault.join("Заметка.md"), "текст\n").unwrap();
    fs::create_dir_all(fixture.vault.join(".trash")).unwrap();
    for name in ["a.md", "b.md"] {
        fs::write(fixture.vault.join(".trash").join(name), "текст").unwrap();
    }
    let workspace = fixture.vault.to_string_lossy().into_owned();
    for (tool, arguments, details) in [
        ("rename_note", json!({ "workspace": workspace, "note": "Заметка", "title": "Другая" }), vec![("title", "Другая")]),
        ("move_note", json!({ "workspace": workspace, "note": "Заметка", "folder": "Архив" }), vec![("folder", "Архив")]),
        ("empty_trash", json!({ "workspace": workspace }), vec![("count", "2")]),
    ] {
        let core = Arc::clone(&fixture.core);
        let call = std::thread::spawn(move || invoke(&core, tool, &arguments));
        let request = fixture.host.next_request(Duration::from_secs(5)).expect("the call must wait for an answer");
        let shown: Vec<_> = request.details.iter().map(|(key, value)| (key.as_str(), value.as_str())).collect();
        assert_eq!(shown, details, "{tool}");
        fixture.core.mcp.answer_confirmation(request.id, false);
        assert!(call.join().unwrap().is_err());
    }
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
fn a_confirmed_unattended_call_writes_and_is_journaled_as_ok() {
    let fixture = fixture(false);
    let note = fixture.vault.join("Заметка.md");
    fs::write(&note, "начало\n").unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let result = invoke_confirmed(
        &fixture.core,
        "update_note",
        &json!({
            "workspace": workspace,
            "note": "Заметка",
            "mode": "append",
            "content": "из CLI",
            "open": false,
        }),
    )
    .unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(fs::read_to_string(&note).unwrap(), "начало\n\nиз CLI");
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "update_note");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert!(
        entry.can_rollback(),
        "confirmed writes keep their rollback snapshot"
    );
}

#[test]
fn a_confirmed_unattended_call_still_respects_the_write_setting() {
    let fixture = fixture(false);
    let mut config = fixture.core.settings.get_config();
    config.mcp.allow_write = false;
    fixture.core.settings.update_config(config).unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let error = invoke_confirmed(
        &fixture.core,
        "create_note",
        &json!({ "workspace": workspace, "path": "Нельзя.md", "content": "текст", "open": false }),
    )
    .unwrap_err();
    assert!(error.contains("запрещено"), "{error}");
    assert!(!fixture.vault.join("Нельзя.md").exists());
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
fn a_full_replacement_does_not_overwrite_an_external_edit_made_during_confirmation() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Замена.md");
    fs::write(&note, "исходный текст\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Замена",
        "mode": "replace",
        "content": "замена агента\n",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    let external = "внешняя правка\n";
    fs::write(&note, external).unwrap();
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    let error = call.join().unwrap().unwrap_err();
    assert!(error.contains("изменился после показа"), "{error}");
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        external,
        "the external edit must survive a stale full replacement"
    );
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.status, McpJournalStatus::Failed);
    assert!(entry
        .error
        .as_deref()
        .is_some_and(|message| message.contains("изменился после показа")));
}

#[test]
fn an_edit_with_crlf_and_cyrillic_does_not_panic_and_matches_the_preview() {
    let fixture = fixture(true);
    let note = fixture.vault.join("CRLF.md");
    fs::write(&note, "A\r\nБ").unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let result = invoke_confirmed(
        &fixture.core,
        "update_note",
        &json!({
            "workspace": workspace,
            "note": "CRLF",
            "mode": "append",
            "content": "хвост",
            "open": false,
        }),
    )
    .unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "A\nБ\n\nхвост",
        "offsets and output use the same normalized text"
    );
}

#[test]
fn a_broken_journal_stops_a_dangerous_write_before_it_changes_the_note() {
    let directory = tempfile::tempdir().unwrap();
    let root = crate::search::paths::canonical_path(directory.path());
    let vault = root.join("База");
    let data = root.join("data");
    fs::create_dir_all(&vault).unwrap();
    fs::create_dir_all(&data).unwrap();
    fs::write(data.join(super::JOURNAL_FILE), "not a database").unwrap();
    let host = Host::new(false);
    let core = open_data(&data, Arc::clone(&host));
    configure(&core, &vault, true);
    let fixture = Fixture { _directory: directory, vault, core, host };
    let note = fixture.vault.join("Защита.md");
    fs::write(&note, "исходник\n").unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let error = invoke_confirmed(
        &fixture.core,
        "update_note",
        &json!({
            "workspace": workspace,
            "note": "Защита",
            "mode": "replace",
            "content": "замена агента\n",
            "open": false,
        }),
    )
    .unwrap_err();
    assert!(error.contains("MCP journal"), "{error}");
    assert_eq!(fs::read_to_string(&note).unwrap(), "исходник\n");
    assert!(fixture.core.mcp.journal().is_empty());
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

#[test]
fn a_link_is_inserted_under_a_heading_after_confirmation() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Связи.md");
    fs::write(&note, "# Раздел\n\nстарое\n\n## Другой\n\nтекст\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Связи",
        "target": "Цель",
        "label": "подпись",
        "heading": "Раздел",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "add_link", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert_eq!(request.tool, "add_link");
    assert_eq!(request.files, ["Связи"]);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "# Раздел\n\nстарое\n\n## Другой\n\nтекст\n",
        "the note must not change before approval"
    );
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(result["link"], "[[Цель|подпись]]");
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "# Раздел\n\n[[Цель|подпись]]\n\nстарое\n\n## Другой\n\nтекст\n"
    );
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "add_link");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert!(entry.files.iter().any(|path| path == "Связи.md"));
}

#[test]
fn a_link_rejects_brackets_and_can_append_without_a_heading() {
    let fixture = fixture(true);
    configure(&fixture.core, &fixture.vault, false);
    let note = fixture.vault.join("Заметка.md");
    fs::write(&note, "текст\n").unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let error = invoke(
        &fixture.core,
        "add_link",
        &json!({
            "workspace": workspace,
            "note": "Заметка",
            "target": "Цель|плохо",
            "open": false,
        }),
    )
    .unwrap_err();
    assert!(error.contains("Недопустимый символ"), "{error}");
    assert_eq!(fs::read_to_string(&note).unwrap(), "текст\n");

    let result = invoke(
        &fixture.core,
        "add_link",
        &json!({
            "workspace": workspace,
            "note": "Заметка",
            "target": "Цель",
            "open": false,
        }),
    )
    .unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(fs::read_to_string(&note).unwrap(), "текст\n\n[[Цель]]");
}

#[test]
fn canvas_edits_preserve_unknown_fields_and_resolve_file_nodes() {
    let fixture = fixture(true);
    configure(&fixture.core, &fixture.vault, false);
    fs::write(fixture.vault.join("Заметка.md"), "цель\n").unwrap();
    let canvas = fixture.vault.join("Доска.canvas");
    fs::write(
        &canvas,
        r#"{
  "meta": {"keep": true},
  "nodes": [
    {"id":"a","type":"text","x":10,"y":20,"width":100,"height":50,"text":"A","custom":42},
    {"id":"b","type":"file","x":200,"y":20,"width":120,"height":80,"file":"Заметка.md","extra":"keep"}
  ],
  "edges": [
    {"id":"e1","fromNode":"a","toNode":"b","customEdge":true}
  ]
}"#,
    )
    .unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();

    let added = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "addText",
            "x": 50, "y": 80, "text": "New", "width": 160, "height": 70,
        }),
    )
    .unwrap();
    assert_eq!(added["changed"], true);
    assert_eq!(added["id"], "n1");

    let file = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "addFile",
            "file": "Заметка",
        }),
    )
    .unwrap();
    assert_eq!(file["id"], "n2");
    let document: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(document["nodes"][3]["file"], "Заметка.md");
    assert_eq!(document["nodes"][3]["width"], 240.0);
    assert_eq!(document["nodes"][3]["height"], 120.0);
    assert_eq!(document["meta"]["keep"], true);
    assert_eq!(document["nodes"][1]["extra"], "keep");

    let edge = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "addEdge",
            "from": "a", "to": "n1", "label": "next",
        }),
    )
    .unwrap();
    assert_eq!(edge["id"], "e2");

    let moved = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "moveNode",
            "id": "a", "dx": 30, "dy": -5,
        }),
    )
    .unwrap();
    assert_eq!(moved["changed"], true);
    let document: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(document["nodes"][0]["x"], 40.0);
    assert_eq!(document["nodes"][0]["y"], 15.0);
    assert_eq!(document["nodes"][0]["custom"], 42);
    assert_eq!(document["edges"][0]["customEdge"], true);

    let deleted = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "deleteEdge",
            "id": "e1",
        }),
    )
    .unwrap();
    assert_eq!(deleted["changed"], true);
    let document: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&canvas).unwrap()).unwrap();
    assert!(document["edges"]
        .as_array()
        .unwrap()
        .iter()
        .all(|edge| edge["id"] != "e1"));
    assert!(document["edges"]
        .as_array()
        .unwrap()
        .iter()
        .any(|edge| edge["id"] == "e2"));

    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "edit_canvas");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert!(entry.files.iter().any(|path| path == "Доска.canvas"));
}

#[test]
fn canvas_and_base_edits_are_gated_by_the_vault_profile() {
    let fixture = fixture(true);
    let profile = fixture.vault.join(".milly");
    fs::create_dir_all(&profile).unwrap();
    fs::write(
        profile.join("vault.toml"),
        "[plugins]\ndisabled = [\"milly.canvas\", \"milly.bases\"]\n",
    )
    .unwrap();
    let canvas = fixture.vault.join("Доска.canvas");
    fs::write(
        &canvas,
        r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10,"text":"A"}],"edges":[]}"#,
    )
    .unwrap();
    let base = fixture.vault.join("Книги.base");
    fs::write(&base, "filters: true\n").unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();

    let error = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "moveNode",
            "id": "a", "dx": 1, "dy": 1,
        }),
    )
    .unwrap_err();
    assert!(
        error.contains("milly.canvas") && error.contains("выключен"),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(&canvas).unwrap(),
        r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10,"text":"A"}],"edges":[]}"#
    );

    let error = invoke(
        &fixture.core,
        "edit_base",
        &json!({
            "workspace": workspace,
            "path": "Книги.base",
            "view": "list",
        }),
    )
    .unwrap_err();
    assert!(
        error.contains("milly.bases") && error.contains("выключен"),
        "{error}"
    );
    assert_eq!(fs::read_to_string(&base).unwrap(), "filters: true\n");

    let journal = fixture.core.mcp.journal();
    assert_eq!(journal.len(), 2);
    assert!(journal
        .iter()
        .all(|entry| entry.status == McpJournalStatus::Failed));
    assert!(journal.iter().all(|entry| entry.error.is_some()));
    assert!(
        fixture
            .host
            .next_request(Duration::from_millis(100))
            .is_none(),
        "a disabled plugin must fail before asking for confirmation"
    );
}

#[test]
fn headless_canvas_edits_are_denied() {
    let fixture = fixture(false);
    let canvas = fixture.vault.join("Доска.canvas");
    let original = r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10,"text":"A"}],"edges":[]}"#;
    fs::write(&canvas, original).unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let error = invoke(
        &fixture.core,
        "edit_canvas",
        &json!({
            "workspace": workspace,
            "path": "Доска.canvas",
            "action": "moveNode",
            "id": "a",
            "dx": 1,
            "dy": 1,
        }),
    )
    .unwrap_err();
    assert!(error.contains("недоступно"), "{error}");
    assert_eq!(fs::read_to_string(&canvas).unwrap(), original);
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "edit_canvas");
    assert_eq!(entry.status, McpJournalStatus::Denied);
}

#[test]
fn base_edits_preserve_comments_unknown_keys_and_crlf() {
    let fixture = fixture(true);
    configure(&fixture.core, &fixture.vault, false);
    let base = fixture.vault.join("Книги.base");
    let source = "# top comment\nfilters: 'type == \"book\"' # keep me\nunknownKey:\n  nested: true\nproperties:\n  rating: {}\nviews:\n  - type: table # first view\n    order: [file.name, rating]\n    unknownViewKey: keep\n    limit: 20\n    sort:\n      - property: rating\n        direction: desc\n  - type: list\n    order: [file.name]\n"
        .replace('\n', "\r\n");
    fs::write(&base, &source).unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();

    let result = invoke(
        &fixture.core,
        "edit_base",
        &json!({
            "workspace": workspace,
            "path": "Книги.base",
            "filter": "rating >= 4",
            "view": "list",
            "order": ["file.name", "author", "rating"],
            "sort": [{"property": "author", "direction": "asc"}],
            "limit": 10,
        }),
    )
    .unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(result["fenced"], false);
    let updated = fs::read_to_string(&base).unwrap();
    assert!(updated.contains("# top comment\r\n"));
    assert!(updated.contains("filters: 'rating >= 4' # keep me\r\n"));
    assert!(updated.contains("unknownKey:\r\n  nested: true\r\n"));
    assert!(updated.contains("  - type: list # first view\r\n"));
    assert!(updated.contains("    order: [file.name, author, rating]\r\n"));
    assert!(updated.contains("    unknownViewKey: keep\r\n"));
    assert!(updated.contains("    limit: 10\r\n"));
    assert!(updated.contains("    sort:\r\n      - property: author\r\n        direction: asc\r\n"));
    assert!(!updated.contains("desc"));
    assert!(updated.ends_with("\r\n"));
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "edit_base");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert!(entry.files.iter().any(|path| path == "Книги.base"));
}

#[test]
fn base_edits_rewrite_a_fenced_block_and_can_clear_the_limit() {
    let fixture = fixture(true);
    configure(&fixture.core, &fixture.vault, false);
    let note = fixture.vault.join("Обзор.md");
    fs::write(
        &note,
        "---\ntitle: board\n---\n# Heading\n\n```base\nfilters: true\nviews:\n  - type: table\n    limit: 5\n```\n\nAfter text.\n",
    )
    .unwrap();
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let result = invoke(
        &fixture.core,
        "edit_base",
        &json!({
            "workspace": workspace,
            "path": "Обзор.md",
            "view": "list",
            "limit": 12,
        }),
    )
    .unwrap();
    assert_eq!(result["changed"], true);
    assert_eq!(result["fenced"], true);
    let updated = fs::read_to_string(&note).unwrap();
    assert!(updated.starts_with("---\ntitle: board\n---\n# Heading\n\n```base\n"));
    assert!(updated.contains("  - type: list\n    limit: 12\n```\n\nAfter text.\n"));

    let cleared = invoke(
        &fixture.core,
        "edit_base",
        &json!({
            "workspace": workspace,
            "path": "Обзор.md",
            "clearLimit": true,
        }),
    )
    .unwrap();
    assert_eq!(cleared["changed"], true);
    let updated = fs::read_to_string(&note).unwrap();
    assert!(!updated.contains("limit: 12"));
    assert!(updated.contains("  - type: list\n```\n\nAfter text.\n"));
}

#[test]
fn a_pending_edit_exposes_diff_fragments_and_applies_only_accepted_ones() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Правка.md");
    let original = "строка слово один\n\nсередина\n\nстрока слово два\n";
    fs::write(&note, original).unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Правка",
        "mode": "findReplace",
        "find": "слово",
        "content": "СЛОВО",
        "all": true,
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert_eq!(request.changes.len(), 1);
    let file = &request.changes[0];
    assert_eq!(file.path, "Правка.md");
    assert_eq!(file.kind, McpFileChangeKind::Modified);
    assert_eq!(file.fragments.len(), 2, "two separate changed blocks");
    assert_eq!(file.fragments[0].old_start, 0);
    assert_eq!(file.fragments[0].removed, ["строка слово один"]);
    assert_eq!(file.fragments[0].added, ["строка СЛОВО один"]);
    assert_eq!(file.fragments[1].old_start, 4);
    assert_eq!(file.fragments[1].removed, ["строка слово два"]);
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        original,
        "the note must stay untouched while pending"
    );

    let first = file.fragments[0].id;
    assert!(fixture
        .core
        .mcp
        .answer_confirmation_fragments(request.id, vec![first]));
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["partial"], true);
    assert_eq!(result["changed"], true);
    assert_eq!(result["acceptedFragments"], 1);
    assert_eq!(result["totalFragments"], 2);
    assert_eq!(result["files"], json!(["Правка.md"]));
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "строка СЛОВО один\n\nсередина\n\nстрока слово два\n"
    );
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.tool, "update_note");
    assert_eq!(entry.status, McpJournalStatus::Ok);
    assert!(entry.files.iter().any(|path| path == "Правка.md"));
}

#[test]
fn accepting_all_fragments_runs_the_merge_safe_tool_path() {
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
    assert_eq!(request.changes.len(), 1);
    assert_eq!(request.changes[0].fragments.len(), 1);
    fs::write(&note, "начало\n\nправка пользователя\n").unwrap();
    let accepted = request.changes[0]
        .fragments
        .iter()
        .map(|fragment| fragment.id)
        .collect();
    assert!(fixture
        .core
        .mcp
        .answer_confirmation_fragments(request.id, accepted));
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["changed"], true);
    assert!(result.get("partial").is_none());
    assert_eq!(
        fs::read_to_string(&note).unwrap(),
        "начало\n\nправка пользователя\n\nот агента"
    );
    assert_eq!(fixture.core.mcp.journal()[0].status, McpJournalStatus::Ok);
}

#[test]
fn partial_acceptance_rejects_an_external_conflict() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Конфликт.md");
    fs::write(&note, "строка слово один\n\nсередина\n\nстрока слово два\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Конфликт",
        "mode": "findReplace",
        "find": "слово",
        "content": "СЛОВО",
        "all": true,
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    let first = request.changes[0].fragments[0].id;
    let external = "внешняя правка\n";
    fs::write(&note, external).unwrap();
    assert!(fixture
        .core
        .mcp
        .answer_confirmation_fragments(request.id, vec![first]));
    let error = call.join().unwrap().unwrap_err();
    assert!(error.contains("Конфликт"), "{error}");
    assert_eq!(fs::read_to_string(&note).unwrap(), external);
    let entry = fixture.core.mcp.journal().remove(0);
    assert_eq!(entry.status, McpJournalStatus::Failed);
    assert!(entry
        .error
        .as_deref()
        .is_some_and(|message| message.contains("Конфликт")));
}

#[test]
fn create_note_preview_lists_the_whole_new_file_as_a_fragment() {
    let fixture = fixture(true);
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "path": "Новая.md",
        "content": "строка 1\nстрока 2",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "create_note", &arguments));

    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert_eq!(request.changes.len(), 1);
    let file = &request.changes[0];
    assert_eq!(file.path, "Новая.md");
    assert_eq!(file.kind, McpFileChangeKind::Created);
    assert_eq!(file.fragments.len(), 1);
    assert_eq!(file.fragments[0].added, ["строка 1", "строка 2"]);
    assert!(request.files.iter().any(|path| path == "Новая.md"));
    assert!(!fixture.vault.join("Новая.md").exists());

    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["created"], true);
    assert_eq!(
        fs::read_to_string(fixture.vault.join("Новая.md")).unwrap(),
        "строка 1\nстрока 2"
    );
}

#[test]
fn an_applied_action_can_be_rolled_back_with_a_hash_check() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Откат.md");
    fs::write(&note, "начало\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Откат",
        "mode": "append",
        "content": "дополнение",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));
    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    call.join().unwrap().unwrap();
    assert_eq!(fs::read_to_string(&note).unwrap(), "начало\n\nдополнение");
    let entry = fixture.core.mcp.journal().remove(0);
    assert!(entry.can_rollback(), "applied action stores rollback data");

    let touched = fixture
        .core
        .mcp
        .rollback(&fixture.core, request.id)
        .expect("rollback succeeds");
    assert_eq!(touched.len(), 1);
    assert_eq!(fs::read_to_string(&note).unwrap(), "начало\n");
    let entry = fixture.core.mcp.journal().remove(0);
    assert!(!entry.can_rollback(), "rollback is cleared once applied");
}

#[test]
fn rollback_refuses_an_external_edit_made_after_the_action() {
    let fixture = fixture(true);
    let note = fixture.vault.join("Откат.md");
    fs::write(&note, "начало\n").unwrap();
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "note": "Откат",
        "mode": "append",
        "content": "дополнение",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "update_note", &arguments));
    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    call.join().unwrap().unwrap();
    fs::write(&note, "внешняя правка\n").unwrap();
    let error = fixture
        .core
        .mcp
        .rollback(&fixture.core, request.id)
        .unwrap_err();
    assert!(error.contains("Конфликт"), "{error}");
    assert_eq!(fs::read_to_string(&note).unwrap(), "внешняя правка\n");
}

#[test]
fn rollback_resumes_after_partial_progress_and_skips_restored_files() {
    let fixture = fixture(true);
    let first = fixture.vault.join("first.md");
    let second = fixture.vault.join("second.md");
    let gone = fixture.vault.join("gone.md");
    fs::write(&first, "before").unwrap();
    fs::write(&second, "second-after").unwrap();
    let root = fixture.vault.to_string_lossy().into_owned();
    let (id, _) = fixture
        .core
        .mcp
        .record_journal("demo", "test", Vec::new(), McpJournalStatus::Ok, None)
        .unwrap();
    fixture
        .core
        .mcp
        .set_journal_rollback(
            id,
            vec![
            McpRollbackFile {
                root: root.clone(),
                path: first.to_string_lossy().into_owned(),
                before: Some("before".into()),
                after_hash: Some(crate::files::document::hash_bytes(b"after")),
            },
            McpRollbackFile {
                root: root.clone(),
                path: second.to_string_lossy().into_owned(),
                before: Some("second-before".into()),
                after_hash: Some(crate::files::document::hash_bytes(b"second-after")),
            },
            McpRollbackFile {
                root,
                path: gone.to_string_lossy().into_owned(),
                before: None,
                after_hash: Some(crate::files::document::hash_bytes(b"created")),
            },
        ],
        )
        .unwrap();

    let touched = fixture
        .core
        .mcp
        .rollback(&fixture.core, id)
        .expect("resumable rollback succeeds");
    assert_eq!(touched, [second.to_string_lossy().into_owned()]);
    assert_eq!(fs::read_to_string(&first).unwrap(), "before");
    assert_eq!(fs::read_to_string(&second).unwrap(), "second-before");
    let entry = fixture
        .core
        .mcp
        .journal()
        .into_iter()
        .find(|entry| entry.id == id)
        .expect("journal entry");
    assert!(!entry.can_rollback(), "rollback is cleared after resume");
}

#[test]
fn a_created_note_can_be_rolled_back() {
    let fixture = fixture(true);
    let core = Arc::clone(&fixture.core);
    let workspace = fixture.vault.to_string_lossy().into_owned();
    let arguments = json!({
        "workspace": workspace,
        "path": "Новая.md",
        "content": "текст",
        "open": false,
    });
    let call = std::thread::spawn(move || invoke(&core, "create_note", &arguments));
    let request = fixture
        .host
        .next_request(Duration::from_secs(5))
        .expect("confirmation request");
    assert!(fixture.core.mcp.answer_confirmation(request.id, true));
    call.join().unwrap().unwrap();
    assert!(fixture.vault.join("Новая.md").is_file());
    fixture
        .core
        .mcp
        .rollback(&fixture.core, request.id)
        .expect("created note rollback");
    assert!(!fixture.vault.join("Новая.md").exists());
}

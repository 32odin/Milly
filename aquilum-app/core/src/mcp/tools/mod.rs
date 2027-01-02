mod bases;
mod canvas;
mod frontmatter;
mod history;
mod notes;
mod proposal;
mod search;
mod sync;
mod trash;
mod workspace;
mod workspace_locator;
mod arguments;

pub use arguments::*;

use super::vault::Vault;
use std::path::Path;
use serde_json::{json, Value};
use crate::app_core::Core;


pub const INSTRUCTIONS: &str = concat!(
    "Milly — локальная база знаний из markdown-файлов. ",
    "Заметки адресуются относительным путём от корня базы (например «Проекты/Milly.md») ",
    "или точным названием. Абсолютные пути не нужны. ",
    "Если пользователь говорит «текущая заметка» или «эта заметка», сначала вызовите ",
    "get_workspace и возьмите путь из поля activeNote. ",
    "Перед выводами о содержимом базы проверяйте поле indexing: пока индекс строится, ",
    "поиск может вернуть неполный результат.\n",
    "Порядок работы: незнакомую базу начинайте с list_notes sort=links — сверху окажутся хабы, ",
    "на которые ссылается больше всего заметок; дальше ищите, а не перебирайте наугад; ",
    "длинную заметку читайте не целиком, а через note_outline и нужный раздел; правьте ",
    "разделом, а не всей заметкой. Для ссылок, .base и .canvas используйте семантические ",
    "инструменты add_link, edit_base и edit_canvas.\n",
    "Фоновая работа с другой базой знаний: передайте её address из list_workspaces аргументом workspace — ",
    "поиск, чтение и правка пойдут в фоновом гостевом индексе, а у пользователя на экране ничего не переключится. ",
    "Запрещено вызывать switch_workspace и open_note для чтения или записи — они переключают видимое окно пользователя! ",
    "switch_workspace и open_note вызываются ИСКЛЮЧИТЕЛЬНО по прямой просьбе пользователя показать/открыть базу или заметку на экране.\n",
    "sync_status показывает состояние облачной синхронизации; sync_now вызывайте, только если пользователь попросил синхронизировать базу сейчас."
);

pub fn definitions() -> Vec<Value> {
    let mut all = search::definitions();
    all.extend(notes::definitions());
    all.extend(frontmatter::definitions());
    all.extend(bases::definitions());
    all.extend(canvas::definitions());
    all.extend(trash::definitions());
    all.extend(history::definitions());
    all.extend(workspace::definitions());
    all.extend(sync::definitions());
    all
}

/// Tools that modify notes, metadata, history or trash. They are journaled
/// with a pending entry and require an explicit user confirmation unless the
/// confirmation switch is disabled in Settings -> MCP.
fn is_dangerous(name: &str) -> bool {
    matches!(
        name,
        "create_note"
            | "update_note"
            | "add_link"
            | "rename_note"
            | "move_note"
            | "delete_note"
            | "set_frontmatter"
            | "edit_base"
            | "edit_canvas"
            | "restore_version"
            | "name_version"
            | "restore_note"
            | "empty_trash"
    )
}

pub fn call(core: &Core, name: &str, arguments: &Value) -> Result<Value, String> {
    call_with(core, name, arguments, false)
}

/// Runs a tool call whose confirmation was collected by an unattended caller
/// (for example the companion CLI after an explicit `--yes`). Dangerous calls
/// still use the journal and proposal/rollback path but skip the interactive
/// confirmation request.
pub fn call_confirmed(core: &Core, name: &str, arguments: &Value) -> Result<Value, String> {
    call_with(core, name, arguments, true)
}

fn call_with(core: &Core, name: &str, arguments: &Value, confirmed: bool) -> Result<Value, String> {
    core.settle();
    let planned_context = call_context(core, arguments);
    let planned_files = planned_files(arguments);
    if let Err(error) = precheck(core, name, arguments) {
        return Err(journal_failure(core, name, &planned_context, planned_files, error));
    }
    let dangerous = is_dangerous(name);
    let settings = core.settings.get_config().mcp;
    let mut pending = None;
    let mut approved_proposal: Option<proposal::Proposal> = None;
    if dangerous && settings.allow_write {
        if settings.confirm_writes {
            let proposal = match build_proposal(core, name, arguments) {
                Ok(proposal) => proposal,
                Err(error) => return Err(journal_failure(core, name, &planned_context, planned_files, error)),
            };
            let (id, at_ms) = core.mcp.record_journal(
                name,
                &planned_context,
                planned_files.clone(),
                super::McpJournalStatus::Pending,
                None,
            )?;
            core.emit(crate::app_core::CoreEvent::McpJournalChanged);
            if confirmed {
                pending = Some(id);
                approved_proposal = Some(proposal);
            } else {
                let request = super::McpConfirmationRequest {
                    id,
                    tool: name.to_owned(),
                    context: planned_context.clone(),
                    files: planned_files.clone(),
                    details: confirmation_details(core, name, arguments),
                    at_ms,
                    changes: proposal.changes(),
                };
                match core.mcp.ask_confirmation(core, request) {
                    super::journal::ConfirmationOutcome::Approved => {
                        pending = Some(id);
                        approved_proposal = Some(proposal);
                    }
                    super::journal::ConfirmationOutcome::ApprovedFragments(accepted) => {
                        let accepted: std::collections::BTreeSet<u64> = accepted.into_iter().collect();
                        if accepted.is_empty() {
                            let error = confirmation_error(super::journal::ConfirmationOutcome::Denied);
                            return Err(pending_denied(core, id, planned_files, error));
                        }
                        if proposal.all_accepted(&accepted) {
                            pending = Some(id);
                            approved_proposal = Some(proposal);
                        } else {
                            let version_name = optional_text(arguments, "versionName");
                            match proposal.apply_selected(core, &accepted, version_name.as_deref()) {
                                Ok((touched, rollback)) => {
                                    let files = if touched.is_empty() { planned_files } else { touched.clone() };
                                    let journal = (|| -> Result<(), String> {
                                        if !rollback.is_empty() {
                                            core.mcp.set_journal_rollback(id, rollback)?;
                                        }
                                        core.mcp.finish_journal(id, super::McpJournalStatus::Ok, files, None)
                                    })();
                                    core.emit(crate::app_core::CoreEvent::McpJournalChanged);
                                    if let Err(error) = journal {
                                        return Err(error);
                                    }
                                    return Ok(proposal.result(&accepted, touched));
                                }
                                Err(error) => return Err(pending_failed(core, id, planned_files, error)),
                            }
                        }
                    }
                    outcome => {
                        let error = confirmation_error(outcome);
                        return Err(pending_denied(core, id, planned_files, error));
                    }
                }
            }
        } else {
            let (id, _) = core.mcp.record_journal(
                name,
                &planned_context,
                planned_files.clone(),
                super::McpJournalStatus::Pending,
                None,
            )?;
            core.emit(crate::app_core::CoreEvent::McpJournalChanged);
            pending = Some(id);
        }
    }
    let merge_safe = approved_proposal
        .as_ref()
        .is_some_and(|_| proposal_merge_safe(name, arguments));
    if let Some(proposal) = &approved_proposal {
        let checked = build_proposal(core, name, arguments)
            .and_then(|current| proposal.verify_approved(&current, merge_safe));
        if let Err(error) = checked {
            if let Some(id) = pending {
                let _ = pending_failed(core, id, planned_files, error.clone());
            }
            return Err(error);
        }
    }
    let expected_hash = if merge_safe {
        None
    } else {
        approved_proposal.as_ref().and_then(|proposal| {
            let [file] = proposal.files.as_slice() else {
                return None;
            };
            (file.kind == crate::mcp::diff::McpFileChangeKind::Modified)
                .then(|| {
                    file.base_hash
                        .as_deref()
                        .map(|hash| (file.path.clone(), hash.to_owned()))
                })
                .flatten()
        })
    };
    let rollback_captures = match &approved_proposal {
        Some(proposal) => match proposal.capture_before() {
            Ok(captures) => Some(captures),
            Err(error) => {
                if let Some(id) = pending {
                    let _ = pending_failed(core, id, planned_files, error.clone());
                }
                return Err(error);
            }
        },
        None => None,
    };
    let result = dispatch(
        core,
        name,
        arguments,
        expected_hash
            .as_ref()
            .map(|(path, hash)| (path.as_path(), hash.as_str())),
    );
    let files = affected_files(dangerous, planned_files, &result);
    let context = result_context(&result, &planned_context);
    let (status, error) = match &result {
        Ok(_) => (super::McpJournalStatus::Ok, None),
        Err(error) => (super::McpJournalStatus::Failed, Some(error.clone())),
    };
    let journal_error = if let Some(id) = pending {
        let mut failure = None;
        if result.is_ok() {
            if let (Some(proposal), Some(captures)) = (&approved_proposal, rollback_captures) {
                let rollback = proposal.finish_rollback(captures);
                if !rollback.is_empty() {
                    if let Err(error) = core.mcp.set_journal_rollback(id, rollback) {
                        failure = Some(error);
                    }
                }
            }
        }
        if failure.is_none() {
            if let Err(error) = core.mcp.finish_journal(id, status, files, error) {
                failure = Some(error);
            }
        }
        failure
    } else {
        core.mcp
            .record_journal(name, &context, files, status, error)
            .err()
    };
    core.emit(crate::app_core::CoreEvent::McpJournalChanged);
    if result.is_ok() {
        if let Some(error) = journal_error {
            return Err(error);
        }
    }
    result
}

fn build_proposal(core: &Core, name: &str, arguments: &Value) -> Result<proposal::Proposal, String> {
    match name {
        "create_note" | "update_note" | "add_link" | "delete_note" => notes::preview(core, name, arguments),
        "set_frontmatter" => frontmatter::preview(core, arguments),
        "edit_base" => bases::preview(core, arguments),
        "edit_canvas" => canvas::preview(core, arguments),
        "restore_version" => history::preview(core, arguments),
        _ => Ok(proposal::Proposal::default()),
    }
}

fn journal_failure(core: &Core, name: &str, context: &str, files: Vec<String>, error: String) -> String {
    if let Err(journal_error) = core.mcp.record_journal(name, context, files, super::McpJournalStatus::Failed, Some(error.clone())) {
        eprintln!("[aquilum:mcp] {journal_error}");
    }
    core.emit(crate::app_core::CoreEvent::McpJournalChanged);
    error
}

fn pending_denied(core: &Core, id: u64, files: Vec<String>, error: String) -> String {
    if let Err(journal_error) = core.mcp.finish_journal(id, super::McpJournalStatus::Denied, files, Some(error.clone())) {
        eprintln!("[aquilum:mcp] {journal_error}");
    }
    core.emit(crate::app_core::CoreEvent::McpJournalChanged);
    error
}

fn pending_failed(core: &Core, id: u64, files: Vec<String>, error: String) -> String {
    if let Err(journal_error) = core.mcp.finish_journal(id, super::McpJournalStatus::Failed, files, Some(error.clone())) {
        eprintln!("[aquilum:mcp] {journal_error}");
    }
    core.emit(crate::app_core::CoreEvent::McpJournalChanged);
    error
}

fn precheck(core: &Core, name: &str, arguments: &Value) -> Result<(), String> {
    let plugin = match name {
        "edit_canvas" => "milly.canvas",
        "edit_base" => "milly.bases",
        _ => return Ok(()),
    };
    let vault = workspace::requested_vault(core, arguments)?;
    if super::profile::allows_plugin(&vault.root, plugin)? {
        return Ok(());
    }
    Err(format!("Плагин {plugin} выключен в профиле базы знаний"))
}

fn proposal_merge_safe(name: &str, arguments: &Value) -> bool {
    match name {
        "update_note" => matches!(
            optional_text(arguments, "mode").as_deref(),
            None | Some("append") | Some("prepend")
        ),
        "add_link" => optional_text(arguments, "heading").is_none(),
        _ => false,
    }
}

fn dispatch(
    core: &Core,
    name: &str,
    arguments: &Value,
    expected: Option<(&Path, &str)>,
) -> Result<Value, String> {
    search::call(core, name, arguments)
        .or_else(|| notes::call(core, name, arguments, expected))
        .or_else(|| frontmatter::call(core, name, arguments))
        .or_else(|| bases::call(core, name, arguments))
        .or_else(|| canvas::call(core, name, arguments))
        .or_else(|| trash::call(core, name, arguments))
        .or_else(|| history::call(core, name, arguments))
        .or_else(|| workspace::call(core, name, arguments))
        .or_else(|| sync::call(core, name, arguments))
        .unwrap_or_else(|| Err(format!("Неизвестный инструмент: {name}")))
}

/// Facts the user needs to judge a call that has no text preview.
fn confirmation_details(core: &Core, name: &str, arguments: &Value) -> Vec<(String, String)> {
    let keys: &[&str] = match name {
        "rename_note" => &["title"],
        "move_note" => &["folder", "toWorkspace"],
        "name_version" => &["version", "name"],
        _ => &[],
    };
    let mut details: Vec<_> = keys
        .iter()
        .filter_map(|key| {
            let value = arguments.get(*key).and_then(Value::as_str)?;
            Some(((*key).to_owned(), value.to_owned()))
        })
        .collect();
    if name == "empty_trash" {
        let trash = workspace::requested_vault(core, arguments)
            .ok()
            .and_then(|vault| crate::files::trash::trash_page_impl(&vault.root, 0, 1).ok());
        if let Some(trash) = trash {
            details.push(("count".to_owned(), trash.total.to_string()));
        }
    }
    details
}

fn confirmation_error(outcome: super::journal::ConfirmationOutcome) -> String {
    match outcome {
        super::journal::ConfirmationOutcome::Denied => {
            "Действие MCP отклонено пользователем".to_owned()
        }
        super::journal::ConfirmationOutcome::TimedOut => {
            "Подтверждение действия MCP не получено — действие отменено".to_owned()
        }
        super::journal::ConfirmationOutcome::Unavailable => {
            "Подтверждение действия MCP недоступно: окно Milly не отвечает".to_owned()
        }
        super::journal::ConfirmationOutcome::Approved
        | super::journal::ConfirmationOutcome::ApprovedFragments(_) => {
            "Подтверждение действия MCP не получено".to_owned()
        }
    }
}

fn call_context(core: &Core, arguments: &Value) -> String {
    optional_text(arguments, "workspace")
        .or_else(|| core.search.active_root().map(|root| root.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

fn result_context(result: &Result<Value, String>, fallback: &str) -> String {
    match result {
        Ok(value) => value
            .get("workspace")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .unwrap_or_else(|| fallback.to_owned()),
        Err(_) => fallback.to_owned(),
    }
}

fn planned_files(arguments: &Value) -> Vec<String> {
    let mut files = Vec::new();
    for key in ["path", "note"] {
        if let Some(value) = arguments.get(key).and_then(Value::as_str) {
            push_unique(&mut files, value);
        }
    }
    if let Some(notes) = arguments.get("notes").and_then(Value::as_array) {
        for item in notes {
            match item {
                Value::String(value) => push_unique(&mut files, value),
                Value::Object(map) => {
                    for key in ["path", "note"] {
                        if let Some(value) = map.get(key).and_then(Value::as_str) {
                            push_unique(&mut files, value);
                        }
                    }
                }
                _ => {}
            }
        }
    }
    files
}

fn affected_files(
    dangerous: bool,
    planned: Vec<String>,
    result: &Result<Value, String>,
) -> Vec<String> {
    let mut files = if dangerous { planned.clone() } else { Vec::new() };
    if let Ok(value) = result {
        collect_result_files(value, &mut files);
    }
    if files.is_empty() {
        planned
    } else {
        files
    }
}

fn collect_result_files(value: &Value, files: &mut Vec<String>) {
    let Some(object) = value.as_object() else { return };
    for key in ["path", "note"] {
        if let Some(path) = object.get(key).and_then(Value::as_str) {
            push_unique(files, path);
        }
    }
    for key in ["created", "moved", "updatedLinks", "deleted", "trash", "restored"] {
        if let Some(value) = object.get(key) {
            collect_named_paths(value, files);
        }
    }
    if let Some(attachments) = object.get("files").and_then(Value::as_object) {
        for key in ["moved", "copied"] {
            if let Some(value) = attachments.get(key) {
                collect_named_paths(value, files);
            }
        }
    }
    if let Some(notes) = object.get("notes").and_then(Value::as_array) {
        for item in notes {
            if let Some(path) = item.get("path").and_then(Value::as_str) {
                push_unique(files, path);
            }
        }
    }
    if let Some(failed) = object.get("failed").and_then(Value::as_array) {
        for item in failed {
            if let Some(path) = item.get("path").and_then(Value::as_str) {
                push_unique(files, path);
            }
        }
    }
}

fn collect_named_paths(value: &Value, files: &mut Vec<String>) {
    match value {
        Value::String(path) => push_unique(files, path),
        Value::Array(items) => {
            for item in items {
                collect_named_paths(item, files);
            }
        }
        Value::Object(map) => {
            if let Some(path) = map.get("path").and_then(Value::as_str) {
                push_unique(files, path);
            } else if let Some(from) = map.get("from").and_then(Value::as_str) {
                push_unique(files, from);
            }
            if let Some(to) = map.get("to").and_then(Value::as_str) {
                push_unique(files, to);
            }
        }
        _ => {}
    }
}

fn push_unique(files: &mut Vec<String>, value: &str) {
    let value = value.trim();
    if !value.is_empty() && files.len() < 100 && !files.iter().any(|known| known == value) {
        files.push(value.to_owned());
    }
}

pub fn tool(name: &str, description: &str, properties: Value, required: &[&str]) -> Value {
    json!({
        "name": name,
        "description": description,
        "inputSchema": {
            "type": "object",
            "properties": properties,
            "required": required,
            "additionalProperties": false,
        },
    })
}

pub fn version_name_property() -> Value {
    json!({ "type": "string", "description": "Название версии, которую создаст эта правка: в истории заметки она сразу будет под этим именем" })
}

pub fn open_after_write(core: &Core, vault: &Vault, note: &Path, arguments: &Value) {
    if vault.visible && flag(arguments, "open", true) && !core.active_note.is(note) {
        super::bridge::open_note_after_write(core, note, false);
    }
}

pub fn note_property() -> Value {
    json!({ "type": "string", "description": "Путь или название заметки" })
}

pub fn workspace_property() -> Value {
    json!({ "type": "string", "description": "База знаний, если не текущая: address из list_workspaces или полный путь" })
}

impl super::vault::Vault {
    pub fn note_argument(&self, arguments: &Value) -> Result<std::path::PathBuf, String> {
        self.note(&text(arguments, "note")?)
    }

    pub fn folder_argument(&self, arguments: &Value) -> Result<std::path::PathBuf, String> {
        let folder = self.folder(&optional_text(arguments, "folder").unwrap_or_default())?;
        match folder.is_dir() {
            true => Ok(folder),
            false => Err(format!("Папка не найдена: {}", self.relative(&folder))),
        }
    }
}

pub fn shorten(value: &str, maximum: usize) -> String {
    if value.chars().count() <= maximum {
        return value.to_owned();
    }
    let head = value.chars().take(maximum).collect::<String>();
    format!("{head}…")
}

pub fn require_write(core: &Core) -> Result<(), String> {
    if core.settings.get_config().mcp.allow_write {
        return Ok(());
    }
    Err("Изменение заметок запрещено в настройках Milly".to_owned())
}

#[cfg(test)]
mod tests {
    use super::{optional_names, text};
    use serde_json::json;

    #[test]
    fn path_from_a_search_result_works_as_note() {
        let found = json!({ "path": "Base/Заметка.md" });
        assert_eq!(text(&found, "note").unwrap(), "Base/Заметка.md");
        assert_eq!(text(&json!({ "note": "Заметка" }), "path").unwrap(), "Заметка");
    }

    #[test]
    fn the_named_argument_wins_over_its_alias() {
        let both = json!({ "note": "Своя.md", "path": "Чужая.md" });
        assert_eq!(text(&both, "note").unwrap(), "Своя.md");
    }

    #[test]
    fn the_error_lists_the_arguments_that_did_arrive() {
        let error = text(&json!({ "heading": "Раздел" }), "note").unwrap_err();
        assert!(error.contains("note"), "названо недостающее поле: {error}");
        assert!(error.contains("heading"), "названо переданное поле: {error}");
        assert!(text(&json!({}), "note").unwrap_err().contains("не передано"));
    }

    #[test]
    fn a_list_argument_is_absent_empty_or_valid() {
        assert!(optional_names(&json!({}), "notes").unwrap().is_none());
        assert!(optional_names(&json!({ "notes": null }), "notes").unwrap().is_none());
        assert!(optional_names(&json!({ "notes": [] }), "notes").is_err());
        assert!(optional_names(&json!({ "notes": "одна" }), "notes").is_err());
        assert!(optional_names(&json!({ "notes": ["a", " "] }), "notes").is_err());
        assert_eq!(
            optional_names(&json!({ "notes": ["a", " b "] }), "notes").unwrap(),
            Some(vec!["a".to_owned(), "b".to_owned()])
        );
    }
}

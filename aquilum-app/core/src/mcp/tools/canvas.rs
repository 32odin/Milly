use super::proposal::{modified_file, Proposal};
use crate::app_core::Core;
use crate::files::error::FileCommandError;
use crate::files::gate;
use crate::history::Source;
use crate::mcp::tools::workspace::requested_vault;
use crate::mcp::tools::{
    optional_text, require_write, text, tool, version_name_property, workspace_property,
};
use crate::mcp::vault::Vault;
use serde_json::{json, Value};
use std::path::PathBuf;

const DEFAULT_NODE_WIDTH: f64 = 240.0;
const DEFAULT_NODE_HEIGHT: f64 = 120.0;

pub fn definitions() -> Vec<Value> {
    vec![tool(
        "edit_canvas",
        "Внести одно изменение в .canvas-файл (JSON Canvas 1.0): добавить текстовый/файловый/ссылочный узел, сдвинуть или удалить узел, добавить или удалить ребро. Неизвестные поля и остальные узлы/рёбра сохраняются; нужен включённый плагин Canvas.",
        json!({
            "path": { "type": "string", "description": "Путь к файлу .canvas от корня базы знаний" },
            "action": {
                "type": "string",
                "enum": ["addText", "addFile", "addLink", "moveNode", "deleteNode", "addEdge", "deleteEdge"],
                "description": "addText/addFile/addLink создают узел, moveNode сдвигает по dx/dy, deleteNode удаляет узел с его рёбрами, addEdge связывает from и to, deleteEdge удаляет ребро",
            },
            "x": { "type": "number", "description": "Координата x нового узла, по умолчанию 0" },
            "y": { "type": "number", "description": "Координата y нового узла, по умолчанию 0" },
            "width": { "type": "number", "description": "Ширина нового узла, по умолчанию 240" },
            "height": { "type": "number", "description": "Высота нового узла, по умолчанию 120" },
            "text": { "type": "string", "description": "Текст для addText" },
            "file": { "type": "string", "description": "Путь или название заметки/файла для addFile" },
            "url": { "type": "string", "description": "URL для addLink" },
            "id": { "type": "string", "description": "id узла для moveNode/deleteNode или ребра для deleteEdge" },
            "dx": { "type": "number", "description": "Смещение по x для moveNode" },
            "dy": { "type": "number", "description": "Смещение по y для moveNode" },
            "from": { "type": "string", "description": "id начального узла для addEdge" },
            "to": { "type": "string", "description": "id конечного узла для addEdge" },
            "label": { "type": "string", "description": "Подпись ребра для addEdge" },
            "versionName": version_name_property(),
            "workspace": workspace_property(),
        }),
        &["path", "action"],
    )]
}

pub fn call(core: &Core, name: &str, arguments: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "edit_canvas" => edit_canvas(core, arguments),
        _ => return None,
    })
}

struct Outcome {
    text: String,
    id: Option<String>,
}

struct Resolved {
    vault: Vault,
    path: PathBuf,
    action: String,
    version_name: Option<String>,
}

fn resolve(core: &Core, arguments: &Value) -> Result<Resolved, String> {
    let vault = requested_vault(core, arguments)?;
    let input = text(arguments, "path")?;
    let path = vault.file_path(&input)?;
    if !path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
    {
        return Err(format!(
            "edit_canvas работает только с файлами .canvas: {}",
            vault.relative(&path)
        ));
    }
    let action = text(arguments, "action")?;
    Ok(Resolved {
        vault,
        path,
        action,
        version_name: optional_text(arguments, "versionName"),
    })
}

pub(super) fn preview(core: &Core, arguments: &Value) -> Result<Proposal, String> {
    let resolved = resolve(core, arguments)?;
    let source = std::fs::read_to_string(&resolved.path).map_err(|error| error.to_string())?;
    let outcome = apply(&source, &resolved.action, arguments, &resolved.vault)?;
    let display = resolved.vault.relative(&resolved.path);
    modified_file(
        &resolved.vault.root,
        resolved.path,
        display,
        source,
        outcome.text,
    )
}

fn edit_canvas(core: &Core, arguments: &Value) -> Result<Value, String> {
    require_write(core)?;
    let resolved = resolve(core, arguments)?;
    let mut new_id = None;
    let changed = gate::retrying(&resolved.path, |hash| {
        let source = std::fs::read_to_string(&resolved.path)?;
        let outcome = apply(&source, &resolved.action, arguments, &resolved.vault)
            .map_err(|message| FileCommandError::Task { message })?;
        new_id = outcome.id.clone();
        if outcome.text == source {
            return Ok(false);
        }
        gate::write(
            core,
            &resolved.path,
            &outcome.text,
            Some(hash),
            Source::Agent,
            resolved.version_name.as_deref(),
        )
        .map(|_| true)
    })
    .map_err(|error| error.to_string())?;
    let mut result = json!({
        "path": resolved.vault.relative(&resolved.path),
        "action": resolved.action,
        "changed": changed,
    });
    if let (Some(id), Some(object)) = (new_id, result.as_object_mut()) {
        object.insert("id".to_owned(), Value::String(id));
    }
    Ok(result)
}

fn apply(source: &str, action: &str, arguments: &Value, vault: &Vault) -> Result<Outcome, String> {
    let outcome = |text: String, id: Option<String>| Outcome { text, id };
    match action {
        "addText" => {
            let text = text(arguments, "text")?;
            let (updated, id) = milly_formats::canvas::add_text_node(
                source,
                number(arguments, "x", Some(0.0))?,
                number(arguments, "y", Some(0.0))?,
                &text,
                number(arguments, "width", Some(DEFAULT_NODE_WIDTH))?,
                number(arguments, "height", Some(DEFAULT_NODE_HEIGHT))?,
            )?;
            Ok(outcome(updated, Some(id)))
        }
        "addFile" => {
            let input = text(arguments, "file")?;
            let target = vault
                .file_path(&input)
                .or_else(|_| vault.note(&input))?;
            let (updated, id) = milly_formats::canvas::add_file_node(
                source,
                number(arguments, "x", Some(0.0))?,
                number(arguments, "y", Some(0.0))?,
                &vault.relative(&target),
                number(arguments, "width", Some(DEFAULT_NODE_WIDTH))?,
                number(arguments, "height", Some(DEFAULT_NODE_HEIGHT))?,
            )?;
            Ok(outcome(updated, Some(id)))
        }
        "addLink" => {
            let url = text(arguments, "url")?;
            let (updated, id) = milly_formats::canvas::add_link_node(
                source,
                number(arguments, "x", Some(0.0))?,
                number(arguments, "y", Some(0.0))?,
                &url,
                number(arguments, "width", Some(DEFAULT_NODE_WIDTH))?,
                number(arguments, "height", Some(DEFAULT_NODE_HEIGHT))?,
            )?;
            Ok(outcome(updated, Some(id)))
        }
        "moveNode" => {
            let id = text(arguments, "id")?;
            let updated = milly_formats::canvas::move_node(
                source,
                &id,
                number(arguments, "dx", None)?,
                number(arguments, "dy", None)?,
            )?;
            Ok(outcome(updated, Some(id)))
        }
        "deleteNode" => {
            let id = text(arguments, "id")?;
            let updated = milly_formats::canvas::delete_node(source, &id)?;
            Ok(outcome(updated, Some(id)))
        }
        "addEdge" => {
            let from = text(arguments, "from")?;
            let to = text(arguments, "to")?;
            let (updated, id) = milly_formats::canvas::add_edge(
                source,
                &from,
                &to,
                optional_text(arguments, "label").as_deref(),
            )?;
            Ok(outcome(updated, Some(id)))
        }
        "deleteEdge" => {
            let id = text(arguments, "id")?;
            let updated = milly_formats::canvas::delete_edge(source, &id)?;
            Ok(outcome(updated, Some(id)))
        }
        other => Err(format!(
            "Неизвестное действие edit_canvas «{other}»: используйте addText, addFile, addLink, moveNode, deleteNode, addEdge или deleteEdge"
        )),
    }
}

fn number(arguments: &Value, key: &str, fallback: Option<f64>) -> Result<f64, String> {
    let value = match arguments.get(key) {
        None | Some(Value::Null) => {
            fallback.ok_or_else(|| format!("Не заполнен аргумент «{key}»"))?
        }
        Some(value) => value
            .as_f64()
            .ok_or_else(|| format!("Аргумент «{key}» должен быть числом"))?,
    };
    if !value.is_finite() {
        return Err(format!("Аргумент «{key}» должен быть конечным числом"));
    }
    Ok(value)
}

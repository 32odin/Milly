use super::proposal::{modified_file, Proposal};
use crate::app_core::Core;
use crate::files::error::FileCommandError;
use crate::files::gate;
use crate::history::Source;
use crate::mcp::tools::workspace::requested_vault;
use crate::mcp::tools::{
    flag, optional_text, require_write, text, tool, version_name_property, workspace_property,
};
use crate::mcp::vault::Vault;
use milly_formats::base::{BasePatch, SortSpec};
use serde_json::{json, Value};
use std::path::PathBuf;

pub fn definitions() -> Vec<Value> {
    vec![tool(
        "edit_base",
        "Изменить .base-файл или первый блок ```base в заметке: filter, view, order, sort, limit/clearLimit. Неизвестные ключи, комментарии, порядок строк и переводы строк сохраняются; нужен включённый плагин Bases.",
        json!({
            "path": { "type": "string", "description": "Путь к .base-файлу или заметке Markdown с блоком ```base" },
            "filter": { "type": "string", "description": "Новое выражение filters" },
            "view": { "type": "string", "description": "Тип первого view: table, list или тип плагина Bases" },
            "order": { "type": "array", "items": { "type": "string" }, "description": "Колонки первого view" },
            "sort": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "property": { "type": "string" },
                        "direction": { "type": "string", "enum": ["asc", "desc"] },
                    },
                    "required": ["property"],
                },
                "description": "Сортировка первого view",
            },
            "limit": { "type": "integer", "description": "Положительный лимит строк первого view" },
            "clearLimit": { "type": "boolean", "description": "Убрать limit у первого view" },
            "versionName": version_name_property(),
            "workspace": workspace_property(),
        }),
        &["path"],
    )]
}

pub fn call(core: &Core, name: &str, arguments: &Value) -> Option<Result<Value, String>> {
    Some(match name {
        "edit_base" => edit_base(core, arguments),
        _ => return None,
    })
}

struct Resolved {
    vault: Vault,
    path: PathBuf,
    patch: BasePatch,
    fenced: bool,
    version_name: Option<String>,
}

fn resolve(core: &Core, arguments: &Value) -> Result<Resolved, String> {
    let vault = requested_vault(core, arguments)?;
    let input = text(arguments, "path")?;
    let path = vault.file_path(&input)?;
    let patch = patch_from(arguments)?;
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let fenced = match extension.as_str() {
        "base" => false,
        "md" | "markdown" | "txt" => true,
        _ => {
            return Err(format!(
                "edit_base работает с .base и заметками Markdown: {}",
                vault.relative(&path)
            ));
        }
    };
    Ok(Resolved {
        vault,
        path,
        patch,
        fenced,
        version_name: optional_text(arguments, "versionName"),
    })
}

fn apply_patch(resolved: &Resolved, source: &str) -> Result<String, String> {
    if resolved.fenced {
        milly_formats::base::write_fence(source, &resolved.patch)
    } else {
        milly_formats::base::write_base(source, &resolved.patch)
    }
}

pub(super) fn preview(core: &Core, arguments: &Value) -> Result<Proposal, String> {
    let resolved = resolve(core, arguments)?;
    let before = std::fs::read_to_string(&resolved.path).map_err(|error| error.to_string())?;
    let after = apply_patch(&resolved, &before)?;
    let display = resolved.vault.relative(&resolved.path);
    modified_file(&resolved.vault.root, resolved.path, display, before, after)
}

fn edit_base(core: &Core, arguments: &Value) -> Result<Value, String> {
    require_write(core)?;
    let resolved = resolve(core, arguments)?;
    let changed = gate::retrying(&resolved.path, |hash| {
        let source = std::fs::read_to_string(&resolved.path)?;
        let updated = apply_patch(&resolved, &source)
            .map_err(|message| FileCommandError::Task { message })?;
        if updated == source {
            return Ok(false);
        }
        gate::write(
            core,
            &resolved.path,
            &updated,
            Some(hash),
            Source::Agent,
            resolved.version_name.as_deref(),
        )
        .map(|_| true)
    })
    .map_err(|error| error.to_string())?;
    Ok(json!({
        "path": resolved.vault.relative(&resolved.path),
        "changed": changed,
        "fenced": resolved.fenced,
    }))
}

fn patch_from(arguments: &Value) -> Result<BasePatch, String> {
    let filter = optional_text(arguments, "filter");
    let view = optional_text(arguments, "view");
    let order = match arguments.get("order") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut columns = Vec::with_capacity(items.len());
            for item in items {
                let column = item
                    .as_str()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| {
                        "Аргумент «order» должен быть списком непустых строк".to_owned()
                    })?;
                columns.push(column.to_owned());
            }
            Some(columns)
        }
        Some(_) => return Err("Аргумент «order» должен быть списком строк".to_owned()),
    };
    let sort = match arguments.get("sort") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut specs = Vec::with_capacity(items.len());
            for item in items {
                let property = item
                    .get("property")
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .ok_or_else(|| {
                        "Элемент «sort» должен быть объектом с непустым полем «property»".to_owned()
                    })?;
                let descending = match item.get("direction").and_then(Value::as_str) {
                    None => false,
                    Some(direction) if direction.trim().eq_ignore_ascii_case("asc") => false,
                    Some(direction) if direction.trim().eq_ignore_ascii_case("desc") => true,
                    Some(other) => {
                        return Err(format!(
                            "Направление сортировки должно быть asc или desc: {other}"
                        ));
                    }
                };
                specs.push(SortSpec {
                    property: property.to_owned(),
                    descending,
                });
            }
            Some(specs)
        }
        Some(_) => return Err("Аргумент «sort» должен быть списком объектов".to_owned()),
    };
    let limit = match arguments.get("limit") {
        None | Some(Value::Null) => None,
        Some(value) => {
            let limit = value
                .as_u64()
                .filter(|limit| *limit > 0)
                .and_then(|limit| usize::try_from(limit).ok())
                .ok_or_else(|| {
                    "Аргумент «limit» должен быть положительным целым числом".to_owned()
                })?;
            Some(limit)
        }
    };
    let clear_limit = flag(arguments, "clearLimit", false);
    if limit.is_some() && clear_limit {
        return Err("Нельзя одновременно указать «limit» и «clearLimit»".to_owned());
    }
    let patch = BasePatch {
        filter,
        view,
        order,
        sort,
        limit,
        clear_limit,
    };
    let touches = patch.filter.is_some()
        || patch.view.is_some()
        || patch.order.is_some()
        || patch.sort.is_some()
        || patch.limit.is_some()
        || patch.clear_limit;
    if !touches {
        return Err(
            "Нет изменений .base: укажите filter, view, order, sort, limit или clearLimit"
                .to_owned(),
        );
    }
    Ok(patch)
}

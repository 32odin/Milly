use super::super::proposal::Proposal;
use super::edit::{apply_edit, preview_note_edit, Edit};
use crate::app_core::Core;
use crate::mcp::tools::workspace::requested_vault;
use crate::mcp::tools::{open_after_write, optional_text, require_write, text};
use serde_json::{json, Value};

pub(super) fn preview(core: &Core, arguments: &Value) -> Result<Proposal, String> {
    let vault = requested_vault(core, arguments)?;
    let note = vault.note_argument(arguments)?;
    let edit = edit_from(arguments)?;
    preview_note_edit(&vault, &note, &edit)
}

fn edit_from(arguments: &Value) -> Result<Edit, String> {
    let link = link_text(arguments)?;
    let heading = optional_text(arguments, "heading");
    Ok(Edit {
        mode: if heading.is_some() {
            "underHeading".to_owned()
        } else {
            "append".to_owned()
        },
        content: link,
        find: None,
        heading,
        all: false,
    })
}

pub(super) fn add_link(
    core: &Core,
    arguments: &Value,
    expected: Option<(&std::path::Path, &str)>,
) -> Result<Value, String> {
    require_write(core)?;
    let vault = requested_vault(core, arguments)?;
    let note = vault.note_argument(arguments)?;
    let edit = edit_from(arguments)?;
    let link = edit.content.clone();
    let version_name = optional_text(arguments, "versionName");
    let expected = expected.and_then(|(path, hash)| (path == note.as_path()).then_some(hash));
    let changed = apply_edit(core, &note, &edit, version_name.as_deref(), expected)?;
    if changed {
        open_after_write(core, &vault, &note, arguments);
    }
    Ok(json!({
        "path": vault.relative(&note),
        "changed": changed,
        "link": link,
    }))
}

fn link_text(arguments: &Value) -> Result<String, String> {
    let target = text(arguments, "target")?;
    check_part(&target, "target")?;
    match optional_text(arguments, "label") {
        Some(label) => {
            check_part(&label, "label")?;
            Ok(format!("[[{target}|{label}]]"))
        }
        None => Ok(format!("[[{target}]]")),
    }
}

fn check_part(value: &str, field: &str) -> Result<(), String> {
    if value.contains(['\n', '\r', '[', ']', '|']) {
        return Err(format!(
            "Недопустимый символ в аргументе «{field}»: {value}"
        ));
    }
    Ok(())
}

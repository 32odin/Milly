use super::edit::{changes, Edit};
use crate::app_core::Core;
use crate::files::content::FileContent;
use crate::files::error::FileCommandError;
use crate::files::gate;
use crate::history::Source;
use crate::mcp::tools::workspace::requested_vault;
use crate::mcp::tools::{open_after_write, optional_text, require_write, text};
use serde_json::{json, Value};

pub(super) fn add_link(core: &Core, arguments: &Value) -> Result<Value, String> {
    require_write(core)?;
    let vault = requested_vault(core, arguments)?;
    let note = vault.note_argument(arguments)?;
    let link = link_text(arguments)?;
    let heading = optional_text(arguments, "heading");
    let edit = Edit {
        mode: if heading.is_some() {
            "underHeading".to_owned()
        } else {
            "append".to_owned()
        },
        content: link.clone(),
        find: None,
        heading,
        all: false,
    };
    let version_name = optional_text(arguments, "versionName");
    let changed = gate::retrying(&note, |hash| {
        let changes = changes(&FileContent::open(&note)?, &edit)
            .map_err(|message| FileCommandError::Task { message })?;
        match changes.is_empty() {
            true => Ok(false),
            false => gate::edit(
                core,
                &note,
                &changes,
                Some(hash),
                Source::Agent,
                version_name.as_deref(),
            )
            .map(|_| true),
        }
    })
    .map_err(|error| error.to_string())?;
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

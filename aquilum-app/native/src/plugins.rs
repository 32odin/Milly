//! Built-in compile-time plugins.
//!
//! `milly.core` proves the manifest/registration path; `milly.daily-notes` is
//! the first real command plugin (open today's note).

use chrono::Local;
use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId};

pub const CORE_MANIFEST: &str = r#"
id = "milly.core"
name = "Milly core"
version = "0.1.0"
api_version = 0
description = "Built-in plugin that announces the API version"
"#;

pub const DAILY_MANIFEST: &str = r#"
id = "milly.daily-notes"
name = "Daily notes"
version = "0.1.0"
api_version = 0
description = "Open or create today's note"

[permissions]
vault_write = true

[[commands]]
id = "daily.open"
title = "Daily notes: open today"
"#;

pub struct MillyCore;

impl Plugin for MillyCore {
    fn id(&self) -> PluginId {
        PluginId::from("milly.core")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        host.log()
            .info(&format!("Milly API {} ready", milly_api::API_VERSION));
        Ok(())
    }
}

pub struct DailyNotes;

impl Plugin for DailyNotes {
    fn id(&self) -> PluginId {
        PluginId::from("milly.daily-notes")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        let spec = CommandSpec {
            id: "daily.open".into(),
            title: crate::i18n::t("plugins.dailyOpen"),
        };
        commands.register(spec, Box::new(run_daily));
        Ok(())
    }
}

fn run_daily(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let name = format!("{date}.md");
    let vault = host
        .vault()
        .ok_or_else(|| Error::Vault("no vault is open".into()))?;
    let relative = if vault.exists(&name) {
        name
    } else {
        vault.create_note(&date, &format!("# {date}\n\n"))?
    };
    Ok(CommandResult::open(relative))
}

pub fn core_manifest() -> Manifest {
    Manifest::parse(CORE_MANIFEST).expect("built-in manifest")
}

pub fn daily_manifest() -> Manifest {
    Manifest::parse(DAILY_MANIFEST).expect("daily-notes manifest")
}

//! Template for a compile-time Milly plugin.
//!
//! A plugin crate depends only on `milly-api`, declares a manifest and
//! registers its commands in `activate`. Copy this crate, change the id/title and
//! add one registration line in `native/src/plugins.rs`.

use std::time::{SystemTime, UNIX_EPOCH};

use milly_api::{
    CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId, SettingSpec, SettingValue,
};

pub const MANIFEST: &str = r#"
id = "milly.hello"
name = "Hello"
version = "0.1.0"
api_version = 0
description = "Example plugin with one command"

[[commands]]
id = "hello.say"
title = "Hello: say hi"
"#;

pub struct Hello;

impl Plugin for Hello {
    fn id(&self) -> PluginId {
        PluginId::from("milly.hello")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let settings = host
            .settings()
            .ok_or_else(|| Error::Activation("host has no settings".into()))?;
        settings.register(SettingSpec {
            key: "hello.last".into(),
            title: "Hello: last run".into(),
            default: SettingValue::Text("never".into()),
        });
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec {
                id: "hello.say".into(),
                title: "Hello: say hi".into(),
            },
            Box::new(run_hello),
        );
        Ok(())
    }
}

fn run_hello(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let settings = host
        .settings()
        .ok_or_else(|| Error::Settings("host has no settings".into()))?;
    let last = match settings.get("hello.last") {
        Some(SettingValue::Text(text)) => text,
        _ => "never".into(),
    };
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    settings.set("hello.last", SettingValue::Text(now.to_string()))?;
    host.log().info("hello.say ran");
    Ok(CommandResult::message(format!(
        "Hello from a plugin (last run: {last})"
    )))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("hello manifest")
}

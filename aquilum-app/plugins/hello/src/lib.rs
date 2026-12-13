//! Template for a compile-time Milly plugin.
//!
//! A plugin crate depends only on `milly-api`, declares a manifest and
//! registers its commands in `activate`. Copy this crate, change the id/title and
//! add one registration line in `native/src/plugins.rs`.

use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId};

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
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec {
                id: "hello.say".into(),
                title: "Hello: say hi".into(),
            },
            Box::new(|host| {
                host.log().info("hello.say ran");
                Ok(CommandResult::message("Hello from a plugin"))
            }),
        );
        Ok(())
    }
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("hello manifest")
}

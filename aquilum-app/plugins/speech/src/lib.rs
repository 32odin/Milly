//! Speech (dictation) as a compile-time plugin.
//!
//! v0 only toggles the host dictation pipeline: the microphone, models and
//! streaming stay native behind `Host::speech`. Streaming events and the
//! capsule UI move here in follow-up slices.

use milly_api::{
    CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId, SpeechAction,
};

pub const MANIFEST: &str = r#"
id = "milly.speech"
name = "Speech"
version = "0.1.0"
api_version = 0
description = "Start and stop dictation"

[permissions]
microphone = true

[[commands]]
id = "speech.toggle"
title = "Speech: start or stop dictation"

[[commands]]
id = "speech.pause"
title = "Speech: pause or resume dictation"

[[commands]]
id = "speech.status"
title = "Speech: show status"
"#;

pub struct Speech;

impl Plugin for Speech {
    fn id(&self) -> PluginId {
        PluginId::from("milly.speech")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec {
                id: "speech.toggle".into(),
                title: "Speech: start or stop dictation".into(),
            },
            Box::new(toggle),
        );
        commands.register(
            CommandSpec {
                id: "speech.pause".into(),
                title: "Speech: pause or resume dictation".into(),
            },
            Box::new(pause),
        );
        commands.register(
            CommandSpec {
                id: "speech.status".into(),
                title: "Speech: show status".into(),
            },
            Box::new(status),
        );
        Ok(())
    }
}

fn toggle(host: &mut dyn Host) -> Result<CommandResult, Error> {
    control(host, SpeechAction::Toggle)?;
    Ok(CommandResult::message("dictation toggled"))
}

fn pause(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let action = if host
        .speech()
        .ok_or_else(|| Error::Speech("host has no dictation".into()))?
        .paused()
    {
        SpeechAction::Resume
    } else {
        SpeechAction::Pause
    };
    control(host, action)?;
    Ok(CommandResult::message("dictation pause toggled"))
}

fn status(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let speech = host
        .speech()
        .ok_or_else(|| Error::Speech("host has no dictation".into()))?;
    let state = if speech.active() {
        if speech.paused() {
            "paused"
        } else {
            "listening"
        }
    } else {
        "off"
    };
    Ok(CommandResult::message(format!(
        "Dictation: {state} · source: {} · model: {}",
        speech.source(),
        if speech.ready() {
            "ready"
        } else {
            "not installed"
        }
    )))
}

fn control(host: &mut dyn Host, action: SpeechAction) -> Result<(), Error> {
    let speech = host
        .speech()
        .ok_or_else(|| Error::Speech("host has no dictation".into()))?;
    if !speech.control(action) {
        return Err(Error::Speech("microphone permission is missing".into()));
    }
    Ok(())
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("speech manifest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_declares_the_microphone() {
        assert!(manifest().permissions.microphone);
    }
}

//! Speech (dictation) as a compile-time plugin.
//!
//! Controls the host dictation pipeline and, per ADR-0018, observes partial and
//! final results. Observation only: the host inserts the text, so a subscriber
//! must never write from here (that would duplicate the insertion).

use std::sync::{Arc, Mutex};

use milly_api::{
    CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId, SpeechAction, SpeechEvent,
};

pub const MANIFEST: &str = r#"
id = "milly.speech"
name = "Speech"
version = "0.1.0"
api_version = 1
description = "Dictation: control, status and observed results"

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

[[commands]]
id = "speech.stats"
title = "Speech: show observed results"
"#;

/// Counts of observed dictation results, updated by the subscription (ADR-0018).
#[derive(Default)]
struct Seen {
    partial: u32,
    final_: u32,
}

pub struct Speech;

impl Plugin for Speech {
    fn id(&self) -> PluginId {
        PluginId::from("milly.speech")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        // Observe partial/final results. Observation only: the host inserts the
        // text, so we never write from here (that would duplicate the insertion).
        let seen = Arc::new(Mutex::new(Seen::default()));
        let observed = Arc::clone(&seen);
        host.speech()
            .ok_or_else(|| Error::Speech("host has no dictation".into()))?
            .subscribe(Box::new(move |event: &SpeechEvent| {
                if let Ok(mut seen) = observed.lock() {
                    if event.is_final {
                        seen.final_ += 1;
                    } else {
                        seen.partial += 1;
                    }
                }
            }));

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
        let stats_seen = Arc::clone(&seen);
        commands.register(
            CommandSpec {
                id: "speech.stats".into(),
                title: "Speech: show observed results".into(),
            },
            Box::new(move |host: &mut dyn Host| stats(host, &stats_seen)),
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

/// Report how many partial/final results the subscription has observed.
fn stats(_host: &mut dyn Host, seen: &Arc<Mutex<Seen>>) -> Result<CommandResult, Error> {
    let seen = seen
        .lock()
        .map_err(|_| Error::Speech("stats lock poisoned".into()))?;
    Ok(CommandResult::message(format!(
        "Dictation observed: {} partial, {} final",
        seen.partial, seen.final_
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
    fn the_manifest_declares_the_microphone_and_stats_command() {
        let manifest = manifest();
        assert!(manifest.permissions.microphone);
        assert!(
            manifest.commands.iter().any(|command| command.id.as_str() == "speech.stats"),
            "the stats command reports observed results"
        );
    }
}

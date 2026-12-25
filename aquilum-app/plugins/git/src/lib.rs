//! Optional local Git panel as a compile-time plugin (E6, ADR-0065).
//!
//! The plugin never touches files or processes directly: it asks the host's
//! audited `GitApi` only after an explicit command invocation. Contracts with
//! external remotes require the `git` manifest permission.

use std::path::Path;

use milly_api::{
    Brush, CommandResult, CommandSpec, Error, GitApi, Host, Manifest, Plugin, PluginId, Point,
    Rect, Scene, SceneItem, SettingSpec, SettingValue, Stroke, TextSpan,
};

pub const MANIFEST: &str = r#"
id = "milly.git"
name = "Git"
version = "0.1.0"
api_version = 17
description = "Optional local Git panel: status, diff, history, conflicts, stage, commit, pull and push."

[permissions]
vault_read = true
git = true

[[commands]]
id = "git.status"
title = "Git: status panel"

[[commands]]
id = "git.diff"
title = "Git: diff active note"

[[commands]]
id = "git.history"
title = "Git: history of active note"

[[commands]]
id = "git.stage"
title = "Git: stage active note"

[[commands]]
id = "git.stage_all"
title = "Git: stage all changes"

[[commands]]
id = "git.commit"
title = "Git: commit staged changes"

[[commands]]
id = "git.pull"
title = "Git: pull"

[[commands]]
id = "git.push"
title = "Git: push"
"#;

pub const COMMIT_MESSAGE_KEY: &str = "git.message";

pub struct Git;

impl Plugin for Git {
    fn id(&self) -> PluginId {
        PluginId::from("milly.git")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let settings = host
            .settings()
            .ok_or_else(|| Error::Activation("host has no settings".into()))?;
        let mut spec = SettingSpec::new(
            COMMIT_MESSAGE_KEY,
            "Commit message (used by Git: commit staged changes)",
            SettingValue::Text(String::new()),
        );
        spec.description = Some("Required before running the commit command. Changes are never committed automatically.".into());
        spec.order = Some(0);
        settings.register(spec);
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec::new("git.status", "Git: status panel"),
            Box::new(status),
        );
        commands.register(
            CommandSpec::new("git.diff", "Git: diff active note"),
            Box::new(diff),
        );
        commands.register(
            CommandSpec::new("git.history", "Git: history of active note"),
            Box::new(history),
        );
        commands.register(
            CommandSpec::new("git.stage", "Git: stage active note"),
            Box::new(stage),
        );
        commands.register(
            CommandSpec::new("git.stage_all", "Git: stage all changes"),
            Box::new(stage_all),
        );
        commands.register(
            CommandSpec::new("git.commit", "Git: commit staged changes"),
            Box::new(commit),
        );
        commands.register(CommandSpec::new("git.pull", "Git: pull"), Box::new(pull));
        commands.register(CommandSpec::new("git.push", "Git: push"), Box::new(push));
        Ok(())
    }
}

fn git(host: &mut dyn Host) -> Result<&mut dyn GitApi, Error> {
    host.git()
        .ok_or_else(|| Error::Activation("host has no Git access".into()))
}

fn active_path(host: &mut dyn Host) -> Option<String> {
    let note = host.editor()?.note_path()?;
    let root = host.vault()?.root();
    let relative = Path::new(&note).strip_prefix(&root).ok()?;
    let text = relative.to_string_lossy().replace('\\', "/");
    (!text.is_empty()).then_some(text)
}

fn action(
    host: &mut dyn Host,
    op: &str,
    call: impl FnOnce(&mut dyn GitApi) -> Result<String, Error>,
) -> Result<CommandResult, Error> {
    let result = {
        let api = git(host)?;
        call(api)?
    };
    host.log().info(&format!("git {op}"));
    Ok(CommandResult::message(result))
}

fn status(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let (summary, conflicts, history) = {
        let api = git(host)?;
        (api.status()?, api.conflicts()?, api.history(None)?)
    };
    host.log().info("git status");
    let recent = if history.trim().is_empty() {
        "No commits yet.".to_owned()
    } else {
        history
    };
    let text = format!("{summary}\n\nConflicts:\n{conflicts}\n\nRecent commits:\n{recent}");
    Ok(CommandResult::scene(panel("Git status", &text)))
}

fn diff(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let path = active_path(host);
    let output = {
        let api = git(host)?;
        api.diff(path.as_deref())?
    };
    host.log().info("git diff");
    let text = if output.trim().is_empty() {
        "No unstaged diff for the active note.".to_owned()
    } else {
        output
    };
    Ok(CommandResult::scene(panel(
        &format!(
            "Git diff{}",
            path.as_deref()
                .map(|p| format!(" - {p}"))
                .unwrap_or_default()
        ),
        &text,
    )))
}

fn history(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let path = active_path(host);
    let output = {
        let api = git(host)?;
        api.history(path.as_deref())?
    };
    host.log().info("git history");
    let text = if output.trim().is_empty() {
        "No commits yet.".to_owned()
    } else {
        output
    };
    Ok(CommandResult::scene(panel(
        &format!(
            "Git history{}",
            path.as_deref()
                .map(|p| format!(" - {p}"))
                .unwrap_or_default()
        ),
        &text,
    )))
}

fn stage(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let path =
        active_path(host).ok_or_else(|| Error::Vault("no active vault note to stage".into()))?;
    action(host, "stage", |api| api.stage(&[path]))
}

fn stage_all(host: &mut dyn Host) -> Result<CommandResult, Error> {
    action(host, "stage_all", |api| api.stage_all())
}

fn commit(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let message = host
        .settings()
        .and_then(|settings| settings.get(COMMIT_MESSAGE_KEY))
        .and_then(|value| match value {
            SettingValue::Text(text) => Some(text),
            _ => None,
        })
        .unwrap_or_default();
    if message.trim().is_empty() {
        return Err(Error::Settings(
            "set Git commit message in plugin settings first".into(),
        ));
    }
    action(host, "commit", |api| api.commit(&message))
}

fn pull(host: &mut dyn Host) -> Result<CommandResult, Error> {
    action(host, "pull", |api| api.pull())
}

fn push(host: &mut dyn Host) -> Result<CommandResult, Error> {
    action(host, "push", |api| api.push())
}

fn panel(title: &str, text: &str) -> Scene {
    let lines: Vec<String> = text
        .lines()
        .take(160)
        .map(|line| {
            let mut chars = line.chars();
            let shown: String = chars.by_ref().take(120).collect();
            if chars.next().is_some() {
                format!("{shown}...")
            } else {
                shown
            }
        })
        .collect();
    let width = 640.0;
    let height = 68.0 + lines.len() as f64 * 18.0;
    let mut scene = Scene::new();
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, height),
        radius: 12.0,
        fill: Some(Brush::Token("surface".into())),
        stroke: Some(Stroke::new(1.0, Brush::Token("border".into()))),
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(title)],
        at: Point::new(20.0, 18.0),
        size: 18.0,
        brush: Brush::Token("text".into()),
    });
    for (index, line) in lines.iter().enumerate() {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(line.clone())],
            at: Point::new(20.0, 48.0 + index as f64 * 18.0),
            size: 13.0,
            brush: Brush::Token("text-muted".into()),
        });
    }
    scene
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("git manifest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manifest_declares_git_permission_and_explicit_commands() {
        let manifest = manifest();
        assert!(manifest.permissions.git);
        assert!(manifest.permissions.vault_read);
        let ids: Vec<&str> = manifest
            .commands
            .iter()
            .map(|command| command.id.as_str())
            .collect();
        for id in [
            "git.status",
            "git.diff",
            "git.history",
            "git.stage",
            "git.stage_all",
            "git.commit",
            "git.pull",
            "git.push",
        ] {
            assert!(ids.contains(&id), "missing {id}");
        }
        assert_eq!(manifest.api_version, milly_api::API_VERSION);
    }

    #[test]
    fn scenes_render_tokens_and_long_lines_are_clipped() {
        let text = format!("first\n{}", "x".repeat(200));
        let scene = panel("Git status", &text);
        assert!(
            matches!(&scene.items[0], SceneItem::Rect { fill: Some(Brush::Token(token)), .. } if token == "surface")
        );
        assert!(scene.items.iter().any(
            |item| matches!(item, SceneItem::Text { spans, .. } if spans[0].text.ends_with("..."))
        ));
    }
}

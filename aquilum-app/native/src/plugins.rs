//! Built-in compile-time plugins and host wiring for the headless plugin system.
//!
//! `milly.core` proves the manifest/registration path; `milly.daily-notes` is
//! the first real command plugin (open today's note). Vault packs, runtime
//! lifecycle, lock/settings persistence and metadata types live in
//! `milly-plugin-system`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Local;
use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId, SettingSpec, SettingValue};

pub use milly_plugin_system::plugin_journal::{
    PluginJournal, PluginJournalEntry, PluginJournalEvent,
};
pub use milly_plugin_system::plugin_policy::{
    added_dangerous, dangerous_ids, install_confirmation_permissions, missing_grants,
};
pub use milly_plugin_system::plugin_runtime::{PluginInfo, PluginRuntime, PluginSource};
#[cfg(test)]
pub use milly_plugin_system::plugin_runtime::GithubInfo;

pub const CORE_MANIFEST: &str = r#"
id = "milly.core"
name = "Milly core"
version = "0.1.0"
api_version = 1
description = "Built-in plugin that announces the API version"
"#;

pub(crate) const DAILY_PLUGIN_ID: &str = "milly.daily-notes";
pub(crate) const DAILY_OPEN_COMMAND: &str = "daily.open";
pub(crate) const DAILY_FOLDER_KEY: &str = "daily.folder";
pub(crate) const DAILY_FOLDER_DEFAULT: &str = "Daily notes";

pub(crate) fn normalize_daily_folder(folder: &str) -> String {
    aquilum_core::files::names::normalize_folder(folder, DAILY_FOLDER_DEFAULT)
}

pub(crate) fn daily_folder_from(value: Option<&SettingValue>) -> String {
    match value {
        Some(SettingValue::Text(folder)) => normalize_daily_folder(folder),
        _ => normalize_daily_folder(""),
    }
}

pub const DAILY_MANIFEST: &str = r#"
id = "milly.daily-notes"
name = "Daily notes"
version = "0.1.0"
api_version = 1
description = "Open or create today's note"

[permissions]
vault_read = true
vault_write = true

[[commands]]
id = "daily.open"
title = "Daily notes: open today"
"#;

pub(crate) const VIM_PLUGIN_ID: &str = "milly.vim";
pub(crate) const VIM_HELP_COMMAND: &str = "vim.help";

pub const VIM_MANIFEST: &str = r#"
id = "milly.vim"
name = "Vim mode"
version = "0.1.0"
api_version = 1
description = "Optional modal Vim editing with .milly/vimrc"

[[commands]]
id = "vim.help"
title = "Vim: help and key map"
"#;

pub struct VimMode;

impl Plugin for VimMode {
    fn id(&self) -> PluginId {
        PluginId::from(VIM_PLUGIN_ID)
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec::new(VIM_HELP_COMMAND, "Vim: help and key map"),
            Box::new(run_vim_help),
        );
        Ok(())
    }
}

fn run_vim_help(_host: &mut dyn Host) -> Result<CommandResult, Error> {
    Ok(CommandResult::message(
        "Vim mode: hjkl/w/b/e motions, d/c/y + motions and text objects (iw/aw/quotes/brackets/paragraphs), v/V visual, registers, q/@ macros, . repeat, / ? n N search, :w/:q/:wq. Configure set options and nnoremap/inoremap in .milly/vimrc.",
    ))
}

pub fn vim_manifest() -> Manifest {
    Manifest::parse(VIM_MANIFEST).expect("vim manifest")
}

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
        if let Some(settings) = host.settings() {
            let mut spec = SettingSpec::new(
                DAILY_FOLDER_KEY,
                crate::i18n::t("settings.plugins.builtinPage.dailyNotesFolder"),
                SettingValue::Text(DAILY_FOLDER_DEFAULT.into()),
            );
            spec.description = Some(crate::i18n::t("settings.plugins.builtinPage.dailyNotesFolderHint"));
            spec.order = Some(0);
            settings.register(spec);
        }
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        let spec = CommandSpec::new(DAILY_OPEN_COMMAND, crate::i18n::t("plugins.dailyOpen"));
        commands.register(spec, Box::new(run_daily));
        Ok(())
    }
}

fn run_daily(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let value = host.settings().and_then(|settings| settings.get(DAILY_FOLDER_KEY));
    let folder = daily_folder_from(value.as_ref());
    let vault = host
        .vault()
        .ok_or_else(|| Error::Vault("no vault is open".into()))?;
    let name = format!("{folder}/{date}.md");
    let legacy = format!("{date}.md");
    let relative = if vault.exists(&name) {
        name
    } else if folder == DAILY_FOLDER_DEFAULT && vault.exists(&legacy) {
        legacy
    } else {
        let directory = vault.root().join(&folder);
        std::fs::create_dir_all(&directory)
            .map_err(|error| Error::Vault(format!("{}: {error}", directory.display())))?;
        vault.write(&name, &format!("# {date}\n\n"), None)?;
        name
    };
    Ok(CommandResult::open(relative))
}

pub fn core_manifest() -> Manifest {
    Manifest::parse(CORE_MANIFEST).expect("built-in manifest")
}

pub fn daily_manifest() -> Manifest {
    Manifest::parse(DAILY_MANIFEST).expect("daily-notes manifest")
}

fn builtin_manifests() -> Vec<Manifest> {
    vec![
        core_manifest(),
        daily_manifest(),
        milly_plugin_mermaid::manifest(),
        milly_plugin_math::manifest(),
        milly_plugin_bases::manifest(),
        milly_plugin_dataview::manifest(),
        milly_plugin_speech::manifest(),
        milly_plugin_books::manifest(),
        milly_plugin_canvas::manifest(),
        vim_manifest(),
        milly_plugin_git::manifest(),
    ]
}

/// Register the built-in plugins allowed by a vault profile (ADR-0022).
pub fn register_builtins(
    registry: &mut milly_kernel::PluginRegistry,
    profile: &crate::vault_profile::Plugins,
) {
    fn add(
        registry: &mut milly_kernel::PluginRegistry,
        allowed: bool,
        manifest: Manifest,
        plugin: Box<dyn Plugin>,
    ) {
        if allowed {
            registry.register(manifest, plugin).expect("built-in plugin");
        }
    }

    add(registry, profile.allows("milly.core"), core_manifest(), Box::new(MillyCore));
    add(registry, profile.allows("milly.daily-notes"), daily_manifest(), Box::new(DailyNotes));
    add(registry, profile.allows("milly.mermaid"), milly_plugin_mermaid::manifest(), Box::new(milly_plugin_mermaid::Mermaid));
    add(registry, profile.allows("milly.math"), milly_plugin_math::manifest(), Box::new(milly_plugin_math::Math));
    add(registry, profile.allows("milly.bases"), milly_plugin_bases::manifest(), Box::new(milly_plugin_bases::Bases));
    add(registry, profile.allows("milly.dataview"), milly_plugin_dataview::manifest(), Box::new(milly_plugin_dataview::Dataview));
    add(registry, profile.allows("milly.speech"), milly_plugin_speech::manifest(), Box::new(milly_plugin_speech::Speech));
    add(registry, profile.allows("milly.books"), milly_plugin_books::manifest(), Box::new(milly_plugin_books::Books));
    add(registry, profile.allows("milly.canvas"), milly_plugin_canvas::manifest(), Box::new(milly_plugin_canvas::CanvasPlugin));
    add(registry, profile.allows(VIM_PLUGIN_ID), vim_manifest(), Box::new(VimMode));
    add(registry, profile.allows("milly.git"), milly_plugin_git::manifest(), Box::new(milly_plugin_git::Git));
}

/// Build built-ins plus vault/dev Lua packs through `milly-plugin-system`,
/// using the native text measure.
pub fn build_runtime(
    core: Arc<aquilum_core::Core>,
    vault_scope: Option<&Path>,
    fallback_scope: PathBuf,
    profile: &crate::vault_profile::Plugins,
    secrets: &std::collections::BTreeMap<String, String>,
    dev_folder: Option<&Path>,
) -> (PluginRuntime, Vec<String>) {
    milly_plugin_system::plugin_runtime::build_runtime(
        milly_plugin_system::plugin_runtime::RuntimeConfig {
            core,
            vault_scope,
            fallback_scope,
            profile,
            secrets,
            dev_folder,
            builtins: builtin_manifests(),
            text_measure: Arc::new(crate::text_measure::Native),
        },
        register_builtins,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn daily_folder_defaults_and_normalizes_nested_paths() {
        assert_eq!(daily_folder_from(None), DAILY_FOLDER_DEFAULT);
        assert_eq!(daily_folder_from(Some(&SettingValue::Text("  ".into()))), DAILY_FOLDER_DEFAULT);
        assert_eq!(daily_folder_from(Some(&SettingValue::Text(" .. / : ".into()))), DAILY_FOLDER_DEFAULT);
        assert_eq!(daily_folder_from(Some(&SettingValue::Text("Journal / 2026 ".into()))), "Journal/2026");
        assert_eq!(daily_folder_from(Some(&SettingValue::Text("./Journal\\Sub".into()))), "Journal/Sub");
        assert_eq!(daily_folder_from(Some(&SettingValue::Bool(true))), DAILY_FOLDER_DEFAULT);
    }
}

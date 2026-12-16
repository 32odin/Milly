//! Built-in compile-time plugins and host wiring for the headless plugin system.
//!
//! `milly.core` proves the manifest/registration path; `milly.daily-notes` is
//! the first real command plugin (open today's note). Vault packs, runtime
//! lifecycle, lock/settings persistence and metadata types live in
//! `milly-plugin-system`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Local;
use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId};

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

pub const DAILY_MANIFEST: &str = r#"
id = "milly.daily-notes"
name = "Daily notes"
version = "0.1.0"
api_version = 1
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
        let spec = CommandSpec::new("daily.open", crate::i18n::t("plugins.dailyOpen"));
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

fn builtin_manifests() -> Vec<Manifest> {
    vec![
        core_manifest(),
        daily_manifest(),
        milly_plugin_hello::manifest(),
        milly_plugin_mermaid::manifest(),
        milly_plugin_math::manifest(),
        milly_plugin_bases::manifest(),
        milly_plugin_dataview::manifest(),
        milly_plugin_speech::manifest(),
        milly_plugin_books::manifest(),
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
    add(registry, profile.allows("milly.hello"), milly_plugin_hello::manifest(), Box::new(milly_plugin_hello::Hello));
    add(registry, profile.allows("milly.mermaid"), milly_plugin_mermaid::manifest(), Box::new(milly_plugin_mermaid::Mermaid));
    add(registry, profile.allows("milly.math"), milly_plugin_math::manifest(), Box::new(milly_plugin_math::Math));
    add(registry, profile.allows("milly.bases"), milly_plugin_bases::manifest(), Box::new(milly_plugin_bases::Bases));
    add(registry, profile.allows("milly.dataview"), milly_plugin_dataview::manifest(), Box::new(milly_plugin_dataview::Dataview));
    add(registry, profile.allows("milly.speech"), milly_plugin_speech::manifest(), Box::new(milly_plugin_speech::Speech));
    add(registry, profile.allows("milly.books"), milly_plugin_books::manifest(), Box::new(milly_plugin_books::Books));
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

//! Built-in compile-time plugins and per-vault Lua packs.
//!
//! `milly.core` proves the manifest/registration path; `milly.daily-notes` is
//! the first real command plugin (open today's note). Vault packs live in
//! `<vault>/.milly/plugins/<id>/` and are loaded by [`register_vault_plugins`].

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Local;
use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId};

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

/// Register the built-in plugins allowed by a vault profile (ADR-0022).
///
/// The profile is per vault: a home vault can keep the speech/books plugins
/// while a work vault runs only Bases and Dataview, and switching vaults swaps
/// the whole set. Unknown ids in `enabled` simply match nothing.
/// Built-in ids are reserved: a vault/server pack cannot replace them.
pub fn is_builtin_id(id: &str) -> bool {
    matches!(
        id,
        "milly.core"
            | "milly.daily-notes"
            | "milly.hello"
            | "milly.mermaid"
            | "milly.math"
            | "milly.bases"
            | "milly.dataview"
            | "milly.speech"
            | "milly.books"
    )
}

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

/// Load portable Lua packs from `<scope>/.milly/plugins/*/`.
///
/// A broken pack is reported and skipped; one bad pack cannot prevent the rest
/// of the vault or the built-ins from loading. The vault profile filters packs
/// by their manifest id, exactly like built-ins.
/// A fully built plugin host for one vault. `install_plugins` swaps this in;
/// tests can build one without an `App`.
pub struct PluginRuntime {
    pub registry: milly_kernel::PluginRegistry,
    pub host: milly_kernel::KernelHost,
}

/// Build built-ins + vault Lua packs, activate them, publish active ids and
/// compare versions with `plugins.lock`. Returns human-readable findings.
pub fn build_runtime(
    core: Arc<aquilum_core::Core>,
    vault_scope: Option<&Path>,
    fallback_scope: PathBuf,
    profile: &crate::vault_profile::Plugins,
) -> (PluginRuntime, Vec<String>) {
    let scope = vault_scope.map(Path::to_path_buf).unwrap_or(fallback_scope);
    let vault = milly_kernel::KernelVault::new(Arc::clone(&core), scope.clone());
    let mut host = milly_kernel::KernelHost::new(Some(vault));
    host.set_text_measure(Arc::new(crate::text_measure::Native));
    let mut registry = milly_kernel::PluginRegistry::new();
    register_builtins(&mut registry, profile);
    if let Some(scope) = vault_scope {
        register_vault_plugins(&mut registry, scope, profile);
    }

    let mut findings = Vec::new();
    let (saved, saved_error) = crate::plugin_settings::load(&scope);
    if let Some(error) = saved_error {
        findings.push(error);
    }
    host.seed_plugin_settings(saved);
    let mut active = Vec::new();
    for (id, result) in registry.activate(&mut host) {
        match result {
            Ok(()) => active.push(id.as_str().to_owned()),
            Err(error) => findings.push(format!("Плагин {id} не активирован: {error}")),
        }
    }
    host.set_active_plugins(active);

    if let Some(scope) = vault_scope {
        let versions: Vec<(String, String)> = registry
            .manifests()
            .map(|manifest| (manifest.id.clone(), manifest.version.clone()))
            .collect();
        let (lock, error) = crate::plugin_lock::PluginLock::load(Some(scope));
        if let Some(error) = error {
            findings.push(format!("plugins.lock не загружен: {error}"));
        }
        findings.extend(lock.drift(&versions));
    }
    (PluginRuntime { registry, host }, findings)
}

pub fn register_vault_plugins(
    registry: &mut milly_kernel::PluginRegistry,
    scope: &Path,
    profile: &crate::vault_profile::Plugins,
) {
    let root = scope.join(crate::vault_profile::FOLDER).join("plugins");
    let Ok(entries) = fs::read_dir(&root) else {
        return;
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    for folder in folders {
        match milly_kernel::LuaPlugin::load(&folder) {
            Ok(plugin) => {
                let manifest = plugin.manifest().clone();
                if !profile.allows(&manifest.id) {
                    continue;
                }
                if let Err(error) = registry.register(manifest, Box::new(plugin)) {
                    report!("Плагин vault {} не зарегистрирован: {error}", folder.display());
                }
            }
            Err(error) => report!("Плагин vault {} не загружен: {error}", folder.display()),
        }
    }
}

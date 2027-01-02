//! Compile-time built-in plugins and their registry.
//!
//! `milly.core` proves the manifest/registration path; `milly.daily-notes` is
//! the first real command plugin (open today's note). Vault packs, runtime
//! lifecycle, lock/settings persistence and metadata types live in
//! `milly-plugin-system`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use chrono::Local;
use milly_api::{
    CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId, SettingSpec, SettingValue,
    TextMeasure,
};
use milly_kernel::PluginRegistry;
use milly_plugin_system::plugin_runtime::{self, PluginRuntime, RuntimeConfig};
use milly_plugin_system::vault_profile::Plugins;

pub const CORE_MANIFEST: &str = r#"
id = "milly.core"
name = "Milly core"
version = "0.1.0"
api_version = 1
description = "Built-in plugin that announces the API version"
"#;

pub const DAILY_PLUGIN_ID: &str = "milly.daily-notes";
pub const DAILY_OPEN_COMMAND: &str = "daily.open";
pub const DAILY_FOLDER_KEY: &str = "daily.folder";
pub const DAILY_FOLDER_DEFAULT: &str = "Daily notes";

pub fn normalize_daily_folder(folder: &str) -> String {
    aquilum_core::files::names::normalize_folder(folder, DAILY_FOLDER_DEFAULT)
}

pub fn daily_folder_from(value: Option<&SettingValue>) -> String {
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

pub const VIM_PLUGIN_ID: &str = "milly.vim";
pub const VIM_HELP_COMMAND: &str = "vim.help";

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
        PluginId::from(DAILY_PLUGIN_ID)
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        if let Some(settings) = host.settings() {
            let mut spec = SettingSpec::new(
                DAILY_FOLDER_KEY,
                milly_i18n::t("settings.plugins.builtinPage.dailyNotesFolder"),
                SettingValue::Text(DAILY_FOLDER_DEFAULT.into()),
            );
            spec.description = Some(milly_i18n::t(
                "settings.plugins.builtinPage.dailyNotesFolderHint",
            ));
            spec.order = Some(0);
            settings.register(spec);
        }
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        let spec = CommandSpec::new(DAILY_OPEN_COMMAND, milly_i18n::t("plugins.dailyOpen"));
        commands.register(spec, Box::new(run_daily));
        Ok(())
    }
}

fn run_daily(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let date = Local::now().format("%Y-%m-%d").to_string();
    let value = host
        .settings()
        .and_then(|settings| settings.get(DAILY_FOLDER_KEY));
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

/// Every compiled-in built-in manifest, in discovery order.
pub fn manifests() -> Vec<Manifest> {
    let mut manifests = vec![core_manifest(), daily_manifest()];
    #[cfg(feature = "math")]
    manifests.push(milly_plugin_math::manifest());
    #[cfg(feature = "bases")]
    manifests.push(milly_plugin_bases::manifest());
    #[cfg(feature = "dataview")]
    manifests.push(milly_plugin_dataview::manifest());
    #[cfg(feature = "speech")]
    manifests.push(milly_plugin_speech::manifest());
    #[cfg(feature = "books")]
    manifests.push(milly_plugin_books::manifest());
    #[cfg(feature = "canvas")]
    manifests.push(milly_plugin_canvas::manifest());
    manifests.push(vim_manifest());
    #[cfg(feature = "git")]
    manifests.push(milly_plugin_git::manifest());
    manifests
}

/// Register the built-in plugins allowed by a vault profile (ADR-0022).
pub fn register_builtins(registry: &mut PluginRegistry, profile: &Plugins) {
    fn add(
        registry: &mut PluginRegistry,
        allowed: bool,
        manifest: Manifest,
        plugin: Box<dyn Plugin>,
    ) {
        if allowed {
            registry
                .register(manifest, plugin)
                .expect("built-in plugin");
        }
    }

    add(
        registry,
        profile.allows("milly.core"),
        core_manifest(),
        Box::new(MillyCore),
    );
    add(
        registry,
        profile.allows(DAILY_PLUGIN_ID),
        daily_manifest(),
        Box::new(DailyNotes),
    );
    #[cfg(feature = "math")]
    add(
        registry,
        profile.allows("milly.math"),
        milly_plugin_math::manifest(),
        Box::new(milly_plugin_math::Math),
    );
    #[cfg(feature = "bases")]
    add(
        registry,
        profile.allows("milly.bases"),
        milly_plugin_bases::manifest(),
        Box::new(milly_plugin_bases::Bases),
    );
    #[cfg(feature = "dataview")]
    add(
        registry,
        profile.allows("milly.dataview"),
        milly_plugin_dataview::manifest(),
        Box::new(milly_plugin_dataview::Dataview),
    );
    #[cfg(feature = "speech")]
    add(
        registry,
        profile.allows("milly.speech"),
        milly_plugin_speech::manifest(),
        Box::new(milly_plugin_speech::Speech),
    );
    #[cfg(feature = "books")]
    add(
        registry,
        profile.allows("milly.books"),
        milly_plugin_books::manifest(),
        Box::new(milly_plugin_books::Books),
    );
    #[cfg(feature = "canvas")]
    add(
        registry,
        profile.allows("milly.canvas"),
        milly_plugin_canvas::manifest(),
        Box::new(milly_plugin_canvas::CanvasPlugin),
    );
    add(
        registry,
        profile.allows(VIM_PLUGIN_ID),
        vim_manifest(),
        Box::new(VimMode),
    );
    #[cfg(feature = "git")]
    add(
        registry,
        profile.allows("milly.git"),
        milly_plugin_git::manifest(),
        Box::new(milly_plugin_git::Git),
    );
}

/// Build built-ins plus vault/dev Lua packs through `milly-plugin-system`,
/// using the host-supplied text measure.
pub fn build_runtime(
    core: Arc<aquilum_core::Core>,
    vault_scope: Option<&Path>,
    fallback_scope: PathBuf,
    profile: &Plugins,
    secrets: &BTreeMap<String, String>,
    dev_folder: Option<&Path>,
    text_measure: Arc<dyn TextMeasure>,
) -> (PluginRuntime, Vec<String>) {
    plugin_runtime::build_runtime(
        RuntimeConfig {
            core,
            vault_scope,
            fallback_scope,
            profile,
            secrets,
            dev_folder,
            builtins: manifests(),
            text_measure,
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
        assert_eq!(
            daily_folder_from(Some(&SettingValue::Text("  ".into()))),
            DAILY_FOLDER_DEFAULT
        );
        assert_eq!(
            daily_folder_from(Some(&SettingValue::Text(" .. / : ".into()))),
            DAILY_FOLDER_DEFAULT
        );
        assert_eq!(
            daily_folder_from(Some(&SettingValue::Text("Journal / 2026 ".into()))),
            "Journal/2026"
        );
        assert_eq!(
            daily_folder_from(Some(&SettingValue::Text("./Journal\\Sub".into()))),
            "Journal/Sub"
        );
        assert_eq!(
            daily_folder_from(Some(&SettingValue::Bool(true))),
            DAILY_FOLDER_DEFAULT
        );
    }

    #[test]
    fn manifests_match_compiled_features_and_reserved_ids() {
        let mut expected = vec!["milly.core", "milly.daily-notes"];
        #[cfg(feature = "math")]
        expected.push("milly.math");
        #[cfg(feature = "bases")]
        expected.push("milly.bases");
        #[cfg(feature = "dataview")]
        expected.push("milly.dataview");
        #[cfg(feature = "speech")]
        expected.push("milly.speech");
        #[cfg(feature = "books")]
        expected.push("milly.books");
        #[cfg(feature = "canvas")]
        expected.push("milly.canvas");
        expected.push("milly.vim");
        #[cfg(feature = "git")]
        expected.push("milly.git");

        let manifests = manifests();
        let ids: Vec<&str> = manifests
            .iter()
            .map(|manifest| manifest.id.as_str())
            .collect();
        assert_eq!(ids, expected);
        assert!(
            manifests
                .iter()
                .all(|manifest| milly_plugin_system::is_builtin_id(&manifest.id))
        );
    }

    #[test]
    fn profile_filter_controls_registered_builtins() {
        let mut registry = PluginRegistry::new();
        register_builtins(&mut registry, &Plugins::default());
        let registered: Vec<&str> = registry.ids().map(|id| id.as_str()).collect();
        assert!(registered.contains(&"milly.core"));
        assert!(registered.contains(&"milly.daily-notes"));
        assert!(
            !registered.contains(&"milly.speech"),
            "speech is opt-in by default"
        );
        assert!(!registered.contains(&"milly.vim"));
        assert!(!registered.contains(&"milly.git"));
        #[cfg(feature = "math")]
        assert!(registered.contains(&"milly.math"));

        let mut profile = Plugins::default();
        profile.disabled.push("milly.core".into());
        let mut registry = PluginRegistry::new();
        register_builtins(&mut registry, &profile);
        assert!(!registry.ids().any(|id| id.as_str() == "milly.core"));
    }
}

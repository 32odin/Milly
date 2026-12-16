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

use crate::plugin_lock::{PluginLock, PluginSource as LockSource};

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

/// Where a plugin came from. The hub uses one page for both kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PluginSource {
    BuiltIn,
    VaultPack,
    Server,
    GitHub,
    /// Loaded from the local developer folder (`plugins.dev_folder`).
    Dev,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GithubInfo {
    pub repo: String,
    pub tag: Option<String>,
    pub commit: Option<String>,
}

/// A read-only snapshot for Settings → Plugins (W7.52). It lists disabled and
/// broken plugins too, so they can be found and enabled or diagnosed.
#[derive(Clone, Debug, PartialEq)]
pub struct PluginInfo {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    pub source: PluginSource,
    pub enabled: bool,
    pub permissions: milly_api::Permissions,
    /// Optional `repo`/`homepage` value from a pack manifest.
    pub repository: Option<String>,
    /// Previous cached version, when rollback is possible.
    pub cached_version: Option<String>,
    /// GitHub source recorded in `plugins.lock`.
    pub github: Option<GithubInfo>,
    pub error: Option<String>,
}

impl PluginInfo {
    pub fn new(id: impl Into<String>, name: impl Into<String>, version: impl Into<String>, source: PluginSource, enabled: bool) -> Self {
        PluginInfo {
            id: id.into(),
            name: name.into(),
            version: version.into(),
            description: String::new(),
            source,
            enabled,
            permissions: milly_api::Permissions::default(),
            repository: None,
            cached_version: None,
            github: None,
            error: None,
        }
    }

    fn from_manifest(manifest: &Manifest, source: PluginSource, enabled: bool) -> Self {
        let mut info = PluginInfo::new(manifest.id.clone(), manifest.name.clone(), manifest.version.clone(), source, enabled);
        info.description = manifest.description.clone().unwrap_or_default();
        info.permissions = manifest.permissions.clone();
        info.repository = manifest.repo.clone().or_else(|| manifest.homepage.clone());
        info
    }

    fn failed(id: impl Into<String>, name: impl Into<String>, source: PluginSource, error: String) -> Self {
        let mut info = PluginInfo::new(id, name, String::new(), source, false);
        info.error = Some(error);
        info
    }

    fn fail(&mut self, error: String) {
        if self.error.as_deref().is_none_or(|known| known == error) {
            self.error = Some(error);
        } else {
            self.error = Some(format!("{}; {}", self.error.as_deref().unwrap_or_default(), error));
        }
        self.enabled = false;
    }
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

struct VaultPack {
    folder: PathBuf,
    id: String,
    manifest: Option<Manifest>,
    error: Option<String>,
}

/// Read one pack folder's manifest without running its script.
fn read_pack(folder: PathBuf) -> VaultPack {
    let path = folder.join("manifest.toml");
    let folder_name = folder
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    match Manifest::load(&path) {
        Ok(manifest) => VaultPack {
            folder,
            id: manifest.id.clone(),
            manifest: Some(manifest),
            error: None,
        },
        Err(error) => VaultPack {
            folder,
            id: folder_name,
            manifest: None,
            error: Some(error.to_string()),
        },
    }
}

fn read_pack_folders(root: &Path) -> Vec<VaultPack> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut folders: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    folders.sort();
    folders.into_iter().map(read_pack).collect()
}

/// Read pack manifests without running their scripts. Disabled and broken packs
/// are included so the hub can show them.
fn vault_packs(scope: &Path) -> Vec<VaultPack> {
    read_pack_folders(&scope.join(crate::vault_profile::FOLDER).join("plugins"))
}

/// Developer source: either the folder itself is one Lua pack (has
/// `manifest.toml`) or it contains pack folders like `.milly/plugins/`.
fn dev_packs(folder: &Path) -> Vec<VaultPack> {
    let folder = folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf());
    if folder.join("manifest.toml").is_file() {
        return vec![read_pack(folder)];
    }
    read_pack_folders(&folder)
}

fn plugin_infos(
    vault_scope: Option<&Path>,
    dev_folder: Option<&Path>,
    profile: &crate::vault_profile::Plugins,
    lock: &PluginLock,
) -> Vec<PluginInfo> {
    let mut infos = builtin_manifests()
        .iter()
        .map(|manifest| PluginInfo::from_manifest(manifest, PluginSource::BuiltIn, profile.allows(&manifest.id)))
        .collect::<Vec<_>>();
    let mut dev_ids: Vec<String> = Vec::new();
    if let Some(folder) = dev_folder {
        for pack in dev_packs(folder) {
            let mut info = match &pack.manifest {
                Some(manifest) => PluginInfo::from_manifest(
                    manifest,
                    PluginSource::Dev,
                    profile.allows(&manifest.id) && pack.error.is_none(),
                ),
                None => PluginInfo::new(
                    pack.id.clone(),
                    pack.id.clone(),
                    String::new(),
                    PluginSource::Dev,
                    false,
                ),
            };
            if let Some(error) = pack.error {
                info.fail(error);
            }
            dev_ids.push(info.id.clone());
            if let Some(known) = infos.iter_mut().find(|known| known.id == info.id) {
                if let Some(error) = info.error {
                    known.fail(error);
                }
            } else {
                infos.push(info);
            }
        }
    }
    let Some(scope) = vault_scope else {
        return infos;
    };
    for pack in vault_packs(scope) {
        // A developer pack with the same id wins over the installed copy.
        if pack
            .manifest
            .as_ref()
            .is_some_and(|manifest| dev_ids.contains(&manifest.id))
        {
            continue;
        }
        let mut info = match &pack.manifest {
            Some(manifest) => {
                let mut info = PluginInfo::from_manifest(
                    manifest,
                    PluginSource::VaultPack,
                    profile.allows(&manifest.id) && pack.error.is_none(),
                );
                if let Some(entry) = lock.plugin.iter().find(|entry| entry.id == manifest.id) {
                    match entry.source {
                        LockSource::Server => info.source = PluginSource::Server,
                        LockSource::GitHub => {
                            info.source = PluginSource::GitHub;
                            let repo = entry.repo.clone().unwrap_or_default();
                            if !repo.is_empty() {
                                info.repository = Some(format!("https://github.com/{repo}"));
                            }
                            info.github = Some(GithubInfo {
                                repo,
                                tag: entry.tag.clone(),
                                commit: entry.commit.clone(),
                            });
                        }
                        LockSource::BuiltIn | LockSource::Vault => {}
                    }
                }
                info
            }
            None => PluginInfo::new(pack.id.clone(), pack.id.clone(), String::new(), PluginSource::VaultPack, false),
        };
        if let Some(error) = pack.error {
            info.fail(error);
        }
        if let Some(known) = infos.iter_mut().find(|known| known.id == info.id) {
            if let Some(error) = info.error {
                known.fail(error);
            }
        } else {
            infos.push(info);
        }
    }
    infos
}

fn apply_errors(infos: &mut Vec<PluginInfo>, errors: Vec<(String, String)>) {
    for (id, error) in errors {
        if let Some(info) = infos.iter_mut().find(|info| info.id == id) {
            info.fail(error);
        } else {
            let source = if is_builtin_id(&id) { PluginSource::BuiltIn } else { PluginSource::VaultPack };
            infos.push(PluginInfo::failed(id.clone(), id, source, error));
        }
    }
}

/// Load portable Lua packs from `<scope>/.milly/plugins/*/`.
///
/// A broken pack is reported and skipped; one bad pack cannot prevent the rest
/// of the vault or the built-ins from loading. The vault profile filters packs
/// by their manifest id, exactly like built-ins. Returns errors keyed by plugin
/// id so the hub can show them next to the affected pack.
fn register_vault_plugins(
    registry: &mut milly_kernel::PluginRegistry,
    scope: &Path,
    profile: &crate::vault_profile::Plugins,
    skip_ids: &[String],
) -> Vec<(String, String)> {
    register_packs(registry, vault_packs(scope), profile, skip_ids)
}

fn register_packs(
    registry: &mut milly_kernel::PluginRegistry,
    packs: Vec<VaultPack>,
    profile: &crate::vault_profile::Plugins,
    skip_ids: &[String],
) -> Vec<(String, String)> {
    let mut errors = Vec::new();
    for pack in packs {
        if pack
            .manifest
            .as_ref()
            .is_some_and(|manifest| skip_ids.contains(&manifest.id))
        {
            continue;
        }
        let Some(manifest) = pack.manifest else {
            let error = pack.error.unwrap_or_else(|| "manifest.toml is missing".into());
            report!("Плагин vault {} не загружен: {error}", pack.folder.display());
            errors.push((pack.id, error));
            continue;
        };
        if is_builtin_id(&manifest.id) {
            // Report the collision under the pack folder, not the reserved id:
            // attaching it to the built-in would mark the built-in as failed.
            let folder = pack.folder.file_name().map_or_else(|| manifest.id.clone(), |name| name.to_string_lossy().into_owned());
            let error = format!("a vault pack cannot use the built-in id {}", manifest.id);
            report!("Плагин vault {} не загружен: {error}", pack.folder.display());
            errors.push((folder, error));
            continue;
        }
        if !profile.allows(&manifest.id) {
            continue;
        }
        let id = manifest.id.clone();
        match milly_kernel::LuaPlugin::load(&pack.folder) {
            Ok(plugin) => {
                if let Err(error) = registry.register(manifest, Box::new(plugin)) {
                    report!("Плагин vault {} не зарегистрирован: {error}", pack.folder.display());
                    errors.push((id, error.to_string()));
                }
            }
            Err(error) => {
                report!("Плагин vault {} не загружен: {error}", pack.folder.display());
                errors.push((id, error.to_string()));
            }
        }
    }
    errors
}

/// A fully built plugin host for one vault. `install_plugins` swaps this in;
/// tests can build one without an `App`.
pub struct PluginRuntime {
    pub registry: milly_kernel::PluginRegistry,
    pub host: milly_kernel::KernelHost,
    /// Every discovered plugin: built-in and vault, enabled and disabled, with
    /// load/activation errors attached.
    pub plugins: Vec<PluginInfo>,
}

/// Build built-ins + vault Lua packs, activate them, publish active plugins
/// with versions and compare the active set with `plugins.lock`. Returns
/// human-readable findings.
pub fn build_runtime(
    core: Arc<aquilum_core::Core>,
    vault_scope: Option<&Path>,
    fallback_scope: PathBuf,
    profile: &crate::vault_profile::Plugins,
    secrets: &std::collections::BTreeMap<String, String>,
    dev_folder: Option<&Path>,
) -> (PluginRuntime, Vec<String>) {
    let scope = vault_scope.map(Path::to_path_buf).unwrap_or(fallback_scope);
    let vault = milly_kernel::KernelVault::new(Arc::clone(&core), scope.clone());
    let mut host = milly_kernel::KernelHost::new(Some(vault));
    host.set_text_measure(Arc::new(crate::text_measure::Native));
    host.replace_secrets(secrets.clone());
    let mut registry = milly_kernel::PluginRegistry::new();
    register_builtins(&mut registry, profile);
    let (lock, lock_error) = PluginLock::load(vault_scope);
    let mut infos = plugin_infos(vault_scope, dev_folder, profile, &lock);
    let dev_ids: Vec<String> = infos
        .iter()
        .filter(|info| info.source == PluginSource::Dev)
        .map(|info| info.id.clone())
        .collect();
    if let Some(folder) = dev_folder {
        apply_errors(
            &mut infos,
            register_packs(&mut registry, dev_packs(folder), profile, &[]),
        );
    }
    if let Some(scope) = vault_scope {
        apply_errors(
            &mut infos,
            register_vault_plugins(&mut registry, scope, profile, &dev_ids),
        );
    }

    let mut findings = Vec::new();
    let (saved, saved_error) = crate::plugin_settings::load(&scope);
    if let Some(error) = saved_error {
        findings.push(error);
    }
    host.seed_plugin_settings(saved);
    let mut active = Vec::new();
    let mut activation_errors = Vec::new();
    for (id, result) in registry.activate(&mut host) {
        match result {
            Ok(()) => {
                let version = registry
                    .manifests()
                    .find(|manifest| manifest.id == id.as_str())
                    .map(|manifest| manifest.version.clone())
                    .unwrap_or_default();
                active.push(milly_api::ActivePlugin::new(id.as_str(), version));
            }
            Err(error) => {
                findings.push(format!("Плагин {id} не активирован: {error}"));
                activation_errors.push((id.as_str().to_owned(), error.to_string()));
            }
        }
    }
    apply_errors(&mut infos, activation_errors);
    let active_versions: Vec<(String, String)> = active
        .iter()
        .map(|plugin| (plugin.id.clone(), plugin.version.clone()))
        .collect();
    host.set_active_plugins(active);

    if vault_scope.is_some() {
        if let Some(error) = lock_error {
            findings.push(format!("plugins.lock не загружен: {error}"));
        }
        findings.extend(lock.drift(&active_versions));
    }
    (PluginRuntime { registry, host, plugins: infos }, findings)
}

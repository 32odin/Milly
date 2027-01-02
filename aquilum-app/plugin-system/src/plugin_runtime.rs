//! Headless plugin runtime builder: built-in manifests supplied by the host,
//! vault/dev Lua packs, activation, active-version publication and lock drift.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use milly_api::{Manifest, TextMeasure};
use crate::is_builtin_id;
use crate::plugin_lock::{PluginLock, PluginSource as LockSource};
use crate::vault_profile::Plugins;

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

impl PluginSource {
    pub fn key(self) -> &'static str {
        match self {
            PluginSource::BuiltIn => "builtin",
            PluginSource::VaultPack => "vault",
            PluginSource::Server => "server",
            PluginSource::GitHub => "github",
            PluginSource::Dev => "dev",
        }
    }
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
    /// Dangerous permissions still waiting for an explicit grant in safe mode.
    pub missing_permissions: Vec<String>,
    /// The profile turns the plugin on, but this device has not been told to
    /// trust the vault, so it does not run.
    pub awaiting_trust: bool,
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
            missing_permissions: Vec::new(),
            awaiting_trust: false,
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

    fn apply_policy(&mut self, profile: &Plugins, manifest: &Manifest) {
        if self.source == PluginSource::BuiltIn {
            return;
        }
        self.missing_permissions = crate::plugin_policy::missing_grants(profile, &manifest.id, &manifest.permissions)
            .into_iter()
            .map(str::to_owned)
            .collect();
    }

    /// Whether running this plugin means running commands the vault brought.
    pub fn runs_vault_code(&self) -> bool {
        runs_vault_code(self.source, &self.permissions)
    }

    /// Keep an enabled plugin inactive until the vault is trusted.
    fn apply_trust(&mut self, trusted: bool) {
        if self.enabled && !trusted && self.runs_vault_code() {
            self.enabled = false;
            self.awaiting_trust = true;
        }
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

/// A plugin runs code the vault brought when the pack lies in the vault, or when
/// it uses git, which executes commands from the vault's `.git/config`.
fn runs_vault_code(source: PluginSource, permissions: &milly_api::Permissions) -> bool {
    permissions.git || !matches!(source, PluginSource::BuiltIn | PluginSource::Dev)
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

fn add_info(infos: &mut Vec<PluginInfo>, info: PluginInfo) {
    if let Some(known) = infos.iter_mut().find(|known| known.id == info.id) {
        if let Some(error) = info.error {
            known.fail(error);
        }
    } else {
        infos.push(info);
    }
}

fn plugin_infos(
    vault_scope: Option<&Path>,
    dev_folder: Option<&Path>,
    profile: &Plugins,
    lock: &PluginLock,
    builtins: &[Manifest],
    trusted: bool,
) -> Vec<PluginInfo> {
    let mut infos = builtins
        .iter()
        .map(|manifest| {
            let mut info = PluginInfo::from_manifest(manifest, PluginSource::BuiltIn, profile.allows(&manifest.id));
            info.apply_trust(trusted);
            info
        })
        .collect::<Vec<_>>();
    let mut dev_ids: Vec<String> = Vec::new();
    if let Some(folder) = dev_folder {
        for pack in dev_packs(folder) {
            let mut info = match &pack.manifest {
                Some(manifest) => {
                    let mut info = PluginInfo::from_manifest(
                        manifest,
                        PluginSource::Dev,
                        profile.allows(&manifest.id) && pack.error.is_none(),
                    );
                    info.apply_policy(profile, manifest);
                    info.apply_trust(trusted);
                    info
                }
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
            add_info(&mut infos, info);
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
                info.apply_policy(profile, manifest);
                info.apply_trust(trusted);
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
        add_info(&mut infos, info);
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
    profile: &Plugins,
    skip_ids: &[String],
    trusted: bool,
) -> Vec<(String, String)> {
    register_packs(registry, vault_packs(scope), PluginSource::VaultPack, profile, skip_ids, trusted)
}

fn register_packs(
    registry: &mut milly_kernel::PluginRegistry,
    packs: Vec<VaultPack>,
    source: PluginSource,
    profile: &Plugins,
    skip_ids: &[String],
    trusted: bool,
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
            eprintln!("Плагин vault {} не загружен: {error}", pack.folder.display());
            errors.push((pack.id, error));
            continue;
        };
        if is_builtin_id(&manifest.id) {
            // Report the collision under the pack folder, not the reserved id:
            // attaching it to the built-in would mark the built-in as failed.
            let folder = pack.folder.file_name().map_or_else(|| manifest.id.clone(), |name| name.to_string_lossy().into_owned());
            let error = format!("a vault pack cannot use the built-in id {}", manifest.id);
            eprintln!("Плагин vault {} не загружен: {error}", pack.folder.display());
            errors.push((folder, error));
            continue;
        }
        if !profile.allows(&manifest.id) || !trusted && runs_vault_code(source, &manifest.permissions) {
            continue;
        }
        if crate::plugin_policy::blocked_by_safe_mode(profile, &manifest.id, &manifest.permissions) {
            continue;
        }
        let id = manifest.id.clone();
        match milly_kernel::LuaPlugin::load(&pack.folder) {
            Ok(plugin) => {
                if let Err(error) = registry.register(manifest, Box::new(plugin)) {
                    eprintln!("Плагин vault {} не зарегистрирован: {error}", pack.folder.display());
                    errors.push((id, error.to_string()));
                }
            }
            Err(error) => {
                eprintln!("Плагин vault {} не загружен: {error}", pack.folder.display());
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

/// Host configuration for one plugin runtime build.
pub struct RuntimeConfig<'a> {
    pub core: Arc<aquilum_core::Core>,
    pub vault_scope: Option<&'a Path>,
    pub fallback_scope: PathBuf,
    pub profile: &'a Plugins,
    /// Whether this device trusts the vault to run its own code and git.
    pub trusted: bool,
    pub secrets: &'a BTreeMap<String, String>,
    pub dev_folder: Option<&'a Path>,
    pub builtins: Vec<Manifest>,
    pub text_measure: Arc<dyn TextMeasure>,
}

/// Build built-in manifests + vault/dev Lua packs, activate them, publish
/// active plugins with versions and compare the active set with `plugins.lock`.
/// Returns human-readable findings.
pub fn build_runtime(
    config: RuntimeConfig<'_>,
    register_builtins: impl FnOnce(&mut milly_kernel::PluginRegistry, &Plugins),
) -> (PluginRuntime, Vec<String>) {
    let RuntimeConfig {
        core,
        vault_scope,
        fallback_scope,
        profile,
        trusted,
        secrets,
        dev_folder,
        builtins,
        text_measure,
    } = config;
    let journal_dir = fallback_scope.clone();
    let scope = vault_scope.map(Path::to_path_buf).unwrap_or(fallback_scope);
    let vault = milly_kernel::KernelVault::new(Arc::clone(&core), scope.clone());
    let mut host = milly_kernel::KernelHost::new(Some(vault));
    host.set_text_measure(text_measure);
    host.replace_secrets(secrets.clone());
    let mut registry = milly_kernel::PluginRegistry::new();
    let (lock, lock_error) = PluginLock::load(vault_scope);
    let mut infos = plugin_infos(vault_scope, dev_folder, profile, &lock, &builtins, trusted);
    let mut builtin_profile = profile.clone();
    builtin_profile
        .disabled
        .extend(infos.iter().filter(|info| info.awaiting_trust).map(|info| info.id.clone()));
    register_builtins(&mut registry, &builtin_profile);
    let dev_ids: Vec<String> = infos
        .iter()
        .filter(|info| info.source == PluginSource::Dev)
        .map(|info| info.id.clone())
        .collect();
    if let Some(folder) = dev_folder {
        apply_errors(
            &mut infos,
            register_packs(&mut registry, dev_packs(folder), PluginSource::Dev, profile, &[], trusted),
        );
    }
    if let Some(scope) = vault_scope {
        apply_errors(
            &mut infos,
            register_vault_plugins(&mut registry, scope, profile, &dev_ids, trusted),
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

    let journal = crate::plugin_journal::PluginJournal::open(&journal_dir);
    for info in &infos {
        if info.source == PluginSource::BuiltIn || !profile.allows(&info.id) {
            continue;
        }
        if info.awaiting_trust {
            findings.push(format!("Плагин {} не запущен: база не отмечена как доверенная", info.id));
            continue;
        }
        if !info.missing_permissions.is_empty() {
            findings.push(format!(
                "Плагин {} не запущен: не подтверждены права {}",
                info.id,
                info.missing_permissions.join(", ")
            ));
            let missing: Vec<&str> = info.missing_permissions.iter().map(String::as_str).collect();
            journal.record(
                &info.id,
                &info.version,
                info.source.key(),
                crate::plugin_journal::PluginJournalEvent::Denied,
                &missing,
                Some("dangerous permissions are not confirmed in safe mode"),
            );
        } else if let Some(error) = &info.error {
            let declared = crate::plugin_policy::permission_ids(&info.permissions);
            journal.record(
                &info.id,
                &info.version,
                info.source.key(),
                crate::plugin_journal::PluginJournalEvent::Failed,
                &declared,
                Some(error),
            );
        }
    }
    for (id, version) in &active_versions {
        let Some(info) = infos.iter().find(|info| &info.id == id) else {
            continue;
        };
        if info.source == PluginSource::BuiltIn {
            continue;
        }
        let declared = crate::plugin_policy::permission_ids(&info.permissions);
        journal.record(
            id,
            version,
            info.source.key(),
            crate::plugin_journal::PluginJournalEvent::Activated,
            &declared,
            None,
        );
    }

    if vault_scope.is_some() {
        if let Some(error) = lock_error {
            findings.push(format!("plugins.lock не загружен: {error}"));
        }
        findings.extend(lock.drift(&active_versions));
    }
    (PluginRuntime { registry, host, plugins: infos }, findings)
}

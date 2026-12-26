//! Per-vault profile (ADR-0022).
//!
//! The file lives inside the vault and travels with it (Syncthing, git, a USB
//! stick). The application itself stays local: nothing here depends on an
//! absolute path, a device id or the app data directory.
//!
//! ```toml
//! [appearance]
//! theme = "light"      # light | dark | night | system
//! accent = "#e05a2b"
//!
//! [plugins]
//! enabled = ["milly.bases", "milly.dataview"]
//! disabled = ["milly.hello"]
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Folder inside the vault that holds Milly's own profile.
pub use crate::VAULT_FOLDER as FOLDER;
/// Profile file name inside [`FOLDER`].
pub const FILE: &str = "vault.toml";

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct VaultProfile {
    #[serde(default)]
    pub appearance: Appearance,
    #[serde(default)]
    pub plugins: Plugins,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Appearance {
    /// `light`, `dark`, `night` or `system`. `None` keeps the app setting.
    #[serde(default)]
    pub theme: Option<String>,
    /// `#rrggbb`. `None` keeps the app setting.
    #[serde(default)]
    pub accent: Option<String>,
    /// Selected CSS snippet names (`.milly/snippets/<name>.css` or read-only
    /// `.obsidian/snippets/<name>.css`), applied in order after the theme.
    #[serde(default)]
    pub snippets: Vec<String>,
}

/// Built-ins that stay off until a vault explicitly opts in.
pub const DEFAULT_OFF: &[&str] = &["milly.speech", "milly.vim", "milly.git"];

/// Whether `id` is a built-in that is disabled by default.
pub fn default_off(id: &str) -> bool {
    DEFAULT_OFF.contains(&id)
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Plugins {
    /// When non-empty, only these plugin ids activate.
    #[serde(default)]
    pub enabled: Vec<String>,
    /// Excluded even when `enabled` is empty.
    #[serde(default)]
    pub disabled: Vec<String>,
    /// Safe mode keeps third-party packs installed but inactive until they
    /// are explicitly enabled and their dangerous permissions are granted.
    /// Older profiles without this key keep the legacy behaviour (`false`).
    #[serde(default)]
    pub safe_mode: bool,
    /// Explicitly granted permission ids per third-party plugin id.
    #[serde(default)]
    pub grants: BTreeMap<String, Vec<String>>,
}

impl Plugins {
    /// Whether the plugin `id` should activate in this vault.
    pub fn allows(&self, id: &str) -> bool {
        if self.disabled.iter().any(|known| known == id) {
            return false;
        }
        if self.safe_mode && !crate::is_builtin_id(id) {
            return self.enabled.iter().any(|known| known == id);
        }
        if !self.enabled.is_empty() {
            return self.enabled.iter().any(|known| known == id);
        }
        !default_off(id)
    }

    /// Whether `plugin` was explicitly granted `permission`.
    pub fn has_grant(&self, plugin: &str, permission: &str) -> bool {
        self.grants
            .get(plugin)
            .is_some_and(|list| list.iter().any(|known| known == permission))
    }

    /// Remember permissions granted after an explicit user confirmation.
    pub fn grant(&mut self, plugin: &str, permissions: &[&str]) {
        let entry = self.grants.entry(plugin.to_owned()).or_default();
        for permission in permissions {
            if !entry.iter().any(|known| known == permission) {
                entry.push((*permission).to_owned());
            }
        }
    }

    /// Ensure `plugin` is in the explicit allowlist and not disabled.
    pub fn enable(&mut self, plugin: &str) {
        self.disabled.retain(|known| known != plugin);
        if !self.enabled.iter().any(|known| known == plugin) {
            self.enabled.push(plugin.to_owned());
        }
    }
}

impl VaultProfile {
    /// Profile written when creating a brand-new vault: safe mode is on.
    pub fn for_new_vault() -> Self {
        Self {
            plugins: Plugins {
                safe_mode: true,
                ..Plugins::default()
            },
            ..Self::default()
        }
    }

    /// Whether `folder` looks like a vault: it carries Milly's own `.milly`
    /// profile or an Obsidian `.obsidian` folder. Used for drag-and-drop.
    pub fn is_vault(folder: &Path) -> bool {
        folder.is_dir() && (folder.join(FOLDER).is_dir() || folder.join(".obsidian").is_dir())
    }

    /// `<scope>/.milly/vault.toml`.
    pub fn path(scope: &Path) -> PathBuf {
        scope.join(FOLDER).join(FILE)
    }

    /// Whether `path` is a profile file (`.../.milly/vault.toml`). Used by the
    /// watcher, which otherwise ignores hidden folders.
    pub fn is_path(path: &Path) -> bool {
        path.file_name().is_some_and(|name| name == FILE)
            && path
                .parent()
                .and_then(Path::file_name)
                .is_some_and(|name| name == FOLDER)
    }

    /// Write the profile atomically inside the vault (ADR-0022). A device
    /// never writes absolute paths here, so the file can travel with the vault.
    pub fn save(&self, scope: &Path) -> Result<(), String> {
        crate::vault_toml::save(&Self::path(scope), self)
    }

    /// Profile used when `vault.toml` cannot be read or parsed: third-party
    /// plugins stay inactive, while built-ins keep their normal defaults.
    pub fn safe_fallback() -> Self {
        Self {
            plugins: Plugins {
                safe_mode: true,
                ..Plugins::default()
            },
            ..Self::default()
        }
    }

    /// Load a vault profile. A missing file means defaults; a malformed or
    /// unreadable file reports the error and falls back to [`Self::safe_fallback`].
    pub fn load(scope: Option<&Path>) -> (Self, Option<String>) {
        let Some(scope) = scope else {
            return (Self::default(), None);
        };
        match crate::vault_toml::load::<Self>(&Self::path(scope)) {
            (profile, None) => (profile, None),
            (_, Some(error)) => (Self::safe_fallback(), Some(error)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(text: &str) -> VaultProfile {
        toml::from_str(text).unwrap()
    }

    #[test]
    fn a_profile_selects_a_theme_and_plugins() {
        let profile = profile(
            r##"
            [appearance]
            theme = "light"
            accent = "#e05a2b"
            snippets = ["focus", "readable"]

            [plugins]
            enabled = ["milly.bases", "milly.dataview"]
            disabled = ["milly.hello"]
            "##,
        );
        assert_eq!(profile.appearance.theme.as_deref(), Some("light"));
        assert_eq!(profile.appearance.accent.as_deref(), Some("#e05a2b"));
        assert_eq!(profile.appearance.snippets, ["focus", "readable"]);
        assert!(profile.plugins.allows("milly.bases"));
        assert!(!profile.plugins.allows("milly.hello"));
        assert!(!profile.plugins.allows("milly.speech"));
    }

    #[test]
    fn without_an_enabled_list_default_on_plugins_run_and_opt_in_ones_stay_off() {
        let default = profile(
            r#"
            [plugins]
            disabled = ["milly.hello"]
            "#,
        );
        assert!(default.plugins.allows("milly.bases"));
        assert!(!default.plugins.allows("milly.hello"));
        assert!(!default.plugins.allows("milly.speech"), "Speech is opt-in by default");
        assert!(!default.plugins.allows("milly.vim"), "Vim mode is opt-in by default");
        assert!(!default.plugins.allows("milly.git"), "Git is opt-in by default");
        let opted_in = profile(
            r#"
            [plugins]
            enabled = ["milly.speech"]
            "#,
        );
        assert!(opted_in.plugins.allows("milly.speech"));
        assert!(!opted_in.plugins.allows("milly.bases"), "an explicit allowlist still restricts plugins");
    }

    #[test]
    fn saving_a_profile_round_trips_the_plugin_selection() {
        let directory = tempfile::tempdir().unwrap();
        let mut profile = VaultProfile::default();
        profile.plugins.disabled.push("milly.hello".into());
        profile.plugins.enabled.push("milly.bases".into());
        profile.save(directory.path()).unwrap();
        let (loaded, error) = VaultProfile::load(Some(directory.path()));
        assert_eq!(error, None);
        assert_eq!(loaded, profile);
        assert!(!directory.path().join(FOLDER).join(".vault.toml.tmp").exists(), "the temp file is gone");
    }

    #[test]
    fn only_a_folder_with_a_vault_marker_counts_for_drag_and_drop() {
        let directory = tempfile::tempdir().unwrap();
        assert!(!VaultProfile::is_vault(directory.path()), "a plain folder is not a vault");
        std::fs::create_dir(directory.path().join(FOLDER)).unwrap();
        assert!(VaultProfile::is_vault(directory.path()), ".milly marks a vault");
        let obsidian = tempfile::tempdir().unwrap();
        std::fs::create_dir(obsidian.path().join(".obsidian")).unwrap();
        assert!(VaultProfile::is_vault(obsidian.path()), ".obsidian marks a vault too");
    }

    #[test]
    fn only_the_profile_file_is_recognised() {
        assert!(VaultProfile::is_path(Path::new("/vault/.milly/vault.toml")));
        assert!(!VaultProfile::is_path(Path::new("/vault/.milly/themes/a/theme.toml")));
        assert!(!VaultProfile::is_path(Path::new("/vault/vault.toml")));
        assert!(!VaultProfile::is_path(Path::new("/vault/.milly")));
    }

    #[test]
    fn a_missing_file_is_the_default_profile() {
        let directory = tempfile::tempdir().unwrap();
        let (profile, error) = VaultProfile::load(Some(directory.path()));
        assert_eq!(profile, VaultProfile::default());
        assert_eq!(error, None);
    }

    #[test]
    fn old_profiles_keep_the_legacy_behaviour_and_grant_defaults() {
        let legacy = profile(
            r#"
            [plugins]
            disabled = ["milly.math"]
            "#,
        );
        assert!(!legacy.plugins.safe_mode);
        assert!(legacy.plugins.grants.is_empty());
        assert!(legacy.plugins.allows("demo.lua"), "legacy vault packs keep loading by default");
        assert!(!legacy.plugins.allows("milly.math"));
    }

    #[test]
    fn safe_mode_keeps_third_party_packs_off_until_enabled_and_granted() {
        let mut safe = VaultProfile::for_new_vault();
        assert!(safe.plugins.safe_mode);
        assert!(safe.plugins.allows("milly.bases"), "built-ins keep their default behaviour");
        assert!(!safe.plugins.allows("demo.lua"), "a fresh vault does not run dropped-in packs");
        safe.plugins.enable("demo.lua");
        assert!(safe.plugins.allows("demo.lua"));
        assert!(!safe.plugins.has_grant("demo.lua", "network"));
        safe.plugins.grant("demo.lua", &["network", "network"]);
        assert_eq!(safe.plugins.grants["demo.lua"], ["network"]);
        let saved = toml::to_string_pretty(&safe).unwrap();
        assert!(saved.contains("safe_mode = true"));
        let round_trip: VaultProfile = toml::from_str(&saved).unwrap();
        assert_eq!(round_trip, safe);
    }

    #[test]
    fn a_broken_file_reports_an_error_and_keeps_safe_mode() {
        let directory = tempfile::tempdir().unwrap();
        let path = VaultProfile::path(directory.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "[appearance\n").unwrap();
        let (profile, error) = VaultProfile::load(Some(directory.path()));
        assert_eq!(profile, VaultProfile::safe_fallback());
        assert!(profile.plugins.safe_mode);
        assert!(profile.plugins.allows("milly.bases"));
        assert!(
            !profile.plugins.allows("demo.lua"),
            "a broken profile must not activate third-party packs"
        );
        assert!(error.unwrap().contains("vault.toml"));
    }
}

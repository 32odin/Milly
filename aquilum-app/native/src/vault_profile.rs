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

use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Folder inside the vault that holds Milly's own profile.
pub const FOLDER: &str = ".milly";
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
}

#[derive(Clone, Debug, Default, Deserialize, Serialize, PartialEq)]
pub struct Plugins {
    /// When non-empty, only these plugin ids activate.
    #[serde(default)]
    pub enabled: Vec<String>,
    /// Excluded even when `enabled` is empty.
    #[serde(default)]
    pub disabled: Vec<String>,
}

impl Plugins {
    /// Whether the built-in plugin `id` should activate in this vault.
    pub fn allows(&self, id: &str) -> bool {
        if self.disabled.iter().any(|known| known == id) {
            return false;
        }
        self.enabled.is_empty() || self.enabled.iter().any(|known| known == id)
    }
}

impl VaultProfile {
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
        let path = Self::path(scope);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
        }
        let text = toml::to_string_pretty(self).map_err(|error| error.to_string())?;
        // `rename` replaces an existing file atomically on both Windows and Unix,
        // so the old profile is never unlinked before the new one is in place.
        let temp = path.with_file_name(format!(".{FILE}.tmp"));
        fs::write(&temp, text).map_err(|error| format!("{}: {error}", temp.display()))?;
        fs::rename(&temp, &path).map_err(|error| format!("{}: {error}", path.display()))
    }

    /// Load a vault profile. A missing file means defaults; a malformed file
    /// returns the error so the caller can report it and keep the defaults.
    pub fn load(scope: Option<&Path>) -> (Self, Option<String>) {
        let Some(scope) = scope else {
            return (Self::default(), None);
        };
        let path = Self::path(scope);
        match fs::read_to_string(&path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(profile) => (profile, None),
                Err(error) => (
                    Self::default(),
                    Some(format!("{}: {error}", path.display())),
                ),
            },
            Err(error) if error.kind() == ErrorKind::NotFound => (Self::default(), None),
            Err(error) => (
                Self::default(),
                Some(format!("{}: {error}", path.display())),
            ),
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

            [plugins]
            enabled = ["milly.bases", "milly.dataview"]
            disabled = ["milly.hello"]
            "##,
        );
        assert_eq!(profile.appearance.theme.as_deref(), Some("light"));
        assert_eq!(profile.appearance.accent.as_deref(), Some("#e05a2b"));
        assert!(profile.plugins.allows("milly.bases"));
        assert!(!profile.plugins.allows("milly.hello"));
        assert!(!profile.plugins.allows("milly.speech"));
    }

    #[test]
    fn without_an_enabled_list_everything_except_disabled_runs() {
        let profile = profile(
            r#"
            [plugins]
            disabled = ["milly.hello"]
            "#,
        );
        assert!(profile.plugins.allows("milly.bases"));
        assert!(!profile.plugins.allows("milly.hello"));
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
    fn a_broken_file_reports_an_error_and_keeps_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = VaultProfile::path(directory.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "[appearance\n").unwrap();
        let (profile, error) = VaultProfile::load(Some(directory.path()));
        assert_eq!(profile, VaultProfile::default());
        assert!(error.unwrap().contains("vault.toml"));
    }
}

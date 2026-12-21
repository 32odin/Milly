//! Read-only vault profile check used to gate plugin-backed MCP tools.
//!
//! The full vault profile lives in `milly-plugin-system`; `aquilum-core` sits
//! below it, so MCP only mirrors the `[plugins]` activation rules from
//! `.milly/vault.toml` and fails closed on a malformed profile.

use serde::Deserialize;
use std::path::Path;

const FOLDER: &str = ".milly";
const FILE: &str = "vault.toml";

/// Built-in plugin ids, matching `milly_plugin_system::is_builtin_id`.
const BUILTINS: &[&str] = &[
    "milly.core",
    "milly.daily-notes",
    "milly.hello",
    "milly.mermaid",
    "milly.math",
    "milly.bases",
    "milly.dataview",
    "milly.speech",
    "milly.books",
    "milly.canvas",
];

/// Built-ins that stay off until a vault explicitly opts in.
const DEFAULT_OFF: &[&str] = &["milly.speech"];

#[derive(Default, Deserialize)]
struct Profile {
    #[serde(default)]
    plugins: Plugins,
}

#[derive(Default, Deserialize)]
struct Plugins {
    #[serde(default)]
    enabled: Vec<String>,
    #[serde(default)]
    disabled: Vec<String>,
    #[serde(default)]
    safe_mode: bool,
}

impl Plugins {
    fn allows(&self, id: &str) -> bool {
        if self.disabled.iter().any(|known| known == id) {
            return false;
        }
        if self.safe_mode && !BUILTINS.contains(&id) {
            return self.enabled.iter().any(|known| known == id);
        }
        if !self.enabled.is_empty() {
            return self.enabled.iter().any(|known| known == id);
        }
        !DEFAULT_OFF.contains(&id)
    }
}

/// Whether plugin `id` is active in the vault at `root`.
pub fn allows_plugin(root: &Path, id: &str) -> Result<bool, String> {
    let path = root.join(FOLDER).join(FILE);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Ok(Plugins::default().allows(id));
        }
        Err(error) => {
            return Err(format!(
                "Не удалось прочитать профиль базы знаний {}: {error}",
                path.display()
            ));
        }
    };
    let profile: Profile = toml::from_str(&text)
        .map_err(|error| format!("Ошибка профиля базы знаний {}: {error}", path.display()))?;
    Ok(profile.plugins.allows(id))
}

#[cfg(test)]
mod tests {
    use super::allows_plugin;
    use std::fs;

    fn vault_with(profile: &str) -> tempfile::TempDir {
        let directory = tempfile::tempdir().unwrap();
        fs::create_dir_all(directory.path().join(".milly")).unwrap();
        fs::write(directory.path().join(".milly/vault.toml"), profile).unwrap();
        directory
    }

    #[test]
    fn a_missing_profile_uses_defaults() {
        let directory = tempfile::tempdir().unwrap();
        assert!(allows_plugin(directory.path(), "milly.canvas").unwrap());
        assert!(allows_plugin(directory.path(), "milly.bases").unwrap());
        assert!(!allows_plugin(directory.path(), "milly.speech").unwrap());
    }

    #[test]
    fn disabled_and_explicit_allowlists_are_respected() {
        let directory = vault_with("[plugins]\ndisabled = [\"milly.canvas\"]\n");
        assert!(!allows_plugin(directory.path(), "milly.canvas").unwrap());
        assert!(allows_plugin(directory.path(), "milly.bases").unwrap());

        let directory = vault_with("[plugins]\nenabled = [\"milly.bases\"]\n");
        assert!(allows_plugin(directory.path(), "milly.bases").unwrap());
        assert!(!allows_plugin(directory.path(), "milly.canvas").unwrap());
    }

    #[test]
    fn safe_mode_keeps_third_party_packs_off_until_enabled() {
        let directory = vault_with("[plugins]\nsafe_mode = true\n");
        assert!(!allows_plugin(directory.path(), "demo.pack").unwrap());
        assert!(
            allows_plugin(directory.path(), "milly.canvas").unwrap(),
            "built-ins keep their default behaviour"
        );

        let directory = vault_with("[plugins]\nsafe_mode = true\nenabled = [\"demo.pack\"]\n");
        assert!(allows_plugin(directory.path(), "demo.pack").unwrap());
        assert!(!allows_plugin(directory.path(), "other.pack").unwrap());
    }

    #[test]
    fn a_malformed_profile_fails_closed() {
        let directory = vault_with("[plugins\n");
        assert!(allows_plugin(directory.path(), "milly.canvas").is_err());
    }
}

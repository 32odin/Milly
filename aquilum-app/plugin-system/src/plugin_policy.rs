//! Plugin permission policy shared by the runtime, installers and UI.
//!
//! Permissions are declared in `manifest.toml`. In safe mode every third-party
//! plugin must be explicitly enabled and every dangerous permission it requests
//! must be granted after a user confirmation stored in `vault.toml`.

use milly_api::Permissions;

use crate::vault_profile::Plugins;

/// Permission ids in the stable display order.
pub const PERMISSION_IDS: [&str; 6] = [
    "vault_read",
    "vault_write",
    "network",
    "filesystem",
    "microphone",
    "git",
];

/// Permissions that change the vault or reach outside it and therefore need
/// an explicit confirmation before a third-party plugin may use them.
pub const DANGEROUS_PERMISSIONS: [&str; 5] = ["vault_write", "network", "filesystem", "microphone", "git"];

pub fn has_permission(permissions: &Permissions, id: &str) -> bool {
    match id {
        "vault_read" => permissions.vault_read,
        "vault_write" => permissions.vault_write,
        "network" => permissions.network,
        "filesystem" => permissions.filesystem,
        "microphone" => permissions.microphone,
        "git" => permissions.git,
        _ => false,
    }
}

/// Permission ids declared by `permissions`, in the stable display order.
pub fn permission_ids(permissions: &Permissions) -> Vec<&'static str> {
    PERMISSION_IDS
        .iter()
        .copied()
        .filter(|id| has_permission(permissions, id))
        .collect()
}

/// Declared dangerous permission ids, in the stable display order.
pub fn dangerous_ids(permissions: &Permissions) -> Vec<&'static str> {
    DANGEROUS_PERMISSIONS
        .iter()
        .copied()
        .filter(|id| has_permission(permissions, id))
        .collect()
}

/// Dangerous permissions that are new compared with `installed`.
pub fn added_dangerous(installed: &Permissions, new: &Permissions) -> Vec<&'static str> {
    DANGEROUS_PERMISSIONS
        .iter()
        .copied()
        .filter(|id| has_permission(new, id) && !has_permission(installed, id))
        .collect()
}

/// Dangerous permissions requested by a newly installed plugin.
pub fn install_confirmation_permissions(permissions: &Permissions) -> Vec<&'static str> {
    dangerous_ids(permissions)
}

/// Dangerous permissions an installed plugin still needs granted in safe mode.
pub fn missing_grants<'a>(
    profile: &Plugins,
    plugin: &str,
    permissions: &Permissions,
) -> Vec<&'static str> {
    if !profile.safe_mode || crate::is_builtin_id(plugin) {
        return Vec::new();
    }
    DANGEROUS_PERMISSIONS
        .iter()
        .copied()
        .filter(|id| has_permission(permissions, id) && !profile.has_grant(plugin, id))
        .collect()
}

pub fn blocked_by_safe_mode(profile: &Plugins, plugin: &str, permissions: &Permissions) -> bool {
    !missing_grants(profile, plugin, permissions).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::Manifest;

    fn permissions(text: &str) -> Permissions {
        Manifest::parse(&format!(
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"1.0.0\"\napi_version = 1\n\n[permissions]\n{text}"
        ))
        .unwrap()
        .permissions
    }

    #[test]
    fn dangerous_permissions_are_listed_in_stable_order() {
        let declared = permissions(
            "vault_read = true\nvault_write = true\nnetwork = true\nfilesystem = true\nmicrophone = true\ngit = true\n",
        );
        assert_eq!(
            permission_ids(&declared),
            [
                "vault_read",
                "vault_write",
                "network",
                "filesystem",
                "microphone",
                "git"
            ]
        );
        assert_eq!(
            dangerous_ids(&declared),
            ["vault_write", "network", "filesystem", "microphone", "git"]
        );
    }

    #[test]
    fn safe_mode_requires_grants_only_for_dangerous_permissions() {
        let declared = permissions("vault_read = true\nnetwork = true\n");
        let legacy = Plugins::default();
        assert!(missing_grants(&legacy, "demo.lua", &declared).is_empty());

        let mut safe = Plugins {
            safe_mode: true,
            ..Plugins::default()
        };
        safe.enable("demo.lua");
        assert_eq!(missing_grants(&safe, "demo.lua", &declared), ["network"]);
        safe.grant("demo.lua", &["network"]);
        assert!(missing_grants(&safe, "demo.lua", &declared).is_empty());
        assert!(missing_grants(&safe, "milly.bases", &declared).is_empty());
    }

    #[test]
    fn update_diff_names_only_newly_added_dangerous_permissions() {
        let old = permissions("vault_read = true\nnetwork = true\n");
        let new = permissions(
            "vault_read = true\nvault_write = true\nnetwork = true\nmicrophone = true\n",
        );
        assert_eq!(added_dangerous(&old, &new), ["vault_write", "microphone"]);
        assert_eq!(added_dangerous(&new, &new), Vec::<&str>::new());
    }
}

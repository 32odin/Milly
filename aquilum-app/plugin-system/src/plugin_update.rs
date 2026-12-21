//! Permission diff for GitHub plugin updates.
//!
//! When a release replaces an installed plugin, the update preview shows
//! which permissions the new manifest adds or drops.

use milly_api::Manifest;

use crate::plugin_runtime::PluginInfo;
pub use crate::plugin_policy::PERMISSION_IDS;

/// Permissions the new manifest requests that the installed plugin does not
/// have.
pub fn added_permissions(installed: &PluginInfo, new: &Manifest) -> Vec<&'static str> {
    PERMISSION_IDS
        .iter()
        .copied()
        .filter(|id| has(&new.permissions, id) && !has(&installed.permissions, id))
        .collect()
}

/// Permissions the installed plugin has that the new manifest does not
/// request.
pub fn removed_permissions(installed: &PluginInfo, new: &Manifest) -> Vec<&'static str> {
    PERMISSION_IDS
        .iter()
        .copied()
        .filter(|id| has(&installed.permissions, id) && !has(&new.permissions, id))
        .collect()
}

fn has(permissions: &milly_api::Permissions, id: &str) -> bool {
    crate::plugin_policy::has_permission(permissions, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::plugin_runtime::PluginSource;

    fn manifest(permissions: &str) -> Manifest {
        Manifest::parse(&format!(
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"2.0.0\"\napi_version = 1\n\n[permissions]\n{permissions}"
        ))
        .expect("valid manifest")
    }

    #[test]
    fn reports_added_and_removed_permissions_in_stable_order() {
        let mut installed =
            PluginInfo::new("demo.lua", "Demo", "1.0.0", PluginSource::VaultPack, true);
        installed.permissions.vault_read = true;
        installed.permissions.network = true;
        let new = manifest(
            "vault_read = true\nvault_write = true\nnetwork = false\nfilesystem = true\nmicrophone = false\n",
        );
        assert_eq!(
            added_permissions(&installed, &new),
            ["vault_write", "filesystem"]
        );
        assert_eq!(removed_permissions(&installed, &new), ["network"]);
    }

    #[test]
    fn identical_permissions_produce_no_diff() {
        let mut installed =
            PluginInfo::new("demo.lua", "Demo", "1.0.0", PluginSource::VaultPack, true);
        installed.permissions.vault_write = true;
        let new = manifest(
            "vault_read = false\nvault_write = true\nnetwork = false\nfilesystem = false\nmicrophone = false\n",
        );
        assert!(added_permissions(&installed, &new).is_empty());
        assert!(removed_permissions(&installed, &new).is_empty());
    }
}

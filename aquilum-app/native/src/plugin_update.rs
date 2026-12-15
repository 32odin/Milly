//! Update diff for GitHub plugin updates (W7.57 part 2).
//!
//! When a release replaces an installed plugin, the update preview shows
//! which permissions the new manifest adds or drops.

use crate::plugins::PluginInfo;
use milly_api::{Manifest, Permissions};

/// Permission ids in a stable order.
pub const PERMISSION_IDS: [&str; 5] = [
    "vault_read",
    "vault_write",
    "network",
    "filesystem",
    "microphone",
];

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

fn has(permissions: &Permissions, id: &str) -> bool {
    match id {
        "vault_read" => permissions.vault_read,
        "vault_write" => permissions.vault_write,
        "network" => permissions.network,
        "filesystem" => permissions.filesystem,
        "microphone" => permissions.microphone,
        _ => false,
    }
}

/// Human label for a permission id (used in the update confirmation text).
pub fn permission_label(id: &str) -> String {
    match id {
        "vault_read" => crate::i18n::t("settings.plugins.permission.vaultRead"),
        "vault_write" => crate::i18n::t("settings.plugins.permission.vaultWrite"),
        "network" => crate::i18n::t("settings.plugins.permission.network"),
        "filesystem" => crate::i18n::t("settings.plugins.permission.filesystem"),
        "microphone" => crate::i18n::t("settings.plugins.permission.microphone"),
        _ => id.to_owned(),
    }
}

/// Labels of permission ids, joined with " · ".
pub fn labels(ids: &[&'static str]) -> String {
    ids.iter()
        .map(|id| permission_label(id))
        .collect::<Vec<_>>()
        .join(" · ")
}

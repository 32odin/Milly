//! Native adapter for plugin update permission diffs.
//!
//! The pure permission diff lives in `milly-plugin-system`; localized labels
//! and UI formatting stay here.

pub use milly_plugin_system::plugin_update::{added_permissions, removed_permissions};

/// Human label for a permission id (used in the update confirmation text).
pub fn permission_label(id: &str) -> String {
    match id {
        "vault_read" => crate::i18n::t("settings.plugins.permission.vaultRead"),
        "vault_write" => crate::i18n::t("settings.plugins.permission.vaultWrite"),
        "network" => crate::i18n::t("settings.plugins.permission.network"),
        "filesystem" => crate::i18n::t("settings.plugins.permission.filesystem"),
        "microphone" => crate::i18n::t("settings.plugins.permission.microphone"),
        "git" => crate::i18n::t("settings.plugins.permission.git"),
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

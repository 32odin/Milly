//! Thin adapter: built-in manifests/implementation live in `milly-builtins`
//! and runtime lifecycle, lock/settings persistence and metadata types live in
//! `milly-plugin-system`. This module only supplies the native text measure.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub use milly_builtins::daily_folder_from;
pub(crate) use milly_builtins::{
    DAILY_FOLDER_DEFAULT, DAILY_FOLDER_KEY, DAILY_OPEN_COMMAND, DAILY_PLUGIN_ID,
};

pub use milly_plugin_system::plugin_journal::{
    PluginJournal, PluginJournalEntry, PluginJournalEvent,
};
pub use milly_plugin_system::plugin_policy::{
    added_dangerous, dangerous_ids, install_confirmation_permissions, missing_grants,
};
#[cfg(test)]
pub use milly_plugin_system::plugin_runtime::GithubInfo;
pub use milly_plugin_system::plugin_runtime::{PluginInfo, PluginRuntime, PluginSource};

/// Build built-ins plus vault/dev Lua packs through `milly-plugin-system`,
/// using the native text measure.
pub fn build_runtime(
    core: Arc<aquilum_core::Core>,
    vault_scope: Option<&Path>,
    fallback_scope: PathBuf,
    profile: &crate::vault_profile::Plugins,
    secrets: &BTreeMap<String, String>,
    dev_folder: Option<&Path>,
) -> (PluginRuntime, Vec<String>) {
    milly_builtins::build_runtime(
        core,
        vault_scope,
        fallback_scope,
        profile,
        secrets,
        dev_folder,
        Arc::new(crate::text_measure::Native),
    )
}

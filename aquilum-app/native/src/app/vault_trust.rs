//! Asking whether this device trusts the open vault (ADR-0024): packs from the
//! vault and git stay inactive until the user agrees.

use std::path::Path;

use masonry::app::RenderRoot;
use milly_plugin_system::vault_trust;

use super::App;
use super::confirm::Confirmed;
use crate::i18n::{t, t_with};
use crate::plugins::PluginInfo;
use crate::ui::dialog::DialogIds;

/// Plugin names shown in the question; names come from the vault, so both their
/// number and their length are limited.
const NAMES: usize = 5;
const NAME_CHARS: usize = 40;

fn names(plugins: &[&PluginInfo]) -> String {
    let mut names: Vec<String> = plugins
        .iter()
        .take(NAMES)
        .map(|plugin| plugin.name.chars().filter(|char| !char.is_control()).take(NAME_CHARS).collect())
        .collect();
    if plugins.len() > NAMES {
        names.push(format!("+{}", plugins.len() - NAMES));
    }
    names.join(", ")
}

impl App {
    /// Whether code from the open vault may run. Without a vault there is none.
    pub(in crate::app) fn vault_is_trusted(&self) -> bool {
        self.workspace
            .root
            .folder()
            .is_none_or(|vault| vault_trust::is_trusted(&self.workspace.data_dir, vault))
    }

    fn vault_trust_text(&self, plugins: &[&PluginInfo]) -> String {
        t_with("workspaces.trustDescription", &[("plugins", &names(plugins))])
    }

    /// Ask once per vault, and only when something is waiting for the answer.
    pub(in crate::app) fn present_vault_trust(&mut self, root: &mut RenderRoot) {
        if self.settings_only || self.popup.is_some() {
            return;
        }
        let waiting: Vec<&PluginInfo> = self.installed_plugins.iter().filter(|plugin| plugin.awaiting_trust).collect();
        let Some(vault) = self.workspace.root.folder().map(Path::to_path_buf) else { return };
        if waiting.is_empty() || vault_trust::answer(&self.workspace.data_dir, &vault).is_some() {
            return;
        }
        let description = self.vault_trust_text(&waiting);
        self.ask_danger(
            root,
            Confirmed::TrustVault(vault),
            &t("workspaces.trustTitle"),
            &description,
            &t("workspaces.trustDecline"),
            &t("workspaces.trustAccept"),
        );
    }

    /// The question for turning on one plugin from Settings in a vault that is
    /// not trusted yet; `None` when the plugin does not need trust.
    pub(in crate::app) fn ask_plugin_trust(&self, root: &mut RenderRoot, index: usize) -> Option<DialogIds> {
        let plugin = self.installed_plugins.get(index)?;
        if self.vault_is_trusted() || !plugin.runs_vault_code() {
            return None;
        }
        Some(super::confirm::add_confirm_dialog(
            root,
            &t("workspaces.trustTitle"),
            &self.vault_trust_text(&[plugin]),
            &t("workspaces.trustDecline"),
            &t("workspaces.trustAccept"),
        ))
    }

    /// Store the answer on this device. Other windows of the vault rebuild
    /// their plugins from the same event as after a profile change.
    pub(in crate::app) fn answer_vault_trust(&mut self, vault: &Path, trusted: bool) {
        if let Err(error) = vault_trust::remember(&self.workspace.data_dir, vault, trusted) {
            report!("решение о доверии к базе не сохранено: {error}");
            self.queue_fail(error);
            return;
        }
        let vault = aquilum_core::search::paths::canonical_path(vault);
        let profile = crate::vault_profile::VaultProfile::path(&vault);
        self.workspace
            .core
            .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![profile.to_string_lossy().into_owned()]));
    }
}

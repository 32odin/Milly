use std::path::PathBuf;

use aquilum_core::search::paths::canonical_path;
use masonry::app::RenderRoot;

use super::super::{App, Outcome, Popup};
use crate::i18n::t_with;
use crate::session::Session;
use crate::tabs::Tabs;
use crate::ui::file_tree::FileTree;

impl App {
    pub(in crate::app) fn switch_workspace(&mut self, root: &mut RenderRoot, path: PathBuf) -> Outcome {
        let path = canonical_path(&path);
        let readable = crate::system::readable(&path);
        let opened = readable && path.is_dir() && self.workspace.core.ui_state.resolve_workspace(&path.to_string_lossy(), crate::dates::now_ms()).is_ok();
        if !opened {
            report!("база {} не открыта", path.display());
            let error = t_with(if readable { "workspaces.openFailed" } else { "workspaces.noAccess" }, &[("path", &path.to_string_lossy())]);
            if matches!(self.popup, Some(Popup::Workspaces(_))) || self.tree.root().is_some() {
                self.show_workspaces(root, Some(error));
            } else {
                self.vault_error = Some(error);
                self.replace_root(root);
                self.show_active(root);
            }
            return Outcome::default();
        }
        self.close_workspaces(root);
        if self.is_current(&path) {
            return Outcome::default();
        }
        self.load_vault(root, Some(path));
        Outcome { title: true, ..Outcome::default() }
    }

    pub(in crate::app) fn load_vault(&mut self, root: &mut RenderRoot, path: Option<PathBuf>) {
        let scope = match path {
            Some(path) => crate::workspace::Root::Vault(path),
            None => crate::workspace::Root::Empty,
        };
        self.load_scope(root, scope);
        self.show_active(root);
    }

    /// Replace the workspace scope and rebuild everything that depends on it.
    ///
    /// Callers decide what to show next: `load_vault` shows the active tab,
    /// while "Open file…" opens the picked note.
    pub(in crate::app) fn load_scope(&mut self, root: &mut RenderRoot, scope: crate::workspace::Root) {
        self.close_reader(root);
        self.leave_note(root);
        if let Some(session) = &mut self.session {
            session.save(&self.workspace.core, &mut self.tabs);
        }
        self.release_index();
        self.workspace.root = scope;
        let (profile, error) =
            crate::vault_profile::VaultProfile::load(self.workspace.root.folder());
        self.vault_profile = profile;
        if let Some(error) = error {
            report!("Профиль vault не загружен: {error}");
        }
        let (theme, snippets, theme_error) = crate::vault_theme::load_with_snippets(
            self.workspace.root.folder(),
            &self.vault_profile.appearance,
        );
        self.vault_theme = theme;
        self.vault_snippets = snippets;
        if let Some(error) = theme_error {
            report!("Тема vault не загружена: {error}");
        }
        self.install_plugins();
        let workspace_path = self.workspace.root.folder().map(|root| root.display().to_string());
        self.plugin_host.emit(milly_api::EventKind::WorkspaceChanged, workspace_path);
        self.files_undo = crate::file_ops::Journal::default();
        self.seen_syncthing_conflicts.clear();
        self.tree.keep_offset();
        self.tree = FileTree::new(self.workspace.root.clone(), &self.workspace.data_dir, std::sync::Arc::clone(&self.workspace.wake));
        self.scan_syncthing_conflicts();
        self.navigation = crate::navigation::Navigation::load(&self.workspace.data_dir, self.workspace.root.folder());
        let session_root = matches!(&self.workspace.root, crate::workspace::Root::Vault(_)).then(|| self.workspace.root.folder()).flatten();
        (self.session, self.tabs) = match session_root.and_then(|path| Session::open(&self.workspace.core, path, &self.window_id)) {
            Some((session, tabs)) => (Some(session), tabs),
            None => (None, Tabs::default()),
        };
        self.text = crop::Rope::new();
        self.vault_error = None;
        self.renaming_tab = None;
        self.rename_field = None;
        self.forget(super::super::Moment::Vault, root);
        self.start_index();
        self.refresh_home();
        self.cleanup_retention();
        self.replace_root(root);
        self.present_vault_trust(root);
    }
}

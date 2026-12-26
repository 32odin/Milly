//! Choosing where a requested vault opens: this window or a new one.
//!
//! Desktop windows that already show a vault ask before replacing their scope;
//! empty windows open the first vault directly, compact layouts and Android
//! stay in the current window, and a vault already visible in another window is
//! focused instead of duplicated (ADR-0026).

use std::path::{Path, PathBuf};

use aquilum_core::search::paths::{canonical_path, same_path};
use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::super::{App, Outcome, Popup, WindowCommand};
use crate::i18n::{t, t_with};
use crate::ui::dialog::{ChoiceAnswer, ChoiceDialog, ChoiceIds};

pub(in crate::app) struct OpenVaultChoice {
    pub layer: WidgetId,
    pub ids: ChoiceIds,
    pub path: PathBuf,
    pub cloud: bool,
    pub previous: Option<Box<Popup>>,
    previous_focus: Option<WidgetId>,
}

pub(in crate::app) fn vault_choice_needed(has_vault: bool, desktop: bool, compact: bool) -> bool {
    has_vault && desktop && !compact
}

fn vault_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| path.display().to_string())
}

impl App {
    fn other_window_with_vault(&self, path: &Path) -> Option<String> {
        self.window_entries().into_iter().find_map(|entry| {
            (entry.id != self.window_id && entry.path.as_deref().is_some_and(|open| same_path(open, path))).then_some(entry.id)
        })
    }

    fn ask_open_vault(&mut self, root: &mut RenderRoot, path: PathBuf, cloud: bool) {
        let previous_focus = root.focused_widget();
        let previous = self.popup.take();
        let name = vault_name(&path);
        let title = t("workspaces.openChoiceTitle");
        let description = t_with("workspaces.openChoiceDescription", &[("name", &name)]);
        let (dialog, ids) = ChoiceDialog::new(
            &title,
            &description,
            &t("common.cancel"),
            &t("workspaces.openHere"),
            &t("workspaces.openInNewWindow"),
        );
        let layer = ids.layer;
        let cancel = ids.cancel();
        root.add_layer(dialog, Point::ORIGIN);
        root.focus_on(Some(cancel));
        self.popup = Some(Popup::OpenVault(OpenVaultChoice {
            layer,
            ids,
            path,
            cloud,
            previous: previous.map(Box::new),
            previous_focus,
        }));
    }

    fn prepare_cloud_vault(&mut self, root: &mut RenderRoot, path: &Path) -> bool {
        if let Err(error) = std::fs::create_dir_all(path) {
            report!("папка базы {} не создана: {error}", path.display());
            self.fail(root, &error);
            return false;
        }
        let _ = self
            .workspace
            .core
            .ui_state
            .resolve_workspace(&path.to_string_lossy(), crate::dates::now_ms());
        true
    }

    fn open_vault_now(&mut self, root: &mut RenderRoot, path: PathBuf, cloud: bool) -> Outcome {
        if cloud {
            if !self.prepare_cloud_vault(root, &path) {
                return Outcome::default();
            }
            let outcome = self.switch_workspace(root, path.clone());
            if self.is_current(&path) {
                self.update_sync(&path, |sync| sync.enabled = true);
            }
            outcome
        } else {
            self.switch_workspace(root, path)
        }
    }

    fn open_vault_new_window(&mut self, root: &mut RenderRoot, path: PathBuf, cloud: bool) -> Outcome {
        if cloud {
            if !self.prepare_cloud_vault(root, &path) {
                return Outcome::default();
            }
            self.update_sync(&path, |sync| sync.enabled = true);
        }
        Outcome {
            new_window: vec![path],
            ..Outcome::default()
        }
    }

    fn close_choice_on_switch(&mut self, root: &mut RenderRoot, state: OpenVaultChoice) -> (PathBuf, bool) {
        crate::ui::dialog::close(root, state.layer);
        self.popup = state.previous.map(|previous| *previous);
        if matches!(self.popup, Some(Popup::Workspaces(_))) {
            self.close_workspaces(root);
        }
        (state.path, state.cloud)
    }

    fn restore_choice_previous(&mut self, root: &mut RenderRoot, state: OpenVaultChoice) {
        crate::ui::dialog::close(root, state.layer);
        self.popup = state.previous.map(|previous| *previous);
        if let Some(Popup::Workspaces(workspaces)) = self.popup.as_ref() {
            if let Some(layer) = workspaces.modal_layer() {
                root.focus_on(Some(layer));
            }
        } else if let Some(focus) = state.previous_focus
            && root.has_widget(focus)
        {
            root.focus_on(Some(focus));
        }
    }

    /// Open a vault chosen through the workspace list, folder picker, cloud
    /// list or drag-and-drop, asking where to place it when the current window
    /// already shows another vault.
    pub(in crate::app) fn request_open_vault(&mut self, root: &mut RenderRoot, path: PathBuf, cloud: bool) -> Outcome {
        let path = canonical_path(&path);
        if self.is_current(&path) {
            self.close_workspaces(root);
            if cloud {
                self.update_sync(&path, |sync| sync.enabled = true);
            }
            return Outcome::default();
        }
        if let Some(target) = self.other_window_with_vault(&path) {
            self.close_workspaces(root);
            let name = vault_name(&path);
            self.notify_info(root, t_with("workspaces.alreadyOpen", &[("name", &name)]));
            return Outcome {
                window: Some(WindowCommand::Focus(target)),
                ..Outcome::default()
            };
        }
        if !cloud {
            let readable = crate::system::readable(&path);
            if !readable || !path.is_dir() {
                return self.switch_workspace(root, path);
            }
        }
        if vault_choice_needed(self.tree.root().is_some(), crate::system::DESKTOP, self.compact()) {
            self.ask_open_vault(root, path, cloud);
            return Outcome::default();
        }
        self.open_vault_now(root, path, cloud)
    }

    pub(crate) fn open_dropped_vault(&mut self, root: &mut RenderRoot, path: PathBuf) -> Outcome {
        self.request_open_vault(root, path, false)
    }

    pub(in crate::app) fn on_open_vault_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Outcome {
        let Some(Popup::OpenVault(mut state)) = self.popup.take_if(|popup| matches!(popup, Popup::OpenVault(_))) else {
            return Outcome::default();
        };
        let Some(answer) = state.ids.answer(id, action) else {
            self.popup = Some(Popup::OpenVault(state));
            return Outcome::default();
        };
        match answer {
            ChoiceAnswer::Cancel => {
                self.restore_choice_previous(root, state);
                Outcome::default()
            }
            ChoiceAnswer::Primary => {
                let (path, cloud) = self.close_choice_on_switch(root, state);
                self.open_vault_now(root, path, cloud)
            }
            ChoiceAnswer::Alternate => {
                let (path, cloud) = self.close_choice_on_switch(root, state);
                self.open_vault_new_window(root, path, cloud)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_non_empty_desktop_window_asks_where_to_open_a_vault() {
        assert!(vault_choice_needed(true, true, false));
        assert!(!vault_choice_needed(false, true, false), "first vault opens directly");
        assert!(!vault_choice_needed(true, true, true), "compact stays in the current window");
        assert!(!vault_choice_needed(true, false, false), "Android stays in the current window");
    }
}

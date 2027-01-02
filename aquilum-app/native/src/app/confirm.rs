use std::path::{Path, PathBuf};

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::{App, Popup};
use crate::file_ops;
use crate::i18n::{t, t_with};
use crate::ui::dialog::{ConfirmDialog, DialogAnswer, DialogIds, InfoDialog, InfoIds};
use crate::ui::settings::schema::ConfirmKind;

pub(in crate::app) struct AnsweredConfirm {
    pub layer: WidgetId,
    pub kind: ConfirmKind,
    pub answer: DialogAnswer,
}

pub(in crate::app) enum ConfirmPoll {
    Idle,
    Pending,
    Answered(AnsweredConfirm),
}

/// Add a shared danger confirmation layer and return its ids so the caller can
/// bind it in Settings, Extensions or a standalone popup.
pub(in crate::app) fn add_confirm_dialog(
    root: &mut RenderRoot,
    title: &str,
    description: &str,
    cancel: &str,
    confirm: &str,
) -> DialogIds {
    let (layer, ids) = ConfirmDialog::danger(title, description, cancel, confirm);
    root.add_layer(layer, Point::ORIGIN);
    root.focus_on(Some(ids.cancel()));
    ids
}

/// Route one action through an optional confirmation slot without duplicating
/// the take/answer/reinsert protocol in every dialog host.
pub(in crate::app) fn poll_confirm(
    slot: &mut Option<(DialogIds, ConfirmKind)>,
    id: WidgetId,
    action: &ErasedAction,
) -> ConfirmPoll {
    let Some((confirm, kind)) = slot.take() else {
        return ConfirmPoll::Idle;
    };
    let Some(answer) = confirm.answer(id, action) else {
        *slot = Some((confirm, kind));
        return ConfirmPoll::Pending;
    };
    ConfirmPoll::Answered(AnsweredConfirm {
        layer: confirm.layer,
        kind,
        answer,
    })
}

pub(in crate::app) enum Confirmed {
    Delete(Vec<PathBuf>),
    ResetGraph,
    ManualUpdate(String),
    ExportPdf,
    ExportHtml,
    ExportDocx,
    TransferFailed(PathBuf, crate::transfer::TransferMode),
    TransferPlan {
        note: PathBuf,
        vault: PathBuf,
        mode: crate::transfer::TransferMode,
        plan: crate::transfer::TransferPlan,
    },
    McpConfirmation(crate::ui::dialog::McpReview),
    CatalogInstall(String),
    TrustVault(PathBuf),
}

impl App {
    /// Destructive confirmation with the danger confirm button.
    pub(in crate::app) fn ask_danger(&mut self, root: &mut RenderRoot, then: Confirmed, title: &str, description: &str, cancel: &str, confirm: &str) {
        let (layer, dialog) = ConfirmDialog::danger(title, description, cancel, confirm);
        let cancel_id = dialog.cancel();
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Confirm(dialog, then));
        root.focus_on(Some(cancel_id));
    }

    /// Error/info notice with a single action; destructive choices stay in `ask_danger`/`ConfirmDialog`.
    pub(in crate::app) fn inform(&mut self, root: &mut RenderRoot, then: Confirmed, title: &str, message: &str, action: &str, error: bool) {
        let (layer, dialog) = if error { InfoDialog::error(title, message, action) } else { InfoDialog::new(title, message, action) };
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::Info(dialog, then));
    }

    pub(in crate::app) fn answer_mcp_review(&mut self, review: crate::ui::dialog::McpReview, answer: DialogAnswer) {
        let approved = answer == DialogAnswer::Confirm;
        if !approved || (!review.is_binary() && !review.any_accepted()) {
            self.workspace
                .core
                .mcp
                .answer_confirmation(review.id, false);
        } else if review.is_binary() || review.all_accepted() {
            self.workspace.core.mcp.answer_confirmation(review.id, true);
        } else {
            self.workspace
                .core
                .mcp
                .answer_confirmation_fragments(review.id, review.accepted());
        }
    }

    fn apply_dialog_answer(&mut self, root: &mut RenderRoot, layer: WidgetId, answer: DialogAnswer, then: Confirmed) {
        crate::ui::dialog::close(root, layer);
        match then {
            Confirmed::McpConfirmation(review) => {
                self.answer_mcp_review(review, answer);
            }
            Confirmed::CatalogInstall(id) => {
                if answer == DialogAnswer::Confirm {
                    let _ = self.confirm_catalog_install(&id);
                } else {
                    self.cancel_catalog_install(&id);
                }
            }
            Confirmed::TrustVault(vault) => self.answer_vault_trust(&vault, answer == DialogAnswer::Confirm),
            other if answer == DialogAnswer::Confirm => self.finish_dialog(root, other),
            _ => {}
        }
    }

    pub(in crate::app) fn on_confirm(&mut self, root: &mut RenderRoot, dialog: DialogIds, mut then: Confirmed, id: WidgetId, action: &ErasedAction) {
        if let Confirmed::McpConfirmation(review) = &mut then
            && review.toggle(id, action)
        {
            self.popup = Some(Popup::Confirm(dialog, then));
            return;
        }
        let Some(answer) = dialog.answer(id, action) else {
            self.popup = Some(Popup::Confirm(dialog, then));
            return;
        };
        self.apply_dialog_answer(root, dialog.layer, answer, then);
    }

    pub(in crate::app) fn on_info(&mut self, root: &mut RenderRoot, dialog: InfoIds, then: Confirmed, id: WidgetId, action: &ErasedAction) {
        let Some(answer) = dialog.answer(id, action) else {
            self.popup = Some(Popup::Info(dialog, then));
            return;
        };
        self.apply_dialog_answer(root, dialog.layer, answer, then);
    }

    fn finish_dialog(&mut self, root: &mut RenderRoot, then: Confirmed) {
        match then {
            Confirmed::Delete(targets) => {
                let Some(workspace) = self.tree.root().map(Path::to_path_buf) else { return };
                self.commit_note();
                let text = super::notice::trashed_text(&targets);
                let after = self.files_undo.version();
                file_ops::trash_all(&self.workspace.core, Some(&self.files_undo), workspace, targets);
                self.notify_undo(root, text, after);
                self.tree.clear_selection(root);
            }
            Confirmed::ResetGraph => self.reset_graph_settings(root),
            Confirmed::ManualUpdate(url) => crate::system::open_url(&url),
            Confirmed::ExportPdf => self.export_pdf(root),
            Confirmed::ExportHtml => self.export_html(root),
            Confirmed::ExportDocx => self.export_docx(root),
            Confirmed::TransferFailed(note, mode) => self.transfer_to_vault(root, note, mode),
            Confirmed::TransferPlan { note, vault, mode, plan } => {
                self.execute_transfer(note, vault, mode, plan);
            }
            Confirmed::McpConfirmation(review) => {
                self.answer_mcp_review(review, DialogAnswer::Confirm);
            }
            Confirmed::CatalogInstall(id) => {
                let _ = self.confirm_catalog_install(&id);
            }
            Confirmed::TrustVault(vault) => self.answer_vault_trust(&vault, true),
        }
    }

    pub(in crate::app) fn confirm_delete(&mut self, root: &mut RenderRoot, targets: Vec<PathBuf>) {
        let many = targets.len() > 1;
        let notes = targets.iter().all(|path| aquilum_core::search::paths::is_markdown(path));
        let folder = !many && targets.first().is_some_and(|p| p.is_dir());
        let name = targets.first().and_then(|p| if notes { p.file_stem() } else { p.file_name() }).map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let count = targets.len().to_string();
        let (title, description) = match (many, folder, notes) {
            (true, _, true) => (t("confirm.notesTitle"), t_with("confirm.manyDescription", &[("count", &count)])),
            (true, _, false) => (t("confirm.filesTitle"), t_with("confirm.filesDescription", &[("count", &count)])),
            (false, true, _) => (t("confirm.folderTitle"), t_with("confirm.folderDescription", &[("name", &name)])),
            (false, false, notes) => (t(if notes { "confirm.noteTitle" } else { "confirm.fileTitle" }), t_with("confirm.noteDescription", &[("name", &name)])),
        };
        let confirm = if many { t_with("confirm.deleteMany", &[("count", &count)]) } else { t("common.delete") };
        self.ask_danger(root, Confirmed::Delete(targets), &title, &description, &t("common.cancel"), &confirm);
    }
}

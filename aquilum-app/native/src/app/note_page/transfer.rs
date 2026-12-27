//! "Transfer to vault…": move or copy a loose note and its attachments into a vault.
//!
//! A note opened from outside every known vault (a single file or "Open file…")
//! can be pulled into a vault. The target vault and a folder inside it are picked
//! in the background, so a large attachment copy never blocks the UI.

use std::path::{Path, PathBuf};

use aquilum_core::search::paths::{canonical_path, same_path, slash_path};
use masonry::app::RenderRoot;
use masonry::kurbo::{Point, Rect};

use super::super::book::Picked;
use super::super::confirm::Confirmed;
use super::super::{App, MenuCommand, Popup};
use crate::i18n::{t, t_with};
use crate::transfer::{self, TransferMode, TransferReport};
use crate::ui::icons;
use crate::ui::menu::{Entry, Menu};
use crate::workspace::Root;

fn transfer_move_description(
    note: &Path,
    vault: &Path,
    folder: &Path,
    plan: &transfer::TransferPlan,
) -> String {
    let note_name = note
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let target = if same_path(vault, folder) {
        t("editor.transferFolderRoot")
    } else {
        slash_path(folder.strip_prefix(vault).unwrap_or(folder))
    };
    let source_root = note.parent().unwrap_or_else(|| Path::new(""));
    let mut lines = vec![t_with(
        "editor.transferMoveIntro",
        &[("note", &note_name), ("folder", &target)],
    )];
    if plan.files.is_empty() {
        lines.push(t("editor.transferMoveNoAttachments"));
    } else {
        lines.push(t("editor.transferMoveAttachments"));
        for file in &plan.files {
            let shown = file.from.strip_prefix(source_root).unwrap_or(&file.from);
            let shown = slash_path(shown);
            if file.keep_source {
                lines.push(format!("• {shown} — {}", t("editor.transferMoveShared")));
            } else {
                lines.push(format!("• {shown}"));
            }
        }
    }
    lines.join("\n")
}

impl App {
    /// The open note if it lives outside every known vault; only such a note can be transferred.
    pub(in crate::app) fn transferable_note(&self) -> Option<PathBuf> {
        let path = self.note.as_ref()?.path.clone();
        self.workspace.core.root_of(&path).is_none().then_some(path)
    }

    /// Known usable vaults for saving a loose note, newest first.
    fn known_transfer_vaults(&self) -> Vec<PathBuf> {
        let mut out: Vec<PathBuf> = Vec::new();
        let Ok(workspaces) = self.workspace.core.ui_state.list_workspaces() else {
            return out;
        };
        for workspace in workspaces {
            let path = canonical_path(Path::new(&workspace.path));
            if crate::system::usable_vault(&path) && !out.iter().any(|known| same_path(known, &path)) {
                out.push(path);
            }
        }
        out
    }

    /// Ask for a vault folder and transfer in the background. An in-app
    /// searchable folder menu lists real vault folders; a single-file window
    /// uses the known vaults instead of treating the note's own folder as a
    /// vault, and only falls back to an error when no vault is known yet.
    pub(in crate::app) fn transfer_to_vault(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        mode: TransferMode,
    ) {
        if let Some(own) = self.note.as_mut().filter(|own| same_path(&own.path, &note)) {
            own.flush(&self.workspace.core, &self.text);
        }
        let current = match &self.workspace.root {
            Root::Vault(path) => Some(path.clone()),
            Root::SingleFile(_) | Root::Empty => None,
        };
        if let Some(vault) = current {
            self.open_transfer_menu(root, note, vault, mode);
            return;
        }
        let vaults = self.known_transfer_vaults();
        match vaults.len() {
            0 => self.notify_error(root, t("editor.transferNoVault")),
            1 => {
                let vault = vaults.into_iter().next().expect("one known vault");
                self.open_transfer_menu(root, note, vault, mode);
            }
            _ => self.open_transfer_vault_menu(root, note, mode, vaults),
        }
    }

    fn open_transfer_vault_menu(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        mode: TransferMode,
        vaults: Vec<PathBuf>,
    ) {
        let labels: Vec<String> = vaults
            .iter()
            .map(|vault| {
                let name = vault
                    .file_name()
                    .map(|name| name.to_string_lossy().into_owned())
                    .filter(|name| !name.is_empty())
                    .unwrap_or_else(|| vault.display().to_string());
                format!("{name} — {}", vault.display())
            })
            .collect();
        let entries: Vec<Entry<'_>> = labels
            .iter()
            .map(|label| Entry::new(label).icon(icons::LIBRARY))
            .collect();
        let commands: Vec<MenuCommand> = (0..vaults.len())
            .map(MenuCommand::TransferVault)
            .collect();
        let trigger = self.transfer_trigger(root);
        let menu = Menu::searchable(
            &t("editor.transferVaultTitle"),
            &entries,
            &t("editor.transferVaultSearch"),
        );
        self.transfer_folders.clear();
        self.transfer_target = None;
        self.transfer_vaults = vaults;
        self.transfer_pending = Some((note, mode));
        self.show_menu(root, menu, trigger, |layer| Popup::Menu { layer, commands });
    }

    pub(in crate::app) fn open_transfer_menu(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        vault: PathBuf,
        mode: TransferMode,
    ) {
        let folders = transfer::folders(&vault);
        let labels: Vec<String> = folders
            .iter()
            .enumerate()
            .map(|(index, folder)| {
                if index == 0 {
                    t("editor.transferFolderRoot")
                } else {
                    slash_path(folder.strip_prefix(&vault).unwrap_or(folder))
                }
            })
            .collect();
        let entries: Vec<Entry<'_>> = labels
            .iter()
            .map(|label| Entry::new(label).icon(icons::FOLDER_INPUT))
            .collect();
        let commands: Vec<MenuCommand> = (0..folders.len())
            .map(MenuCommand::TransferFolder)
            .collect();
        let trigger = self.transfer_trigger(root);
        let menu = Menu::searchable(
            &t("editor.transferFolderTitle"),
            &entries,
            &t("editor.transferFolderSearch"),
        );
        self.transfer_folders = folders;
        self.transfer_target = Some((note, vault, mode));
        self.transfer_vaults.clear();
        self.transfer_pending = None;
        self.show_menu(root, menu, trigger, |layer| Popup::Menu { layer, commands });
    }

    fn transfer_trigger(&self, root: &RenderRoot) -> Rect {
        let Some(ids) = self.note_ids.as_ref() else {
            return Rect::from_points(Point::ZERO, Point::ZERO);
        };
        root.get_widget(ids.capsule.transfer)
            .filter(|widget| !widget.ctx().is_stashed())
            .or_else(|| root.get_widget(ids.bar.more))
            .map(|widget| {
                widget
                    .ctx()
                    .window_transform()
                    .transform_rect_bbox(widget.ctx().border_box())
            })
            .unwrap_or_else(|| Rect::from_points(Point::ZERO, Point::ZERO))
    }

    pub(in crate::app) fn start_transfer(
        &mut self,
        note: PathBuf,
        vault: PathBuf,
        folder: PathBuf,
        mode: TransferMode,
    ) {
        let (job_note, job_vault, job_folder) = (note.clone(), vault.clone(), folder.clone());
        self.pick(move || {
            if mode == TransferMode::Move {
                let result = transfer::preview(&job_note, &job_vault, &job_folder);
                Some(Picked::TransferPreview {
                    note,
                    vault,
                    folder,
                    mode,
                    result,
                })
            } else {
                let result = transfer::transfer_note(&job_note, &job_vault, &job_folder, mode);
                Some(Picked::Transferred {
                    note,
                    vault,
                    mode,
                    result,
                })
            }
        });
    }

    /// Show the exact list of files a move will copy/delete and wait for an
    /// explicit confirmation before changing anything on disk.
    pub(in crate::app) fn transfer_preview(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        vault: PathBuf,
        folder: PathBuf,
        mode: TransferMode,
        result: Result<transfer::TransferPlan, String>,
    ) {
        match result {
            Ok(plan) => {
                let title = t("editor.transferMoveTitle");
                let description = transfer_move_description(&note, &vault, &folder, &plan);
                let confirm = t("editor.transferMoveConfirm");
                self.ask_danger(
                    root,
                    Confirmed::TransferPlan { note, vault, mode, plan },
                    &title,
                    &description,
                    &t("common.cancel"),
                    &confirm,
                );
            }
            Err(reason) => {
                report!("Перенос в базу не выполнен: {reason}");
                self.inform(
                    root,
                    Confirmed::TransferFailed(note, mode),
                    &t("editor.transferFailedTitle"),
                    &reason,
                    &t("common.retry"),
                    true,
                );
            }
        }
    }

    pub(in crate::app) fn execute_transfer(
        &mut self,
        note: PathBuf,
        vault: PathBuf,
        mode: TransferMode,
        plan: transfer::TransferPlan,
    ) {
        self.pick(move || {
            let result = transfer::execute_plan(&plan, &note, mode);
            Some(Picked::Transferred {
                note,
                vault,
                mode,
                result,
            })
        });
    }

    /// Show the result: a successful transfer switches to the vault and opens the note.
    pub(in crate::app) fn transferred(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        vault: PathBuf,
        mode: TransferMode,
        result: Result<TransferReport, String>,
    ) -> bool {
        match result {
            Ok(report) => {
                report!(
                    "перенесено в {}: вложений {}",
                    report.note.display(),
                    report.attachments.len()
                );
                let warnings = report.warnings.clone();
                let switched = self.switch_workspace(root, vault).title;
                let opened = self.open(root, report.note);
                if !opened {
                    report!("перенесённая заметка не открыта");
                }
                self.notices
                    .dismiss_info(&t("editor.externalDocumentNotice"));
                self.sync_notices(root);
                if !warnings.is_empty() {
                    for warning in &warnings {
                        report!("{warning}");
                    }
                    self.notify_info(root, warnings.join("\n"));
                }
                switched || opened
            }
            Err(reason) => {
                report!("перенос в базу не выполнен: {reason}");
                self.inform(
                    root,
                    Confirmed::TransferFailed(note, mode),
                    &t("editor.transferFailedTitle"),
                    &reason,
                    &t("common.retry"),
                    true,
                );
                false
            }
        }
    }
}

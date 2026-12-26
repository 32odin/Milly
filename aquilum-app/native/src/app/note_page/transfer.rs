//! "Transfer to vault…": move or copy a loose note and its attachments into a vault.
//!
//! A note opened from outside every known vault (a single file or "Open file…")
//! can be pulled into a vault. The target vault and a folder inside it are picked
//! in the background, so a large attachment copy never blocks the UI.

use std::path::{Path, PathBuf};

use aquilum_core::search::paths::{same_path, slash_path};
use masonry::app::RenderRoot;
use masonry::kurbo::{Point, Rect};

use super::super::book::Picked;
use super::super::confirm::Confirmed;
use super::super::{App, MenuCommand, Popup};
use crate::i18n::t;
use crate::transfer::{self, TransferMode, TransferReport};
use crate::ui::icons;
use crate::ui::menu::{Entry, Menu};

impl App {
    /// The open note if it lives outside every known vault; only such a note can be transferred.
    pub(in crate::app) fn transferable_note(&self) -> Option<PathBuf> {
        let path = self.note.as_ref()?.path.clone();
        self.workspace.core.root_of(&path).is_none().then_some(path)
    }

    /// Ask for a folder and transfer in the background. With a vault open, an
    /// in-app searchable folder menu lists its folders; otherwise the system
    /// folder pickers choose the target vault and folder.
    pub(in crate::app) fn transfer_to_vault(
        &mut self,
        root: &mut RenderRoot,
        note: PathBuf,
        mode: TransferMode,
    ) {
        if let Some(own) = self.note.as_mut().filter(|own| same_path(&own.path, &note)) {
            own.flush(&self.workspace.core, &self.text);
        }
        if let Some(vault) = self.tree.root().map(Path::to_path_buf) {
            self.open_transfer_menu(root, note, vault, mode);
            return;
        }
        let start = note.parent().map(Path::to_path_buf);
        self.pick(move || {
            let vault = crate::native_dialog::pick_folder(start.as_deref())?;
            let folder = crate::native_dialog::pick_folder(Some(&vault))?;
            let result = transfer::transfer_note(&note, &vault, &folder, mode);
            Some(Picked::Transferred {
                note,
                vault,
                mode,
                result,
            })
        });
    }

    fn open_transfer_menu(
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
        self.pick(move || {
            let result = transfer::transfer_note(&note, &vault, &folder, mode);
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

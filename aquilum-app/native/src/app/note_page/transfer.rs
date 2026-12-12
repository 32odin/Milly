//! "Transfer to vault…": move or copy a loose note and its attachments into a vault.
//!
//! A note opened from outside every known vault (a single file or "Open file…")
//! can be pulled into a vault. The target vault and a folder inside it are picked
//! in the background, so a large attachment copy never blocks the UI.

use std::path::PathBuf;

use aquilum_core::search::paths::same_path;
use masonry::app::RenderRoot;

use super::super::App;
use super::super::book::Picked;
use super::super::confirm::Confirmed;
use crate::i18n::t;
use crate::transfer::{self, TransferMode, TransferReport};

impl App {
    /// The open note if it lives outside every known vault; only such a note can be transferred.
    pub(in crate::app) fn transferable_note(&self) -> Option<PathBuf> {
        let path = self.note.as_ref()?.path.clone();
        self.workspace.core.root_of(&path).is_none().then_some(path)
    }

    /// Ask for the target vault and a folder inside it, then transfer in the background.
    pub(in crate::app) fn transfer_to_vault(&mut self, note: PathBuf, mode: TransferMode) {
        if let Some(own) = self.note.as_mut().filter(|own| same_path(&own.path, &note)) {
            own.flush(&self.workspace.core, &self.text);
        }
        let start = note.parent().map(std::path::Path::to_path_buf);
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
                let switched = self.switch_workspace(root, vault).title;
                if !self.open(root, report.note) {
                    report!("перенесённая заметка не открыта");
                }
                switched
            }
            Err(reason) => {
                report!("перенос в базу не выполнен: {reason}");
                self.ask(
                    root,
                    Confirmed::TransferFailed(note, mode),
                    &t("editor.transferFailedTitle"),
                    &reason,
                    &t("common.close"),
                    &t("editor.transferRetry"),
                );
                false
            }
        }
    }
}

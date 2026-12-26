//! "Open file…": pick a note on disk and open it without a vault flag.

use std::path::PathBuf;

use masonry::app::RenderRoot;

use super::App;
use super::book::Picked;
use crate::workspace::Root;

impl App {
    pub(in crate::app) fn open_file_dialog(&mut self) {
        self.pick(|| {
            crate::native_dialog::pick_file("Notes", &["md", "markdown", "txt"])
                .map(Picked::OpenFile)
        });
    }

    /// Open a picked file, giving it a folder scope when no vault is open.
    ///
    /// Inside a vault the file opens as a tab, so "Move to vault…" still works
    /// for loose notes. With no vault at all the file's folder becomes the
    /// implicit scope (`Root::SingleFile`), so attachments and embeds resolve.
    pub(in crate::app) fn open_picked_file(
        &mut self,
        root: &mut RenderRoot,
        path: PathBuf,
    ) -> bool {
        if self.workspace.core.root_of(&path).is_some() {
            return self.open(root, path);
        }
        let same_folder = matches!(
            &self.workspace.root,
            Root::SingleFile(open) if open.parent() == path.parent()
        );
        let keeps_scope = same_folder || matches!(self.workspace.root, Root::Vault(_));
        if keeps_scope {
            self.open(root, path)
        } else {
            self.load_scope(root, Root::SingleFile(path.clone()));
            self.open(root, path)
        }
    }

    /// Open a document handed over by another Android app: it starts as a
    /// read-only reading view; the user can switch to editing or add it to a
    /// vault folder from the note actions.
    #[cfg(any(target_os = "android", test))]
    pub fn open_external_document(
        &mut self,
        root: &mut RenderRoot,
        path: PathBuf,
    ) -> super::Outcome {
        let opened = self.open_picked_file(root, path);
        if !opened {
            return super::Outcome::default();
        }
        self.set_editor_mode(root, crate::ui::editor::Mode::Reading);
        self.notify_info(root, crate::i18n::t("editor.externalDocumentNotice"));
        super::Outcome {
            title: true,
            ..super::Outcome::default()
        }
    }
}

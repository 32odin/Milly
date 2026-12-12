//! The folder that scopes the active note.

use std::path::{Path, PathBuf};

use super::App;

impl App {
    /// The workspace root when the note is inside it, otherwise the note's own
    /// folder. Tabs without a note (graph, books, empty) fall back to the
    /// workspace root so global features keep working.
    pub(in crate::app) fn note_scope(&self) -> Option<PathBuf> {
        let Some(note) = self.tabs.active().path() else {
            return self.tree.root().map(Path::to_path_buf);
        };
        match self.tree.root() {
            Some(root) if aquilum_core::search::paths::strip_root(root, note).is_some() => {
                Some(root.to_path_buf())
            }
            _ => note
                .parent()
                .map(Path::to_path_buf)
                .or_else(|| self.tree.root().map(Path::to_path_buf)),
        }
    }

    /// Index a loose note's folder as a guest so search and backlinks can scope
    /// to it without dropping the vault index. The watcher stays on the vault.
    pub(in crate::app) fn prepare_note_scope(&mut self, note: &Path) {
        if self
            .tree
            .root()
            .is_some_and(|root| aquilum_core::search::paths::strip_root(root, note).is_some())
        {
            return;
        }
        let Some(folder) = note.parent().map(Path::to_path_buf) else {
            return;
        };
        let core = std::sync::Arc::clone(&self.workspace.core);
        self.own(super::jobs::detach(
            "индекс папки заметки",
            move || {
                if let Err(error) = core.search.open_guest(&folder.to_string_lossy()) {
                    report!("индекс папки {} не открыт: {error}", folder.display());
                }
            },
        ));
    }
}

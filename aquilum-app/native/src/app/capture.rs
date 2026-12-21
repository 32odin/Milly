use std::path::Path;

use masonry::app::RenderRoot;

use super::App;

impl App {
    /// Save a `milly://capture` payload into this window's vault `Inbox/` and
    /// open the new note.
    pub(crate) fn receive_capture(
        &mut self,
        root: &mut RenderRoot,
        capture: &aquilum_core::capture::Capture,
    ) {
        let Some(vault) = self.tree.root().map(Path::to_path_buf) else {
            report!("Захват не сохранён: нет открытого хранилища");
            return;
        };
        match aquilum_core::capture::create(
            &self.workspace.core,
            &vault,
            capture,
            aquilum_core::search::note_date::now(),
        ) {
            Ok(path) => {
                self.open(root, path);
            }
            Err(error) => {
                report!("Захват не сохранён: {error}");
                self.queue_fail(&error);
            }
        }
    }
}

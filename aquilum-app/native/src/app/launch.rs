//! Handing a file from a note, a canvas or the Git panel to the system.
//!
//! The system starts whatever the file is, a script or a program included, and
//! the link may come from someone else's note. Plain documents inside a vault
//! open at once; for everything else the user sees the full path first.

use std::path::Path;

use aquilum_core::search::paths::{canonical_path, strip_root};
use masonry::app::RenderRoot;

use super::App;
use super::confirm::Confirmed;
use crate::i18n::{t, t_with};

/// Formats that do not carry code the usual viewer would run. Office files
/// with macros, HTML, SVG and archives are left out on purpose.
const DOCUMENTS: &[&str] = &[
    "pdf", "djvu", "epub", "fb2", "docx", "xlsx", "pptx", "odt", "ods", "odp", "rtf", "csv", "tsv", "txt", "md", "png", "jpg", "jpeg",
    "gif", "webp", "bmp", "tif", "tiff", "heic", "avif", "mp3", "wav", "ogg", "oga", "opus", "flac", "m4a", "aac", "mp4", "m4v", "mkv",
    "webm", "mov", "avi", "ogv",
];

fn is_document(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| DOCUMENTS.iter().any(|known| extension.eq_ignore_ascii_case(known)))
}

impl App {
    /// Whether `file`, with links already followed, is a document in a vault.
    fn opens_without_asking(&self, file: &Path) -> bool {
        let inside = self.workspace.core.root_of(file).is_some()
            || self.tree.root().is_some_and(|root| strip_root(&canonical_path(root), file).is_some());
        inside && is_document(file)
    }

    pub(in crate::app) fn launch_file(&mut self, root: &mut RenderRoot, file: &Path) {
        // The name in the link may hide another file behind a symlink, so both
        // the check and the launch use the real one.
        let file = canonical_path(file);
        if self.opens_without_asking(&file) {
            self.hand_to_system(&file);
            return;
        }
        let shown = file.to_string_lossy().into_owned();
        self.ask_danger(
            root,
            Confirmed::LaunchFile(file),
            &t("confirm.launchTitle"),
            &t_with("confirm.launchDescription", &[("path", &shown)]),
            &t("common.cancel"),
            &t("common.open"),
        );
    }

    pub(in crate::app) fn hand_to_system(&mut self, file: &Path) {
        #[cfg(test)]
        self.launched.push(file.to_path_buf());
        #[cfg(not(test))]
        crate::system::open(&file.to_string_lossy());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_documents_are_trusted_by_extension() {
        for name in ["a.pdf", "a.PNG", "папка/договор.docx", "a.mp4"] {
            assert!(is_document(Path::new(name)), "{name}");
        }
        for name in ["a.sh", "a.exe", "a.lnk", "a.desktop", "a.html", "a.svg", "a.docm", "a.pdf.bat", "a", ".pdf"] {
            assert!(!is_document(Path::new(name)), "{name}");
        }
    }
}

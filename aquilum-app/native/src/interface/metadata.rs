use std::path::{Path, PathBuf};

use super::Interface;

impl Interface {
    pub fn metadata_expanded(&self, path: &Path) -> bool {
        let key = path.to_string_lossy();
        self.state.metadata_expanded.iter().any(|p| *p == key)
    }

    pub fn set_metadata_expanded(&mut self, path: &Path, expanded: bool) {
        let key = path.to_string_lossy().into_owned();
        self.state.metadata_expanded.retain(|p| *p != key);
        if expanded {
            self.state.metadata_expanded.push(key);
        }
        self.save();
    }

    pub fn move_metadata(&mut self, from: &Path, to: &Path) {
        if self.metadata_expanded(from) && !self.metadata_expanded(to) {
            let from = from.to_string_lossy();
            self.state.metadata_expanded.retain(|p| *p != from);
            self.state.metadata_expanded.push(to.to_string_lossy().into_owned());
            self.save();
        }
        let mut moved = false;
        for bookmark in &mut self.state.bookmarks {
            if aquilum_core::search::paths::same_path(bookmark, from) {
                *bookmark = to.to_path_buf();
                moved = true;
            }
        }
        if moved {
            self.state.bookmarks.sort();
            self.state.bookmarks.dedup();
            self.save();
        }
    }

    pub fn bookmarks(&self) -> &[PathBuf] {
        &self.state.bookmarks
    }

    pub fn is_bookmarked(&self, path: &Path) -> bool {
        self.state
            .bookmarks
            .iter()
            .any(|bookmark| aquilum_core::search::paths::same_path(bookmark, path))
    }

    /// Add or remove a bookmark. Returns the new state (true — bookmarked).
    pub fn toggle_bookmark(&mut self, path: &Path) -> bool {
        let existing = self.is_bookmarked(path);
        if existing {
            self.state
                .bookmarks
                .retain(|bookmark| !aquilum_core::search::paths::same_path(bookmark, path));
        } else {
            self.state.bookmarks.push(path.to_path_buf());
            self.state.bookmarks.sort();
        }
        self.save();
        !existing
    }
}

//! Process-wide list of open windows for the window switcher (ADR-0026).
//!
//! The host owns the real windows; every `App` gets a shared read-only view of
//! their vault labels so a menu or a keybinding can ask the host to focus one.

use std::sync::{Arc, Mutex};

/// One OS window, addressed by its stable session id (`main`, `window-2`, ...).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowEntry {
    pub id: String,
    pub label: String,
}

#[derive(Default)]
pub struct WindowDirectory {
    entries: Mutex<Vec<WindowEntry>>,
}

impl WindowDirectory {
    /// Entries in creation order: the first window, then later windows.
    pub fn entries(&self) -> Vec<WindowEntry> {
        self.entries
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .clone()
    }

    /// Replace the list after a window opens or closes. The host publishes it
    /// once per event batch; readers only clone a short vector.
    pub fn set(&self, entries: Vec<WindowEntry>) {
        *self
            .entries
            .lock()
            .unwrap_or_else(|error| error.into_inner()) = entries;
    }
}

/// Sort key for a session id: `main` is first, `window-N` follows by number.
pub fn order(id: &str) -> u32 {
    id.strip_prefix("window-")
        .and_then(|number| number.parse().ok())
        .unwrap_or(0)
}

pub fn shared() -> Arc<WindowDirectory> {
    Arc::new(WindowDirectory::default())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_keep_the_host_order() {
        let directory = shared();
        directory.set(vec![
            WindowEntry { id: "main".into(), label: "Work".into() },
            WindowEntry { id: "window-2".into(), label: "Personal".into() },
        ]);
        let entries = directory.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[1].label, "Personal");
    }

    #[test]
    fn main_sorts_before_later_windows() {
        assert_eq!(order("main"), 0);
        assert_eq!(order("window-2"), 2);
        assert_eq!(order("window-10"), 10);
        assert_eq!(order("other"), 0);
    }
}

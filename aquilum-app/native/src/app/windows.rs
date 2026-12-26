//! Window switcher plumbing: labels for the process-wide window list and the
//! keyboard cycle that asks the host to focus another window.

use std::sync::Arc;

use super::{App, Outcome, WindowCommand};
use crate::window_directory::{WindowDirectory, WindowEntry};
use crate::workspace::Root;

pub(in crate::app) fn with_profile_suffix(label: String, profile: Option<&str>) -> String {
    match profile.filter(|name| !name.is_empty()) {
        Some(profile) => format!("{label} ({profile})"),
        None => label,
    }
}

impl App {
    /// Called by the host after construction so this window can see the others.
    pub fn attach_window_directory(&mut self, directory: Arc<WindowDirectory>) {
        self.window_directory = Some(directory);
    }

    pub fn set_profile(&mut self, profile: Option<String>) {
        self.profile = profile.filter(|name| !name.is_empty());
    }

    pub fn window_id(&self) -> &str {
        &self.window_id
    }

    /// Vault directory shown by this window, if any (published to the window
    /// directory so other windows can focus it instead of duplicating it).
    pub(crate) fn workspace_root_path(&self) -> Option<std::path::PathBuf> {
        match &self.workspace.root {
            Root::Vault(path) => Some(path.clone()),
            Root::SingleFile(_) | Root::Empty => None,
        }
    }

    /// Short human label for the window switcher: the vault folder, the single
    /// file name, or "Milly" for an empty workspace.
    pub fn workspace_label(&self) -> String {
        let name = match &self.workspace.root {
            Root::Vault(path) => path.file_name().map(|name| name.to_string_lossy().into_owned()),
            Root::SingleFile(file) => file.file_stem().map(|stem| stem.to_string_lossy().into_owned()),
            Root::Empty => None,
        };
        let label = name.filter(|name| !name.is_empty()).unwrap_or_else(|| "Milly".to_owned());
        with_profile_suffix(label, self.profile.as_deref())
    }

    pub(in crate::app) fn window_entries(&self) -> Vec<WindowEntry> {
        self.window_directory
            .as_ref()
            .map(|directory| directory.entries())
            .unwrap_or_default()
    }

    /// `delta` is +1 for the next window and -1 for the previous one; the list
    /// wraps, so one shortcut reaches every window.
    pub(in crate::app) fn cycle_window(&self, delta: isize) -> Outcome {
        let entries = self.window_entries();
        if entries.len() < 2 {
            return Outcome::default();
        }
        let Some(current) = entries.iter().position(|entry| entry.id == self.window_id) else {
            return Outcome::default();
        };
        let next = (current as isize + delta).rem_euclid(entries.len() as isize) as usize;
        Outcome {
            window: Some(WindowCommand::Focus(entries[next].id.clone())),
            ..Outcome::default()
        }
    }
}

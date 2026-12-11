//! The window's link to the `aquilum-core` kernel: data directory, workspace and core events.
//!
//! Events come from core threads: `EventSink` pushes them into a channel and wakes the
//! winit loop; the host drains the channel in `proxy_wake_up` (wake-ups are coalesced).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use aquilum_core::{Core, CoreEvent, EventSink};

pub const APP_ID: &str = "dev.milly.app";

/// What the current workspace is rooted at.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Root {
    /// No workspace selected.
    #[default]
    Empty,
    /// A vault (a folder with index, search, history and trash).
    Vault(PathBuf),
    /// A single `.md` file opened without a vault; its folder scopes the workspace.
    SingleFile(PathBuf),
}

// Some helpers below are part of Root's public API and are used by the upcoming
// SingleFile / transfer UI, not by the current code paths yet.
#[allow(dead_code)]
impl Root {
    /// The folder that scopes the workspace: the vault root or the single file's parent.
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Root::Vault(path) => Some(path),
            Root::SingleFile(file) => file.parent(),
            Root::Empty => None,
        }
    }

    /// The open single file, if this is a SingleFile workspace.
    pub fn single_file(&self) -> Option<&Path> {
        match self {
            Root::SingleFile(file) => Some(file),
            _ => None,
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Root::Empty)
    }

    pub fn is_vault(&self) -> bool {
        matches!(self, Root::Vault(_))
    }

    /// A vault workspace from an optional folder path (`None` → `Empty`).
    pub fn vault_opt(path: Option<PathBuf>) -> Self {
        match path {
            Some(path) => Root::Vault(path),
            None => Root::Empty,
        }
    }
}

pub struct Workspace {
    pub core: Arc<Core>,
    pub data_dir: PathBuf,
    /// What the workspace is: a vault, a single file, or nothing.
    pub root: Root,
    pub wake: Arc<dyn Fn() + Send + Sync>,
    events: Receiver<CoreEvent>,
}

impl Workspace {
    /// Opens the kernel in `data_dir` and picks the workspace by priority:
    /// `vault` → a vault, otherwise `open_file` → a single file, otherwise the
    /// last opened vault recorded in this data directory.
    pub fn open(data_dir: &Path, vault: Option<&Path>, open_file: Option<&Path>, wake: Arc<dyn Fn() + Send + Sync>) -> Result<Self, String> {
        std::fs::create_dir_all(data_dir).map_err(|e| format!("{}: {e}", data_dir.display()))?;
        if data_dir.ends_with(APP_ID) {
            aquilum_core::migration::migrate_legacy_data(data_dir);
            let (data, webview) = (data_dir.to_path_buf(), std::env::var_os("LOCALAPPDATA").map(|local| PathBuf::from(local).join(APP_ID)));
            let _ = aquilum_core::threads::background("остатки прежней версии", move || aquilum_core::migration::remove_tauri_leftovers(&data, webview.as_deref()));
        }

        let (sender, events) = channel();
        let waker = Arc::clone(&wake);
        let sink: Arc<dyn EventSink> = Arc::new(move |event: CoreEvent| {
            // Window closed — no one to show the event to.
            if sender.send(event).is_ok() {
                waker();
            }
        });
        #[cfg(target_os = "android")]
        crate::external_api::prepare_for_ui();
        let core = Core::open(data_dir, sink);
        #[cfg(target_os = "android")]
        crate::external_api::register(&core);

        let root = if let Some(vault) = vault {
            Root::Vault(aquilum_core::search::paths::canonical_path(vault))
        } else if let Some(file) = open_file {
            Root::SingleFile(aquilum_core::search::paths::canonical_path(file))
        } else {
            match core.ui_state.list_workspaces().ok().and_then(|known| known.into_iter().map(|w| PathBuf::from(w.path)).find(|path| crate::system::readable(path))) {
                Some(path) => Root::Vault(path),
                None => Root::Empty,
            }
        };
        if let Root::Vault(vault) = &root {
            if let Err(e) = core.ui_state.resolve_workspace(&vault.to_string_lossy(), crate::dates::now_ms()) {
                report!("база {} не запомнена: {e:?}", vault.display());
            }
        }
        Ok(Workspace { core, data_dir: data_dir.to_path_buf(), root, wake, events })
    }

    /// All buffered core events.
    pub fn drain_events(&self) -> Vec<CoreEvent> {
        self.events.try_iter().collect()
    }
}

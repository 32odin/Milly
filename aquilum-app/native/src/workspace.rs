//! The window's link to the `aquilum-core` kernel: data directory, workspace and core events.
//!
//! Events come from core threads: `EventSink` pushes them into a channel and wakes the
//! winit loop; the host drains the channel in `proxy_wake_up` (wake-ups are coalesced).

use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};

use aquilum_core::{Core, CoreEvent, EventSink};

pub const APP_ID: &str = aquilum_core::paths::APP_ID;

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

impl Root {
    /// The folder that scopes the workspace: the vault root or the single file's parent.
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Root::Vault(path) => Some(path),
            Root::SingleFile(file) => file.parent(),
            Root::Empty => None,
        }
    }

    /// A vault workspace from an optional folder path (`None` → `Empty`).
    #[cfg(test)]
    pub fn vault_opt(path: Option<PathBuf>) -> Self {
        match path {
            Some(path) => Root::Vault(path),
            None => Root::Empty,
        }
    }
}

pub struct Workspace {
    pub core: Arc<Core>,
    /// Broadcast hub behind `core`'s event sink: one core, one channel per window.
    pub hub: Arc<EventHub>,
    pub data_dir: PathBuf,
    /// What the workspace is: a vault, a single file, or nothing.
    pub root: Root,
    pub wake: Arc<dyn Fn() + Send + Sync>,
    /// Whether this workspace is the sole owner of `core`. The desktop host takes
    /// over the shared core for its window map and clears this flag, so closing
    /// one window never shuts down the core while another window is open.
    pub owns_core: bool,
    events: Receiver<CoreEvent>,
}

/// Fans one core's events out to every open window and wakes the event loop.
///
/// A core emits through a single `EventSink`; the hub keeps one `mpsc` sender
/// per window. A closed window's sender fails to send and is dropped on the next
/// event, so windows can come and go without telling the hub explicitly.
pub struct EventHub {
    subscribers: Mutex<Vec<Sender<CoreEvent>>>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

impl EventHub {
    pub fn new(wake: Arc<dyn Fn() + Send + Sync>) -> Arc<Self> {
        Arc::new(EventHub { subscribers: Mutex::new(Vec::new()), wake })
    }

    pub fn subscribe(&self) -> Receiver<CoreEvent> {
        let (sender, receiver) = channel();
        self.subscribers.lock().unwrap_or_else(|error| error.into_inner()).push(sender);
        receiver
    }

    pub fn unsubscribe_all(&self) {
        self.subscribers.lock().unwrap_or_else(|error| error.into_inner()).clear();
    }
}

impl EventSink for EventHub {
    fn interactive(&self) -> bool {
        !self.subscribers.lock().unwrap_or_else(|error| error.into_inner()).is_empty()
    }

    fn emit(&self, event: CoreEvent) {
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|error| error.into_inner());
        if subscribers.is_empty() {
            return;
        }
        subscribers.retain(|sender| sender.send(event.clone()).is_ok());
        drop(subscribers);
        (self.wake)();
    }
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

        let hub = EventHub::new(Arc::clone(&wake));
        #[cfg(target_os = "android")]
        crate::external_api::prepare_for_ui();
        let core = Core::open(data_dir, Arc::clone(&hub) as Arc<dyn EventSink>);
        #[cfg(target_os = "android")]
        crate::external_api::register(&core);

        let remembered = remembered_vault(&core);
        let root = if let Some(vault) = vault {
            Root::Vault(aquilum_core::search::paths::canonical_path(vault))
        } else if let Some(file) = open_file {
            Root::SingleFile(aquilum_core::search::paths::canonical_path(file))
        } else {
            remembered.map(Root::Vault).unwrap_or_default()
        };
        Ok(Workspace::attach(core, hub, data_dir, root, wake, true))
    }

    /// A second window on the shared core: same data directory and event hub, its
    /// own workspace root and event receiver. `owns_core` is false because the
    /// desktop host shuts the core down when the last window closes.
    pub fn attach(core: Arc<Core>, hub: Arc<EventHub>, data_dir: &Path, root: Root, wake: Arc<dyn Fn() + Send + Sync>, owns_core: bool) -> Self {
        if let Root::Vault(vault) = &root
            && let Err(e) = core.ui_state.resolve_workspace(&vault.to_string_lossy(), crate::dates::now_ms())
        {
            report!("база {} не запомнена: {e:?}", vault.display());
        }
        let events = hub.subscribe();
        Workspace { core, hub, data_dir: data_dir.to_path_buf(), root, wake, owns_core, events }
    }

    /// All buffered core events.
    pub fn drain_events(&self) -> Vec<CoreEvent> {
        self.events.try_iter().collect()
    }
}

/// The most recent remembered vault that is currently reachable. Missing or
/// unreadable records stay in the list: a disconnected drive or temporary
/// permission failure must not erase their UI state; the user can remove them
/// explicitly later.
fn remembered_vault(core: &Core) -> Option<PathBuf> {
    core.ui_state
        .list_workspaces()
        .ok()?
        .into_iter()
        .map(|workspace| PathBuf::from(&workspace.path))
        .find(|path| crate::system::usable_vault(path))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn counter() -> (Arc<AtomicUsize>, Arc<dyn Fn() + Send + Sync>) {
        let wakes = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&wakes);
        (wakes, Arc::new(move || {
            counter.fetch_add(1, Ordering::Relaxed);
        }))
    }

    #[test]
    fn every_window_gets_its_own_copy_and_a_closed_one_is_dropped() {
        let (wakes, wake) = counter();
        let hub = EventHub::new(wake);
        let first = hub.subscribe();
        let second = hub.subscribe();

        hub.emit(CoreEvent::LinksChanged);
        drop(first);
        hub.emit(CoreEvent::SyncChanged);

        assert!(matches!(second.recv().unwrap(), CoreEvent::LinksChanged));
        assert!(matches!(second.recv().unwrap(), CoreEvent::SyncChanged));
        assert_eq!(wakes.load(Ordering::Relaxed), 2);

        let third = hub.subscribe();
        hub.emit(CoreEvent::WorkspaceRescanned);
        assert!(matches!(second.recv().unwrap(), CoreEvent::WorkspaceRescanned));
        assert!(matches!(third.recv().unwrap(), CoreEvent::WorkspaceRescanned), "a new window starts receiving at once");
    }

    #[test]
    fn events_with_no_window_do_not_wake_the_event_loop() {
        let (wakes, wake) = counter();
        let hub = EventHub::new(wake);

        hub.emit(CoreEvent::LinksChanged);

        assert_eq!(wakes.load(Ordering::Relaxed), 0, "no window to show the event to");
    }

    #[test]
    fn startup_skips_a_missing_remembered_vault_and_keeps_its_record() {
        let data = crate::test_dir::tempdir();
        let live = crate::test_dir::tempdir();
        let missing = crate::test_dir::tempdir().path().join("удалённая база");
        let live_path = aquilum_core::search::paths::canonical_path(live.path());
        {
            let core = Core::open(data.path(), Arc::new(|_| {}));
            core.ui_state.resolve_workspace(&missing.to_string_lossy(), 2).unwrap();
            core.ui_state.resolve_workspace(&live_path.to_string_lossy(), 1).unwrap();
            core.shutdown();
        }

        let workspace = Workspace::open(data.path(), None, None, Arc::new(|| {})).unwrap();
        assert_eq!(workspace.root, Root::Vault(live_path.clone()));
        let known = workspace.core.ui_state.list_workspaces().unwrap();
        assert_eq!(known.len(), 2, "a temporarily unavailable vault stays remembered");
        assert!(known.iter().any(|entry| entry.path == missing.to_string_lossy()));
        assert!(known.iter().any(|entry| entry.path == live_path.to_string_lossy()));
        workspace.core.shutdown();
    }

    #[test]
    fn startup_with_only_missing_vaults_opens_empty_and_keeps_the_list() {
        let data = crate::test_dir::tempdir();
        let missing = crate::test_dir::tempdir().path().join("удалённая база");
        {
            let core = Core::open(data.path(), Arc::new(|_| {}));
            core.ui_state.resolve_workspace(&missing.to_string_lossy(), 2).unwrap();
            core.shutdown();
        }

        let workspace = Workspace::open(data.path(), None, None, Arc::new(|| {})).unwrap();
        assert_eq!(workspace.root, Root::Empty);
        let known = workspace.core.ui_state.list_workspaces().unwrap();
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].path, missing.to_string_lossy());
        workspace.core.shutdown();
    }

    #[test]
    fn startup_opens_an_explicit_loose_file_in_single_file_scope() {
        let data = crate::test_dir::tempdir();
        let remembered = crate::test_dir::tempdir();
        let folder = crate::test_dir::tempdir();
        let note = folder.path().join("Свободная заметка.md");
        std::fs::write(&note, "# Снаружи\n").unwrap();
        let remembered = aquilum_core::search::paths::canonical_path(remembered.path());
        let note = aquilum_core::search::paths::canonical_path(&note);
        {
            let core = Core::open(data.path(), Arc::new(|_| {}));
            core.ui_state.resolve_workspace(&remembered.to_string_lossy(), 2).unwrap();
            core.shutdown();
        }

        let workspace = Workspace::open(data.path(), None, Some(&note), Arc::new(|| {})).unwrap();
        assert_eq!(workspace.root, Root::SingleFile(note));
        let known = workspace.core.ui_state.list_workspaces().unwrap();
        assert_eq!(known.iter().map(|entry| entry.path.as_str()).collect::<Vec<_>>(), [remembered.to_string_lossy().as_ref()]);
        workspace.core.shutdown();
    }

    #[test]
    fn opening_a_loose_file_keeps_a_missing_remembered_vault() {
        let data = crate::test_dir::tempdir();
        let folder = crate::test_dir::tempdir();
        let missing = crate::test_dir::tempdir().path().join("удалённая база");
        let note = folder.path().join("Снаружи.md");
        std::fs::write(&note, "текст\n").unwrap();
        {
            let core = Core::open(data.path(), Arc::new(|_| {}));
            core.ui_state.resolve_workspace(&missing.to_string_lossy(), 2).unwrap();
            core.shutdown();
        }

        let workspace = Workspace::open(data.path(), None, Some(&note), Arc::new(|| {})).unwrap();
        assert!(matches!(workspace.root, Root::SingleFile(_)));
        let known = workspace.core.ui_state.list_workspaces().unwrap();
        assert_eq!(known.len(), 1);
        assert_eq!(known[0].path, missing.to_string_lossy());
        workspace.core.shutdown();
    }
}

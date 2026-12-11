//! Связь окна с ядром `aquilum-core`: каталог данных, база знаний и события ядра.
//!
//! События приходят из потоков ядра: `EventSink` кладёт их в канал и будит цикл winit,
//! хост вычитывает канал целиком в `proxy_wake_up` (пробуждения склеиваются).

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

use aquilum_core::{Core, CoreEvent, EventSink};

pub const APP_ID: &str = "dev.milly.app";

/// Чем является текущий workspace: папкой-хранилищем, отдельным файлом или ничем.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Root {
    /// Workspace не выбран.
    #[default]
    Empty,
    /// Хранилище (папка с индексом, поиском, историей, корзиной).
    Vault(PathBuf),
    /// Отдельный `.md` файл без хранилища; scope — его папка.
    SingleFile(PathBuf),
}

// Some helpers below are part of Root's public API and are used by the upcoming
// SingleFile / transfer UI, not by the current code paths yet.
#[allow(dead_code)]
impl Root {
    /// Папка, задающая область (корень хранилища или папка одиночного файла).
    pub fn folder(&self) -> Option<&Path> {
        match self {
            Root::Vault(path) => Some(path),
            Root::SingleFile(file) => file.parent(),
            Root::Empty => None,
        }
    }

    /// Открытый одиночный файл, если это SingleFile-workspace.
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

    /// Хранилище из необязательного пути к папке (`None` → `Empty`).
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
    /// Чем является workspace: хранилищем, одиночным файлом или ничем.
    pub root: Root,
    pub wake: Arc<dyn Fn() + Send + Sync>,
    events: Receiver<CoreEvent>,
}

impl Workspace {
    /// Открывает ядро в `data_dir` и выбирает workspace по приоритету:
    /// `vault` → хранилище, иначе `open_file` → одиночный файл,
    /// иначе последнее открытое хранилище в этом каталоге данных.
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
            // Окно закрыто — событие некому показывать.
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

    /// Все накопившиеся события ядра.
    pub fn drain_events(&self) -> Vec<CoreEvent> {
        self.events.try_iter().collect()
    }
}

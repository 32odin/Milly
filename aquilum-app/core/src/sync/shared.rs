use super::records::Records;
use super::state::{State, VaultState};
use super::worker::Open;
use super::Cloud;
use crate::files::missing_ok;
use crate::search::paths::{cache_key, canonical_path};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

pub(super) const BACKUP_MARK: &str = "backup";
pub(super) const FRESH: &[u8] = b"new";
const PATIENCE: Duration = Duration::from_secs(30);

pub(super) struct Shared {
    pub(super) cloud: Cloud,
    pub(super) folder: PathBuf,
    pub(super) key_dir: PathBuf,
    pub(super) log: PathBuf,
    pub(super) open: Open,
    state: Mutex<State>,
    pub(super) signal: Condvar,
}

impl Shared {
    pub(super) fn new(cloud: Cloud, folder: PathBuf, key_dir: PathBuf, log: PathBuf, open: Open) -> Self {
        Shared { cloud, folder, key_dir, log, open, state: Mutex::new(State::default()), signal: Condvar::new() }
    }

    pub(super) fn report(&self, message: &str) {
        let offset = self.lock().vaults.iter().find(|vault| vault.scope.enabled).map_or(0, |vault| vault.offset_seconds);
        crate::log::write(&self.log, offset, &format!("синхронизация с {}: {message}", self.cloud.key()));
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("состояние синхронизации")
    }

    pub(super) fn backup(&self) -> bool {
        self.folder.join(BACKUP_MARK).is_file()
    }

    pub(super) fn syncing(&self) -> bool {
        !self.backup() && self.connected()
    }

    pub(super) fn request(&self, delay: Duration) {
        let mut state = self.lock();
        for vault in state.vaults.iter_mut().filter(|vault| vault.scope.enabled) {
            ask(vault, delay);
        }
        drop(state);
        self.signal.notify_all();
    }

    pub(super) fn fresh(&self) -> bool {
        fs::read(self.folder.join(BACKUP_MARK)).is_ok_and(|bytes| bytes == FRESH)
    }

    pub(super) fn remember(&self, backup: bool) -> io::Result<()> {
        mark(&self.folder, backup.then_some(&b""[..]))
    }

    pub(super) fn hold(&self, backup: bool) {
        let _ = self.remember(backup);
        self.change(|state| {
            state.running = None;
            let mut next = state.next_epoch;
            for vault in &mut state.vaults {
                next = next.wrapping_add(1);
                vault.epoch = next;
                vault.due = None;
            }
            state.next_epoch = next;
        });
    }

    pub(super) fn assign(&self, backup: bool) -> Result<(), super::SyncError> {
        Ok(super::role::assign(&*(self.open)(&self.folder, "")?, backup)?)
    }

    pub(super) fn connected(&self) -> bool {
        self.folder.join(self.cloud.account_file()).is_file()
    }

    pub(super) fn records(&self, root: &Path) -> Option<Records> {
        if !self.connected() {
            return None;
        }
        Records::open(&self.folder.join(format!("{}.sqlite3", vault_key(root)))).ok()
    }

    pub(super) fn change(&self, edit: impl FnOnce(&mut State)) {
        let mut state = self.lock();
        edit(&mut state);
        for vault in &state.vaults {
            if let Some(records) = self.records(&vault.root) {
                let _ = records.remember(&vault.memory);
            }
        }
        drop(state);
        self.signal.notify_all();
    }
}

pub(super) fn ask(vault: &mut VaultState, delay: Duration) {
    let now = Instant::now();
    let first = *vault.asked.get_or_insert(now);
    vault.due = Some((now + delay).min(first + PATIENCE));
}

pub(super) fn mark(folder: &Path, content: Option<&[u8]>) -> io::Result<()> {
    let path = folder.join(BACKUP_MARK);
    match content {
        Some(content) => {
            fs::create_dir_all(folder)?;
            fs::write(path, content)
        }
        None => missing_ok(fs::remove_file(path)),
    }
}

fn vault_key(root: &Path) -> String {
    cache_key(&canonical_path(root))
}

use super::decide::edited;
use super::records::{Large, Size};
use super::scan::relative;
use super::shared::{ask, mark, Shared, FRESH};
use super::state::{State, SyncStatus, VaultState};
use super::worker::{listen, work, Open};
use super::{Cloud, SyncError, Tokens};
use crate::app_core::{Core, CoreEvent};
use crate::files::{missing_ok, remove_matching};
use crate::search::paths::canonical_path;
use crate::settings::models::SyncSettings;
use crate::web_agent::web_agent;
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

const ACCOUNT_ID: &str = "account-id";

pub struct SyncService {
    pub(super) shared: Arc<Shared>,
}

impl SyncService {
    pub fn new(app_data: &Path, cloud: Cloud) -> Self {
        let key_dir = app_data.to_path_buf();
        let open_dir = key_dir.clone();
        Self::with_key_dir(cloud, cloud.folder(app_data), key_dir, app_data.join(crate::log::FILE), Box::new(move |folder, name| super::cloud::open(cloud, folder, &open_dir, name)))
    }

    #[cfg(test)]
    pub(super) fn with(cloud: Cloud, folder: PathBuf, log: PathBuf, open: Open) -> Self {
        let key_dir = folder.clone();
        Self::with_key_dir(cloud, folder, key_dir, log, open)
    }

    fn with_key_dir(cloud: Cloud, folder: PathBuf, key_dir: PathBuf, log: PathBuf, open: Open) -> Self {
        Self { shared: Arc::new(Shared::new(cloud, folder, key_dir, log, open)) }
    }

    pub(super) fn start(&self, core: Weak<Core>, peers: Vec<Arc<Shared>>) {
        let shared = Arc::clone(&self.shared);
        crate::threads::background("aquilum-sync", move || work(&shared, &core, &peers)).expect("поток синхронизации");
        let listening = Arc::clone(&self.shared);
        crate::threads::background("aquilum-sync-listen", move || listen(&listening)).expect("поток ожидания изменений в облаке");
    }

    pub fn backup(&self) -> bool {
        self.shared.backup() && self.status().connected()
    }

    pub fn status(&self) -> SyncStatus {
        self.shared.lock().status(self.shared.connected())
    }

    pub fn vault_roots(&self) -> Vec<PathBuf> {
        self.shared.lock().vaults.iter().filter(|vault| vault.scope.enabled).map(|vault| vault.root.clone()).collect()
    }

    pub fn vault_root(&self) -> Option<PathBuf> {
        self.vault_roots().into_iter().next()
    }

    pub fn vault_enabled(&self) -> bool {
        self.shared.lock().vaults.iter().any(|vault| vault.scope.enabled)
    }

    pub fn large(&self) -> Vec<Large> {
        self.shared
            .lock()
            .vaults
            .iter()
            .filter(|vault| vault.scope.enabled)
            .flat_map(|vault| vault.memory.large.clone())
            .collect()
    }

    pub fn large_for(&self, root: &Path) -> Vec<Large> {
        self.shared
            .lock()
            .vaults
            .iter()
            .find(|vault| vault.root == root)
            .map(|vault| vault.memory.large.clone())
            .unwrap_or_default()
    }

    pub fn size(&self) -> Size {
        self.shared
            .lock()
            .vaults
            .iter()
            .filter(|vault| vault.scope.enabled)
            .fold(Size::default(), |mut total, vault| {
                total.synced = total.synced.saturating_add(vault.memory.size.synced);
                total.files = total.files.saturating_add(vault.memory.size.files);
                total
            })
    }

    pub fn size_for(&self, root: &Path) -> Size {
        self.shared.lock().vaults.iter().find(|vault| vault.root == root).map(|vault| vault.memory.size).unwrap_or_default()
    }

    pub fn passes(&self) -> u64 {
        self.shared.lock().passes
    }

    pub fn last(&self) -> Option<u64> {
        self.shared
            .lock()
            .vaults
            .iter()
            .filter(|vault| vault.scope.enabled)
            .filter_map(|vault| vault.memory.done)
            .max()
    }

    pub fn due(&self) -> Option<Instant> {
        let state = self.shared.lock();
        let enabled = state.vaults.iter().any(|vault| vault.scope.enabled);
        let waiting = enabled && matches!(state.status(self.shared.connected()), SyncStatus::Ready | SyncStatus::Offline | SyncStatus::Unsynced { .. } | SyncStatus::Failed(_));
        let due = state.vaults.iter().filter(|vault| vault.scope.enabled).filter_map(|vault| vault.due).min();
        due.filter(|_| waiting)
    }

    pub fn set_vaults(&self, vaults: Vec<(PathBuf, SyncSettings)>, offset_seconds: i64) {
        let incoming = vaults.into_iter().map(|(root, scope)| (root, scope, offset_seconds)).collect::<Vec<_>>();
        let memories = incoming
            .iter()
            .map(|(root, _, _)| self.shared.records(root).map(|records| records.recall()))
            .collect::<Vec<_>>();
        self.shared.change(|state| {
            let mut old = std::mem::take(&mut state.vaults);
            let mut next = Vec::with_capacity(incoming.len());
            let mut epoch = state.next_epoch;
            for ((root, scope, offset), memory) in incoming.into_iter().zip(memories) {
                if let Some(index) = old.iter().position(|vault| vault.root == root) {
                    let mut vault = old.remove(index);
                    if vault.scope == scope && vault.offset_seconds == offset {
                        next.push(vault);
                    } else {
                        epoch = epoch.wrapping_add(1);
                        vault.reconfigure(scope, offset, epoch);
                        next.push(vault);
                    }
                } else {
                    epoch = epoch.wrapping_add(1);
                    next.push(VaultState::new(root, scope, offset, memory.unwrap_or_default(), epoch));
                }
            }
            state.vaults = next;
            state.next_epoch = epoch;
        });
    }

    pub fn set_vault(&self, vault: Option<(PathBuf, SyncSettings)>, offset_seconds: i64) {
        self.set_vaults(vault.into_iter().collect(), offset_seconds);
    }

    pub fn register_vault(&self, root: PathBuf, scope: SyncSettings, offset_seconds: i64) {
        let memory = self.shared.records(&root).map(|records| records.recall()).unwrap_or_default();
        self.shared.change(|state| {
            let mut epoch = state.next_epoch;
            if let Some(vault) = state.vaults.iter_mut().find(|vault| vault.root == root) {
                if vault.scope != scope || vault.offset_seconds != offset_seconds {
                    epoch = epoch.wrapping_add(1);
                    vault.reconfigure(scope, offset_seconds, epoch);
                }
            } else {
                epoch = epoch.wrapping_add(1);
                state.vaults.push(VaultState::new(root, scope, offset_seconds, memory, epoch));
            }
            state.next_epoch = epoch;
        });
    }

    pub fn update_vault(&self, root: &Path, scope: SyncSettings, offset_seconds: i64) {
        self.shared.change(|state| {
            let Some(index) = state.vaults.iter().position(|vault| vault.root == root) else { return };
            let (current, offset) = (state.vaults[index].scope.clone(), state.vaults[index].offset_seconds);
            if current == scope && offset == offset_seconds {
                return;
            }
            let epoch = state.next_epoch.wrapping_add(1);
            state.next_epoch = epoch;
            state.vaults[index].reconfigure(scope, offset_seconds, epoch);
        });
    }

    pub fn unregister_vault(&self, root: &Path) {
        self.shared.change(|state| state.vaults.retain(|vault| vault.root != root));
    }

    fn matches(&self, vault: &VaultState, paths: &[PathBuf], rescan: bool) -> bool {
        if rescan {
            return true;
        }
        let Some(records) = self.shared.records(&vault.root) else { return false };
        let watched = canonical_path(&vault.root);
        paths.iter().any(|path| path.starts_with(&watched) && edited(&vault.root, vault.scope, &records, &relative(&watched, path)))
    }

    pub fn touched(&self, paths: &[PathBuf], rescan: bool) -> bool {
        let state = self.shared.lock();
        state.vaults.iter().filter(|vault| vault.scope.enabled).any(|vault| self.matches(vault, paths, rescan))
    }

    pub fn touch(&self, paths: &[PathBuf], rescan: bool, delay: Duration) -> bool {
        let mut state = self.shared.lock();
        let matched: Vec<PathBuf> = state
            .vaults
            .iter()
            .filter(|vault| vault.scope.enabled && self.matches(vault, paths, rescan))
            .map(|vault| vault.root.clone())
            .collect();
        for root in &matched {
            if let Some(vault) = state.vaults.iter_mut().find(|vault| vault.root == *root) {
                ask(vault, delay);
            }
        }
        drop(state);
        if !matched.is_empty() {
            self.shared.signal.notify_all();
        }
        !matched.is_empty()
    }

    pub fn request(&self, delay: Duration) {
        self.shared.request(delay);
    }

    pub fn allow_deletions(&self) {
        self.shared.change(|state| {
            for vault in state.vaults.iter_mut().filter(|vault| vault.scope.enabled) {
                vault.allow_deletions = true;
                vault.due = Some(Instant::now());
            }
        });
    }

    pub fn allow_deletions_for(&self, root: &Path) {
        self.shared.change(|state| {
            if let Some(vault) = state.vaults.iter_mut().find(|vault| vault.root == root && vault.scope.enabled) {
                vault.allow_deletions = true;
                vault.due = Some(Instant::now());
            }
        });
    }

    pub fn allow(&self, paths: Vec<String>) {
        self.shared.change(|state| {
            for vault in state.vaults.iter_mut().filter(|vault| vault.scope.enabled) {
                allow_vault(vault, &paths);
            }
        });
    }

    pub fn allow_for(&self, root: &Path, paths: Vec<String>) {
        self.shared.change(|state| {
            if let Some(vault) = state.vaults.iter_mut().find(|vault| vault.root == root && vault.scope.enabled) {
                allow_vault(vault, &paths);
            }
        });
    }

    pub fn connect(&self, core: &Arc<Core>, links: Option<Receiver<String>>, backup: bool) -> io::Result<String> {
        self.stop_login();
        mark(&self.shared.folder, backup.then_some(FRESH))?;
        let login = self.shared.cloud.client().login(links)?;
        let url = login.url.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let (shared, core, stop) = (Arc::clone(&self.shared), Arc::downgrade(core), Arc::clone(&cancel));
        let mut state = self.shared.lock();
        let waiting = crate::threads::background("вход в облако", move || {
            let tokens = login.finish(&web_agent("sync"), &stop).map_err(|error| error.to_string());
            let connected = tokens.and_then(|tokens| start_over(shared.cloud, &shared.folder, &shared.key_dir, tokens, backup, |folder| super::cloud::owner(shared.cloud, folder, &shared.key_dir).ok()).map_err(|error| error.to_string()));
            match &connected {
                Ok(true) => shared.report("вход в тот же аккаунт, записи сверки сохранены"),
                Ok(false) => shared.report("вход в новый или другой аккаунт, сверка начнётся заново"),
                Err(error) if !stop.load(Ordering::Relaxed) => shared.report(&format!("вход не удался: {error}")),
                Err(_) => {}
            }
            shared.change(|state| {
                state.login = None;
                match connected {
                    Ok(_) => state.restart(),
                    Err(_) if stop.load(Ordering::Relaxed) => {}
                    Err(error) => state.problem = Some(SyncStatus::Failed(error)),
                }
            });
            if let Some(core) = core.upgrade() {
                core.emit(CoreEvent::SyncChanged);
            }
        })?;
        state.problem = None;
        state.login = Some((cancel, waiting));
        Ok(url)
    }

    pub fn disconnect(&self) -> io::Result<()> {
        self.stop_login();
        let removed = missing_ok(fs::remove_file(self.shared.folder.join(self.shared.cloud.account_file()))).and(mark(&self.shared.folder, None));
        self.shared.change(State::restart);
        removed
    }

    fn stop_login(&self) {
        let login = self.shared.lock().login.take();
        if let Some((cancel, waiting)) = login {
            cancel.store(true, Ordering::Relaxed);
            let _ = waiting.join();
        }
    }

    pub fn close(&self) {
        self.stop_login();
        self.shared.lock().closed = true;
        self.shared.signal.notify_all();
    }

    pub fn prune(&self, keep: &HashSet<String>) {
        remove_matching(&self.shared.folder, |name| name.split_once(".sqlite3").is_some_and(|(key, _)| !keep.contains(key)));
    }

    pub fn vaults(&self) -> Result<Vec<String>, SyncError> {
        super::cloud::vaults(self.shared.cloud, &self.shared.folder, &self.shared.key_dir)
    }
}

impl Drop for SyncService {
    fn drop(&mut self) {
        self.close();
    }
}

fn allow_vault(vault: &mut VaultState, paths: &[String]) {
    vault.memory.large.iter_mut().filter(|large| paths.contains(&large.path)).for_each(|large| large.kept = false);
    vault.memory.allowed.extend(paths.iter().cloned());
    vault.due = Some(Instant::now());
}

pub(super) fn start_over(cloud: Cloud, folder: &Path, key_dir: &Path, tokens: Tokens, backup: bool, owner: impl FnOnce(&Path) -> Option<String>) -> io::Result<bool> {
    fs::create_dir_all(folder)?;
    let known = fs::read_to_string(folder.join(ACCOUNT_ID)).ok();
    super::cloud::save(cloud, folder, key_dir, tokens)?;
    let account = owner(folder);
    let kept = account.is_some() && account == known;
    if !kept {
        let tokens = cloud.account_file();
        for entry in fs::read_dir(folder)?.flatten().filter(|entry| entry.file_name() != tokens.as_str()) {
            if entry.file_type()?.is_dir() { fs::remove_dir_all(entry.path())? } else { fs::remove_file(entry.path())? }
        }
        if let Some(account) = account {
            fs::write(folder.join(ACCOUNT_ID), account)?;
        }
    }
    mark(folder, backup.then_some(FRESH))?;
    Ok(kept)
}

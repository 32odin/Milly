use super::cycle::Watch;
use super::records::{Large, Size};
use super::role;
use super::shared::{ask, Shared};
use super::state::{State, SyncStatus};
use super::{run, Outcome, Progress, Remote, RemoteError, SyncError, Vault};
use crate::app_core::{Core, CoreEvent};
use crate::settings::models::SyncSettings;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

pub type Open = Box<dyn Fn(&Path, &str) -> Result<Arc<dyn Remote>, SyncError> + Send + Sync>;

const SHOW_EVERY: Duration = Duration::from_millis(100);
const RECHECK: Duration = Duration::from_secs(5);
const RETRY: Duration = Duration::from_secs(60);
const SAFETY: Duration = Duration::from_secs(60 * 60);

static TURN: Mutex<()> = Mutex::new(());

struct Job {
    root: PathBuf,
    scope: SyncSettings,
    offset_seconds: i64,
    allowed: Vec<String>,
    allow_deletions: bool,
    epoch: u64,
}

struct Pass<'a> {
    shared: &'a Shared,
    core: &'a Core,
    root: &'a Path,
    epoch: u64,
    shown: Mutex<Instant>,
}

impl Watch for Pass<'_> {
    fn measured(&self, large: Vec<Large>, size: Size) {
        self.shared.change(|state| {
            if let Some(vault) = state.find_mut(self.root, self.epoch) {
                (vault.memory.large, vault.memory.size) = (large, size);
            }
        });
        self.core.emit(CoreEvent::SyncChanged);
    }

    fn progress(&self, progress: Progress) {
        let mut state = self.shared.lock();
        if state.find(self.root, self.epoch).is_some() {
            state.running = Some(progress);
        }
        drop(state);
        let mut shown = self.shown.lock().expect("время показа хода");
        if progress.done == progress.total || shown.elapsed() >= SHOW_EVERY {
            *shown = Instant::now();
            self.core.emit(CoreEvent::SyncChanged);
        }
    }

    fn stopped(&self) -> bool {
        let state = self.shared.lock();
        state.closed || state.find(self.root, self.epoch).is_none()
    }
}

pub fn work(shared: &Shared, core: &Weak<Core>, peers: &[Arc<Shared>]) {
    while let Some(job) = wait(shared) {
        let Some(core) = core.upgrade() else { return };
        core.emit(CoreEvent::SyncChanged);
        let watch = Pass { shared, core: &core, root: &job.root, epoch: job.epoch, shown: Mutex::new(Instant::now()) };
        let backup = shared.backup();
        let turn = (!backup).then(|| TURN.lock().unwrap_or_else(PoisonError::into_inner));
        let alone = !peers.iter().any(|peer| !std::ptr::eq(&**peer, shared) && peer.syncing());
        let passed = pass(shared, &core, &job, &watch, backup, alone);
        let role = passed.as_ref().ok().map(|(_, role)| *role);
        let passed = passed.map(|(outcome, _)| outcome);
        let done = turn.is_some() && passed.as_ref().is_ok_and(|outcome| outcome.progress.down.total > 0);
        drop(turn);
        let mut changed = None;
        shared.change(|state| {
            let Some(before) = state.find(&job.root, job.epoch).map(|vault| vault.problem.clone()) else { return };
            if !state.settle(&job.root, job.epoch, passed) {
                return;
            }
            if let Some(vault) = state.find_mut(&job.root, job.epoch) {
                if matches!(vault.problem, Some(SyncStatus::Offline | SyncStatus::Unsynced { .. } | SyncStatus::Failed(_))) {
                    vault.failures = vault.failures.saturating_add(1);
                    let retry = Instant::now() + retry_after(vault.failures);
                    vault.due = Some(vault.due.map_or(retry, |due| due.min(retry)));
                } else {
                    vault.failures = 0;
                }
                if vault.problem != before {
                    changed = Some(vault.problem.clone());
                }
            }
            let _ = role.map(|role| shared.remember(role));
        });
        match changed {
            Some(Some(problem)) => shared.report(&format!("проход не завершён: {}", problem.describe())),
            Some(None) => shared.report("проход снова завершается без ошибок"),
            None => {}
        }
        core.emit(CoreEvent::SyncChanged);
        if done {
            peers.iter().filter(|peer| peer.backup()).for_each(|peer| peer.request(Duration::ZERO));
        }
    }
}

pub fn listen(shared: &Shared) {
    while let Some(subjects) = subjects(shared) {
        let passes = shared.lock().passes;
        let (changed, failed) = std::thread::scope(|scope| {
            let handles: Vec<_> = subjects
                .into_iter()
                .map(|(name, cursor)| {
                    scope.spawn(move || {
                        let changed = match (shared.open)(&shared.folder, &name).and_then(|remote| Ok(remote.changed(&cursor)?)) {
                            Ok(changed) => changed,
                            Err(_) => return (name, false, true),
                        };
                        (name, changed, false)
                    })
                })
                .collect();
            let mut changed = Vec::new();
            let mut failed = false;
            for handle in handles {
                match handle.join() {
                    Ok((name, one, error)) => {
                        if one {
                            changed.push(name);
                        }
                        failed |= error;
                    }
                    Err(_) => failed = true,
                }
            }
            (changed, failed)
        });
        if failed && changed.is_empty() {
            rest(shared, Some(RETRY), |_| false);
            continue;
        }
        let mut state = shared.lock();
        let mut asked = false;
        if state.running.is_none() && state.passes == passes {
            let offline = state.vaults.iter().any(|vault| vault.scope.enabled && vault.problem == Some(SyncStatus::Offline));
            for vault in state.vaults.iter_mut().filter(|vault| vault.scope.enabled) {
                let name = vault.root.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                if offline || changed.contains(&name) {
                    ask(vault, Duration::ZERO);
                    asked = true;
                }
            }
        }
        drop(state);
        if asked {
            rest(shared, None, |state| state.passes != passes || !state.vaults.iter().any(|vault| vault.scope.enabled));
        }
    }
}

fn subjects(shared: &Shared) -> Option<Vec<(String, String)>> {
    let mut state = shared.lock();
    loop {
        if state.closed {
            return None;
        }
        let entries: Vec<(String, String)> = state
            .vaults
            .iter()
            .filter(|vault| vault.scope.enabled)
            .filter_map(|vault| {
                let cursor = shared.records(&vault.root)?.state("cursor").ok().flatten()?;
                let name = vault.root.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
                Some((name, cursor))
            })
            .collect();
        if state.running.is_none() && !shared.backup() && !entries.is_empty() {
            return Some(entries);
        }
        state = shared.signal.wait_timeout(state, RECHECK).expect("ожидание синхронизации").0;
    }
}

fn rest(shared: &Shared, limit: Option<Duration>, until: impl Fn(&State) -> bool) {
    let end = limit.map(|limit| Instant::now() + limit);
    let mut state = shared.lock();
    while !state.closed && !until(&state) {
        let left = end.map_or(RECHECK, |end| end.saturating_duration_since(Instant::now()).min(RECHECK));
        if left.is_zero() {
            return;
        }
        state = shared.signal.wait_timeout(state, left).expect("ожидание синхронизации").0;
    }
}

fn wait(shared: &Shared) -> Option<Job> {
    let mut state = shared.lock();
    loop {
        if state.closed {
            return None;
        }
        let now = Instant::now();
        let connected = shared.connected();
        let due = state.vaults.iter().position(|vault| vault.scope.enabled && vault.due.is_some_and(|due| due <= now));
        if connected {
            if let Some(index) = due {
                let (root, scope, offset_seconds, allowed, allow_deletions, epoch) = {
                    let vault = &mut state.vaults[index];
                    vault.due = Some(now + SAFETY);
                    vault.asked = None;
                    let allowed = vault.memory.allowed.clone();
                    let allow_deletions = std::mem::take(&mut vault.allow_deletions);
                    (vault.root.clone(), vault.scope, vault.offset_seconds, allowed, allow_deletions, vault.epoch)
                };
                state.running = Some(Progress::default());
                return Some(Job { root, scope, offset_seconds, allowed, allow_deletions, epoch });
            }
        }
        let next = state.vaults.iter().filter(|vault| vault.scope.enabled).filter_map(|vault| vault.due).min();
        let wait = connected.then(|| next.map(|due| due.saturating_duration_since(now).min(RECHECK))).flatten();
        state = match wait {
            Some(delay) if !delay.is_zero() => shared.signal.wait_timeout(state, delay).expect("ожидание синхронизации").0,
            _ => shared.signal.wait(state).expect("ожидание синхронизации"),
        };
    }
}

pub(super) fn retry_after(failures: u32) -> Duration {
    RETRY.saturating_mul(1 << failures.saturating_sub(1).min(6)).min(SAFETY)
}

fn pass(shared: &Shared, core: &Core, job: &Job, watch: &dyn Watch, cached: bool, alone: bool) -> Result<(Outcome, bool), SyncError> {
    let records = shared.records(&job.root).ok_or(RemoteError::Auth)?;
    let name = job.root.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let top = (shared.open)(&shared.folder, "")?;
    let backup = match role::settle::<SyncError>(&*top, cached, shared.fresh(), || Ok(!super::cloud::vaults(shared.cloud, &shared.folder, &shared.key_dir)?.is_empty())) {
        Err(SyncError::Remote(RemoteError::Offline(_))) => cached,
        role => role?,
    };
    let remote = (shared.open)(&shared.folder, &name)?;
    let staging = shared.folder.join("staging");
    let vault = Vault {
        core,
        root: &job.root,
        remote: &*remote,
        records: &records,
        staging: &staging,
        offset_seconds: job.offset_seconds,
        scope: job.scope,
        watch,
        allow_deletions: job.allow_deletions,
        allowed: &job.allowed,
        backup,
        alone,
        log: &shared.log,
    };
    Ok((run(&vault)?, backup))
}

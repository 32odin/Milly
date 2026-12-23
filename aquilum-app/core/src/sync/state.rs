use super::records::Memory;
use super::{Outcome, Progress, RemoteError, SyncError};
use crate::history::store::millis;
use crate::settings::models::SyncSettings;
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Instant, SystemTime};

#[derive(Clone, Debug, PartialEq)]
pub enum SyncStatus {
    Off(Option<String>),
    Login,
    Ready,
    Running(Progress),
    Deletions { planned: usize, synced: usize },
    Offline,
    Unsynced { files: usize, first: String },
    Failed(String),
}

impl SyncStatus {
    pub fn connected(&self) -> bool {
        !matches!(self, Self::Off(_) | Self::Login)
    }

    pub fn describe(&self) -> String {
        match self {
            Self::Deletions { planned, synced } => format!("ждёт разрешения удалить {planned} из {synced} файлов"),
            Self::Offline => "нет сети".to_owned(),
            Self::Unsynced { files, first } => format!("не синхронизировано файлов: {files}, первый — {first}"),
            Self::Failed(error) => error.clone(),
            other => format!("{other:?}"),
        }
    }
}

pub struct VaultState {
    pub root: PathBuf,
    pub scope: SyncSettings,
    pub offset_seconds: i64,
    pub memory: Memory,
    pub problem: Option<SyncStatus>,
    pub allow_deletions: bool,
    pub due: Option<Instant>,
    pub asked: Option<Instant>,
    pub failures: u32,
    pub epoch: u64,
}

impl VaultState {
    pub fn new(root: PathBuf, scope: SyncSettings, offset_seconds: i64, memory: Memory, epoch: u64) -> Self {
        let due = scope.enabled.then(Instant::now);
        Self { root, scope, offset_seconds, memory, problem: None, allow_deletions: false, due, asked: None, failures: 0, epoch }
    }

    pub fn reconfigure(&mut self, scope: SyncSettings, offset_seconds: i64, epoch: u64) {
        self.scope = scope;
        self.offset_seconds = offset_seconds;
        self.epoch = epoch;
        self.problem = None;
        self.allow_deletions = false;
        self.asked = None;
        self.failures = 0;
        self.due = scope.enabled.then(Instant::now);
    }

    pub fn settle(&mut self, passed: Result<Outcome, SyncError>) {
        self.problem = match passed {
            Ok(outcome) if outcome.stopped => return,
            Ok(outcome) if outcome.failed.is_empty() => {
                self.memory.done = Some(millis(SystemTime::now()));
                None
            }
            Ok(outcome) => match outcome.failed.iter().find(|(_, error)| !offline(error)) {
                Some((path, error)) => {
                    let first = format!("{path}: {error}").lines().next().unwrap_or_default().to_owned();
                    Some(SyncStatus::Unsynced { files: outcome.failed.len(), first })
                }
                None => Some(SyncStatus::Offline),
            },
            Err(SyncError::Deletions { planned, synced }) => Some(SyncStatus::Deletions { planned, synced }),
            Err(error) if offline(&error) => Some(SyncStatus::Offline),
            Err(error) => Some(SyncStatus::Failed(error.to_string())),
        };
    }
}

#[derive(Default)]
pub struct State {
    pub vaults: Vec<VaultState>,
    pub running: Option<Progress>,
    pub problem: Option<SyncStatus>,
    pub passes: u64,
    pub closed: bool,
    pub login: Option<(Arc<AtomicBool>, JoinHandle<()>)>,
    pub next_epoch: u64,
}

impl State {
    pub fn status(&self, connected: bool) -> SyncStatus {
        if self.login.is_some() {
            SyncStatus::Login
        } else if !connected {
            let error = self.problem.as_ref().and_then(failed).or_else(|| self.vaults.iter().find_map(|vault| vault.problem.as_ref().and_then(failed)));
            SyncStatus::Off(error.cloned())
        } else if let Some(progress) = self.running {
            SyncStatus::Running(progress)
        } else {
            let mut problem = self.problem.clone();
            for vault in &self.vaults {
                let Some(candidate) = &vault.problem else { continue };
                if problem.as_ref().is_none_or(|current| severity(candidate) > severity(current)) {
                    problem = Some(candidate.clone());
                }
            }
            problem.unwrap_or(SyncStatus::Ready)
        }
    }

    pub fn restart(&mut self) {
        self.running = None;
        self.problem = None;
        let mut next = self.next_epoch;
        for vault in &mut self.vaults {
            next = next.wrapping_add(1);
            vault.epoch = next;
            vault.memory = Memory::default();
            vault.problem = None;
            vault.allow_deletions = false;
            vault.asked = None;
            vault.failures = 0;
            vault.due = vault.scope.enabled.then(Instant::now);
        }
        self.next_epoch = next;
    }

    pub fn find(&self, root: &Path, epoch: u64) -> Option<&VaultState> {
        self.vaults.iter().find(|vault| vault.root == root && vault.epoch == epoch)
    }

    pub fn find_mut(&mut self, root: &Path, epoch: u64) -> Option<&mut VaultState> {
        self.vaults.iter_mut().find(|vault| vault.root == root && vault.epoch == epoch)
    }

    pub fn settle(&mut self, root: &Path, epoch: u64, passed: Result<Outcome, SyncError>) -> bool {
        self.running = None;
        {
            let Some(vault) = self.find_mut(root, epoch) else { return false };
            vault.settle(passed);
        }
        self.passes = self.passes.wrapping_add(1);
        true
    }
}

fn failed(status: &SyncStatus) -> Option<&String> {
    match status {
        SyncStatus::Failed(error) => Some(error),
        _ => None,
    }
}

fn severity(status: &SyncStatus) -> u8 {
    match status {
        SyncStatus::Off(_) | SyncStatus::Login | SyncStatus::Ready | SyncStatus::Running(_) => 0,
        SyncStatus::Offline => 1,
        SyncStatus::Unsynced { .. } => 2,
        SyncStatus::Failed(_) => 3,
        SyncStatus::Deletions { .. } => 4,
    }
}

fn offline(error: &SyncError) -> bool {
    matches!(error, SyncError::Remote(RemoteError::Offline(_)))
}

pub mod batch;
pub mod classify;

pub use batch::{WatchBatch, WatchScope};

use super::attachments::{forget_attachments, forget_attachments_after};
use batch::coalesce;
pub use classify::{classify, is_plugin_pack};
use notify::{RecursiveMode, Watcher};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::JoinHandle;

pub type WatchSink = Arc<dyn Fn(WatchBatch) + Send + Sync>;

pub struct WorkspaceWatcher {
    /// One watcher per open window's root: several vaults can be watched at once.
    running: Mutex<HashMap<PathBuf, Running>>,
    closed: AtomicBool,
    sink: WatchSink,
}

struct Running {
    /// How many windows/scopes currently own this watch (vault root plus a
    /// loose note folder, or two windows with the same guest folder).
    owners: usize,
    stopping: Arc<AtomicBool>,
    wake: mpsc::Sender<WatchBatch>,
    thread: Option<JoinHandle<()>>,
}

impl Running {
    fn stop(mut self) {
        self.stopping.store(true, Ordering::Relaxed);
        let _ = self.wake.send(WatchBatch::rescan());
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl WorkspaceWatcher {
    pub fn new(sink: WatchSink) -> Self {
        Self {
            running: Mutex::new(HashMap::new()),
            closed: AtomicBool::new(false),
            sink,
        }
    }

    /// Start watching `root` if it is not watched yet. Other roots stay watched:
    /// each open window has its own vault.
    pub fn watch(&self, root: &Path) -> Result<(), String> {
        let mut running = self.running.lock().unwrap_or_else(|error| error.into_inner());
        if self.closed.load(Ordering::Relaxed) {
            return Err("наблюдатель закрыт".to_owned());
        }
        let key = root.to_path_buf();
        if let Some(existing) = running.get_mut(&key) {
            existing.owners += 1;
            return Ok(());
        }

        let (sender, receiver) = mpsc::channel::<WatchBatch>();
        let wake = sender.clone();
        forget_attachments();
        let watched = root.to_path_buf();
        let mut watcher = notify::recommended_watcher(move |result| {
            forget_attachments_after(&result);
            if let Some(batch) = classify(result, &watched) {
                let _ = sender.send(batch);
            }
        })
        .map_err(|error| format!("не удалось создать наблюдатель: {error}"))?;
        watcher
            .watch(root, RecursiveMode::Recursive)
            .map_err(|error| format!("не удалось наблюдать за {}: {error}", root.display()))?;

        let stopping = Arc::new(AtomicBool::new(false));
        let thread_stopping = Arc::clone(&stopping);
        let sink = Arc::clone(&self.sink);
        let thread = crate::threads::spawn("aquilum-fs-watch", move || deliver(watcher, &receiver, &thread_stopping, sink.as_ref()))
            .map_err(|error| format!("не удалось запустить поток наблюдателя: {error}"))?;

        running.insert(
            key,
            Running {
                owners: 1,
                stopping,
                wake,
                thread: Some(thread),
            },
        );
        Ok(())
    }

    /// Release one owner of `root`; the OS watch stops after the last owner.
    pub fn unwatch(&self, root: &Path) {
        let mut running = self.running.lock().unwrap_or_else(|error| error.into_inner());
        let stop = match running.get_mut(root) {
            Some(existing) if existing.owners > 1 => {
                existing.owners -= 1;
                false
            }
            Some(_) => true,
            None => false,
        };
        if stop {
            if let Some(previous) = running.remove(root) {
                previous.stop();
            }
        }
    }

    pub fn close(&self) {
        let mut running = self.running.lock().unwrap_or_else(|error| error.into_inner());
        self.closed.store(true, Ordering::Relaxed);
        for (_, previous) in running.drain() {
            previous.stop();
        }
    }
}

fn deliver(
    _watcher: impl Watcher,
    receiver: &mpsc::Receiver<WatchBatch>,
    stopping: &AtomicBool,
    sink: &(dyn Fn(WatchBatch) + Send + Sync),
) {
    while let Ok(first) = receiver.recv() {
        if stopping.load(Ordering::Relaxed) {
            return;
        }
        let batch = coalesce(first, receiver);
        if stopping.load(Ordering::Relaxed) {
            return;
        }
        sink(batch);
    }
}

#[cfg(test)]
mod tests;

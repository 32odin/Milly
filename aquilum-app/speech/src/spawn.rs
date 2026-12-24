//! Host thread-spawning policy injected into the speech engine.

use std::thread::JoinHandle;

pub trait Spawner: Send + Sync {
    fn spawn(&self, name: &str, job: Box<dyn FnOnce() + Send>) -> Result<JoinHandle<()>, String>;
}

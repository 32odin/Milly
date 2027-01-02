//! Native adapter for `aquilum-core::state_file`.
//!
//! Loading is re-exported directly; saving reports failures through the
//! native notice channel with the caller-provided object description.

use std::path::Path;
use std::sync::{Mutex, OnceLock};

use serde::Serialize;

pub use aquilum_core::state_file::load;

static FAILURES: OnceLock<Mutex<Vec<(String, String)>>> = OnceLock::new();

pub fn save<T: Serialize>(path: &Path, value: &T, what: &str) {
    if let Err(error) = aquilum_core::state_file::save(path, value) {
        report!("не удалось сохранить {what}: {error}");
        let queue = FAILURES.get_or_init(|| Mutex::new(Vec::new()));
        let mut guard = queue.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = (what.to_owned(), error.clone());
        if !guard.contains(&entry) {
            guard.push(entry);
            if guard.len() > 4 {
                guard.remove(0);
            }
        }
    }
}

/// Failures collected by background state saves for the next UI tick.
pub fn take_failures() -> Vec<(String, String)> {
    let Some(queue) = FAILURES.get() else {
        return Vec::new();
    };
    std::mem::take(&mut *queue.lock().unwrap_or_else(|poisoned| poisoned.into_inner()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failed_state_save_is_queued_for_the_ui() {
        let _ = take_failures();
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("missing").join("state.json");
        save(&path, &vec![1u32], "размер окна");
        let failures = take_failures();
        assert_eq!(failures.len(), 1, "{failures:?}");
        assert_eq!(failures[0].0, "размер окна");
        assert!(!failures[0].1.is_empty());
    }
}

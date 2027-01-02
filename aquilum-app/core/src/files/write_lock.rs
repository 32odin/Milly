//! Cross-process write locks for conditional file replacement.
//!
//! Every conditional write takes a sharded sidecar lock in the temporary
//! directory and, when the target exists, an exclusive OS lock on the target
//! file itself. The sidecar serializes Milly writers that hash to the same
//! shard even though the atomic commit replaces the target inode, while the
//! target lock lets cooperative editors observe the same lock and blocks
//! in-place writes on platforms with mandatory locks (Windows). When the
//! system temporary directory is inaccessible, the sidecar directory falls
//! back to a hidden folder beside the target file.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant};

const LOCK_TIMEOUT: Duration = Duration::from_secs(5);
const RETRY_DELAY: Duration = Duration::from_millis(10);

pub(crate) struct WriteLock {
    _sidecar: File,
    target: Option<File>,
}

impl WriteLock {
    pub(crate) fn acquire(path: &Path) -> io::Result<Self> {
        let sidecar = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(sidecar_path(path)?)?;
        lock_with_timeout(&sidecar)?;
        let target = match File::open(path) {
            Ok(file) => {
                lock_with_timeout(&file)?;
                Some(file)
            }
            Err(error) if error.kind() == ErrorKind::NotFound => None,
            Err(error) => return Err(error),
        };
        Ok(Self {
            _sidecar: sidecar,
            target,
        })
    }

    pub(crate) fn target_hash(&mut self) -> io::Result<Option<String>> {
        let Some(file) = self.target.as_mut() else {
            return Ok(None);
        };
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(Some(blake3::hash(&bytes).to_hex().to_string()))
    }
}

fn lock_with_timeout(file: &File) -> io::Result<()> {
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(()),
            Err(TryLockError::WouldBlock) => {
                if start.elapsed() >= LOCK_TIMEOUT {
                    return Err(io::Error::new(
                        ErrorKind::TimedOut,
                        "timed out waiting for the file write lock",
                    ));
                }
                thread::sleep(RETRY_DELAY);
            }
            Err(TryLockError::Error(error)) => return Err(error),
        }
    }
}

/// A bounded set of sidecar lock files (256 shards) keeps the temporary lock
/// directory from accumulating one file per path ever written.
const LOCK_SHARDS: usize = 256;

fn lock_directory(path: &Path) -> io::Result<PathBuf> {
    let primary = std::env::temp_dir().join("milly-write-locks");
    let app_data = crate::paths::data_dir(crate::paths::APP_ID).map(|directory| directory.join("write-locks"));
    lock_directory_with(path, &primary, app_data.as_deref())
}

fn lock_directory_with(path: &Path, primary: &Path, app_data: Option<&Path>) -> io::Result<PathBuf> {
    let candidates = [
        Some(primary.to_path_buf()),
        app_data.map(Path::to_path_buf),
        path.parent().map(|parent| parent.join(".milly-write-locks")),
    ];
    let mut first_error = None;
    for candidate in candidates.into_iter().flatten() {
        match fs::create_dir_all(&candidate) {
            Ok(()) => return Ok(candidate),
            Err(error) => {
                if first_error.is_none() {
                    first_error = Some(error);
                }
            }
        }
    }
    Err(first_error.unwrap_or_else(|| io::Error::other("no writable lock directory")))
}

fn sidecar_path(path: &Path) -> io::Result<PathBuf> {
    let directory = lock_directory(path)?;
    let canonical = fs::canonicalize(path).unwrap_or_else(|_| {
        let parent = path
            .parent()
            .and_then(|parent| fs::canonicalize(parent).ok())
            .unwrap_or_else(|| PathBuf::from("."));
        parent.join(path.file_name().unwrap_or_default())
    });
    #[cfg(windows)]
    let key = canonical.to_string_lossy().to_lowercase();
    #[cfg(not(windows))]
    let key = canonical.to_string_lossy().into_owned();
    let hash = blake3::hash(key.as_bytes()).to_hex().to_string();
    let shard = u8::from_str_radix(&hash[..2], 16).unwrap_or(0) as usize % LOCK_SHARDS;
    Ok(directory.join(format!("{shard:02x}.lock")))
}

#[cfg(test)]
mod tests {
    use super::{LOCK_SHARDS, WriteLock, lock_directory_with, sidecar_path};
    use std::collections::HashSet;
    use std::fs;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn sidecar_locks_use_a_bounded_set_of_shards() {
        let directory = tempfile::tempdir().unwrap();
        let mut names = HashSet::new();
        for index in 0..2000 {
            let target = directory.path().join(format!("note-{index}.md"));
            let sidecar = sidecar_path(&target).unwrap();
            names.insert(sidecar.file_name().unwrap().to_os_string());
        }
        assert!(!names.is_empty() && names.len() <= LOCK_SHARDS, "{names:?}");
    }

    #[test]
    fn an_unavailable_temp_directory_prefers_the_app_data_fallback() {
        let directory = tempfile::tempdir().unwrap();
        let blocker = directory.path().join("not-a-directory");
        fs::write(&blocker, "x").unwrap();
        let app_data = directory.path().join("app-data").join("write-locks");
        let target = directory.path().join("vault").join("note.md");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        let fallback = lock_directory_with(&target, &blocker, Some(&app_data)).unwrap();
        assert_eq!(fallback, app_data);
        assert!(fallback.is_dir());
        assert!(!target.parent().unwrap().join(".milly-write-locks").exists());
    }

    #[test]
    fn a_missing_app_data_fallback_lands_next_to_the_target() {
        let directory = tempfile::tempdir().unwrap();
        let blocker = directory.path().join("not-a-directory");
        fs::write(&blocker, "x").unwrap();
        let target = directory.path().join("vault").join("note.md");
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        let fallback = lock_directory_with(&target, &blocker, None).unwrap();
        assert_eq!(fallback, target.parent().unwrap().join(".milly-write-locks"));
        assert!(fallback.is_dir());
    }

    #[test]
    fn a_second_writer_waits_for_the_lock() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("note.md");
        fs::write(&path, "before").unwrap();

        let lock = WriteLock::acquire(&path).unwrap();
        let (started, waiting) = mpsc::channel();
        let (finished, done) = mpsc::channel();
        let worker_path = path.clone();
        let worker = thread::spawn(move || {
            started.send(()).unwrap();
            let result = WriteLock::acquire(&worker_path).map(|_| ());
            finished.send(result.is_ok()).unwrap();
        });

        waiting.recv().unwrap();
        thread::sleep(Duration::from_millis(100));
        assert!(
            done.try_recv().is_err(),
            "second writer must block on the lock"
        );
        drop(lock);
        assert!(done.recv_timeout(Duration::from_secs(2)).unwrap());
        worker.join().unwrap();
    }
}

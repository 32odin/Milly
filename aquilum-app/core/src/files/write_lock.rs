//! Cross-process write locks for conditional file replacement.
//!
//! Every conditional write takes a per-path sidecar lock in a folder of the
//! current user and, when the target exists, an exclusive OS lock on the target
//! file itself. The sidecar serializes all Milly writers even though the
//! atomic commit replaces the target inode, while the target lock lets
//! cooperative editors observe the same lock and blocks in-place writes on
//! platforms with mandatory locks (Windows).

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

/// A folder of this user. In the shared `/tmp` another user could create it
/// first and make every conditional write fail.
fn lock_directory() -> PathBuf {
    #[cfg(all(unix, not(target_os = "macos"), not(target_os = "android")))]
    {
        let absolute = |name| std::env::var_os(name).map(PathBuf::from).filter(|path| path.is_absolute());
        if let Some(cache) = absolute("XDG_CACHE_HOME").or_else(|| absolute("HOME").map(|home| home.join(".cache"))) {
            return cache.join("milly").join("write-locks");
        }
    }
    std::env::temp_dir().join("milly-write-locks")
}

fn sidecar_path(path: &Path) -> io::Result<PathBuf> {
    let directory = lock_directory();
    fs::create_dir_all(&directory)?;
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
    Ok(directory.join(format!("{hash}.lock")))
}

#[cfg(test)]
mod tests {
    use super::WriteLock;
    use std::fs;
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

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

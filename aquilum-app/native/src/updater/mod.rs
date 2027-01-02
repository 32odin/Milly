mod apply;
pub mod attempts;
mod release;
#[cfg(target_os = "macos")]
mod tar;
#[cfg(test)]
mod tests;

use std::fs::{self, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

pub use attempts::Attempt;
use release::{PUBLIC_KEY, Release, find, verify_file, verify_name};

pub use apply::{apply, cleanup_attempt};
pub(crate) use apply::append_log;

const CHUNK: usize = 64 * 1024;
const MAX_DOWNLOAD: u64 = 512 * 1024 * 1024;
const PAYLOAD_FILE: &str = "update-payload.bin";
const PARTIAL_FILE: &str = "update-payload.part";

fn cleanup_payload(data_dir: &Path) {
    let _ = fs::remove_file(data_dir.join(PARTIAL_FILE));
    let _ = fs::remove_file(data_dir.join(PAYLOAD_FILE));
}

#[derive(Clone, Debug, PartialEq)]
pub enum Status {
    Idle,
    Checking,
    Latest,
    Available(Release),
    Downloading { version: String, done: u64, total: Option<u64> },
    Ready(String),
    Installing,
    Failed(String),
    ManualRequired { version: String, url: String },
}

#[derive(Clone)]
pub struct Updater {
    data_dir: PathBuf,
    status: Arc<Mutex<Status>>,
    payload: Arc<Mutex<Option<(String, String, PathBuf)>>>,
    wake: Arc<dyn Fn() + Send + Sync>,
}

pub const ASKS: bool = cfg!(target_os = "android");

pub fn available() -> bool {
    (cfg!(feature = "installed") || ASKS) && apply::supported() && !crate::paths::portable()
}

impl Updater {
    pub fn new(data_dir: PathBuf, wake: Arc<dyn Fn() + Send + Sync>) -> Updater {
        let status = match Attempt::check_on_start(&data_dir, env!("CARGO_PKG_VERSION")) {
            Some(attempt) => Status::ManualRequired { version: attempt.version, url: attempt.url },
            None => Status::Idle,
        };
        Updater { data_dir, status: Arc::new(Mutex::new(status)), payload: Arc::new(Mutex::new(None)), wake }
    }

    pub fn status(&self) -> Status {
        self.status.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }

    fn set(&self, status: Status) {
        *self.status.lock().unwrap_or_else(|e| e.into_inner()) = status;
        (self.wake)();
    }

    fn busy(&self) -> bool {
        matches!(self.status(), Status::Checking | Status::Downloading { .. } | Status::Ready(_) | Status::Installing)
    }

    pub fn check(&self) {
        if !available() || self.busy() {
            return;
        }
        Attempt::clear(&self.data_dir);
        cleanup_payload(&self.data_dir);
        self.run(|_| match find() {
            Ok(Some(release)) => Status::Available(release),
            Ok(None) => Status::Latest,
            Err(error) => Status::Failed(error),
        });
    }

    fn run(&self, job: impl FnOnce(&Updater) -> Status + Send + 'static) {
        self.set(Status::Checking);
        let this = self.clone();
        if let Err(error) = aquilum_core::threads::background("обновление", move || this.set(job(&this))) {
            self.set(Status::Failed(error.to_string()));
        }
    }

    pub fn install(&self) {
        if !available() || self.busy() || matches!(self.status(), Status::ManualRequired { .. }) {
            return;
        }
        let found = match self.status() {
            Status::Available(release) => Some(release),
            _ => None,
        };
        self.run(move |this| {
            let result = found.map_or_else(find, |release| Ok(Some(release))).and_then(|release| match release {
                Some(release) => this.download(&release).map(|()| Some(release.version)),
                None => Ok(None),
            });
            match result {
                Ok(Some(version)) => Status::Ready(version),
                Ok(None) => Status::Latest,
                Err(error) => Status::Failed(error),
            }
        });
    }

    fn download(&self, release: &Release) -> Result<(), String> {
        cleanup_payload(&self.data_dir);
        self.set(Status::Downloading { version: release.version.clone(), done: 0, total: None });
        let agent = aquilum_core::web_agent::agent_for("updates", aquilum_core::web_agent::TRANSFER_TIMEOUT, &release.url);
        let response = agent.get(&release.url).call().map_err(|e| e.to_string())?;
        let total: Option<u64> = response.header("Content-Length").and_then(|v| v.parse().ok());
        if let Some(total) = total
            && total > MAX_DOWNLOAD
        {
            return Err(format!("Размер обновления слишком велик: {total} байт"));
        }
        fs::create_dir_all(&self.data_dir).map_err(|e| e.to_string())?;
        let part = self.data_dir.join(PARTIAL_FILE);
        let final_path = self.data_dir.join(PAYLOAD_FILE);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&part)
            .map_err(|e| format!("{}: {e}", part.display()))?;
        let mut reader = response.into_reader();
        let mut buffer = vec![0u8; CHUNK];
        let mut written = 0u64;
        let result = (|| -> Result<(), String> {
            loop {
                let read = reader.read(&mut buffer).map_err(|e| e.to_string())?;
                if read == 0 {
                    break;
                }
                let next = written
                    .checked_add(read as u64)
                    .ok_or_else(|| "Размер обновления переполнил счётчик".to_owned())?;
                if next > MAX_DOWNLOAD {
                    return Err("Скачанное обновление превысило допустимый размер".to_owned());
                }
                file.write_all(&buffer[..read]).map_err(|e| e.to_string())?;
                written = next;
                self.set(Status::Downloading { version: release.version.clone(), done: written, total });
            }
            if let Some(total) = total
                && written != total
            {
                return Err("Размер скачанного обновления не совпал с заголовком".to_owned());
            }
            file.flush().map_err(|e| e.to_string())?;
            file.sync_all().map_err(|e| e.to_string())
        })();
        drop(file);
        if let Err(error) = result {
            let _ = fs::remove_file(&part);
            return Err(error);
        }
        if let Err(error) = verify_file(&part, &release.signature, PUBLIC_KEY).and_then(|()| verify_name(release)) {
            let _ = fs::remove_file(&part);
            return Err(error);
        }
        if let Err(error) = fs::rename(&part, &final_path) {
            let _ = fs::remove_file(&part);
            return Err(error.to_string());
        }
        *self.payload.lock().unwrap_or_else(|e| e.into_inner()) =
            Some((release.version.clone(), release.url.clone(), final_path));
        Ok(())
    }

    pub fn record_attempt(&self, version: &str, url: &str) {
        Attempt::record(&self.data_dir, version, url);
    }

    pub fn fail(&self, error: String) {
        cleanup_payload(&self.data_dir);
        self.set(Status::Failed(error));
    }

    #[cfg(test)]
    pub fn downloaded(&self, version: &str) {
        self.set(Status::Ready(version.to_owned()));
    }

    #[cfg(test)]
    pub fn offer(&self, version: &str) {
        self.set(Status::Available(Release { version: version.to_owned(), url: String::new(), signature: String::new() }));
    }

    pub fn handed_off(&self) {
        Attempt::clear(&self.data_dir);
        cleanup_payload(&self.data_dir);
        self.set(Status::Idle);
    }

    pub fn take_ready(&self) -> Option<(String, String, PathBuf)> {
        if !matches!(self.status(), Status::Ready(_)) {
            return None;
        }
        let payload = self.payload.lock().unwrap_or_else(|e| e.into_inner()).take()?;
        self.set(Status::Installing);
        Some(payload)
    }
}

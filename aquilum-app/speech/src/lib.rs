//! Local speech engine, audio pipeline, model catalog and WAV/file transcription.
//!
//! The crate is a leaf: host adapters inject network transfer and thread
//! counts; plugins only see the permission-gated API in `milly-api` (ADR-0068).

mod align;
mod catalog;
mod dtln;
mod engine;
mod fetch;
mod file;
mod finals;
mod gain;
mod mix;
mod session;
mod spawn;
mod store;
mod track;
mod unpack;
mod voice;

pub use catalog::Tier;
pub use fetch::Downloader;
pub use file::{Wav, decode_wav, ready, transcribe_samples, transcribe_wav};
pub use session::{Session, Update};
pub use spawn::Spawner;
pub use store::{Failure, disk_bytes, install, installed, missing_bytes, remove, tidy};

use std::path::{Path, PathBuf};

pub fn root(data_dir: &Path) -> PathBuf {
    data_dir.join("speech")
}

pub fn supported() -> bool {
    catalog::ENGINE.is_some()
}

#[cfg(test)]
mod tests;

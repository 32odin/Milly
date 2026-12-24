//! Thin adapter: local speech engine, audio pipeline, catalog and store
//! primitives live in `milly-speech` (ADR-0068). Core wires the existing
//! TLS/proxy-aware HTTP agent and default thread counts.

use std::io::Read;
use std::path::Path;
use std::sync::atomic::AtomicBool;
use std::thread::JoinHandle;

pub use milly_speech::{
    Failure, Tier, Update, Wav, decode_wav, disk_bytes, installed, missing_bytes, ready, remove,
    root, supported, tidy,
};

struct WebDownload;

impl milly_speech::Downloader for WebDownload {
    fn open(&self, url: &str) -> Result<Box<dyn Read>, Failure> {
        let agent = crate::web_agent::agent_for("speech", crate::web_agent::TRANSFER_TIMEOUT, url);
        let response = agent
            .get(url)
            .call()
            .map_err(|error| Failure::Network(error.to_string()))?;
        Ok(response.into_reader())
    }
}

struct CoreSpawner;

impl milly_speech::Spawner for CoreSpawner {
    fn spawn(&self, name: &str, job: Box<dyn FnOnce() + Send>) -> Result<JoinHandle<()>, String> {
        crate::threads::background(name, job).map_err(|error| error.to_string())
    }
}

pub struct Session(milly_speech::Session);

impl Session {
    pub fn open(root: &Path, threads: usize, english: bool) -> Result<Session, String> {
        milly_speech::Session::open(root, threads, english, &CoreSpawner).map(Session)
    }

    pub fn set_terms(&mut self, terms: &[String]) {
        self.0.set_terms(terms);
    }

    pub fn start(&mut self, lanes: &[Vec<u32>]) -> Result<(), String> {
        self.0.start(lanes)
    }

    pub fn process_microphone(&mut self, microphone: usize, reference: Option<usize>) {
        self.0.process_microphone(microphone, reference);
    }

    pub fn retune(&mut self, channel: usize, feed: usize, rate: u32) -> Result<(), String> {
        self.0.retune(channel, feed, rate)
    }

    pub fn heard(&self, channel: usize) -> bool {
        self.0.heard(channel)
    }

    pub fn push(&mut self, channel: usize, feed: usize, samples: &[f32]) {
        self.0.push(channel, feed, samples);
    }

    pub fn pull(&mut self, elapsed: std::time::Duration, out: &mut Vec<(usize, Update)>) {
        self.0.pull(elapsed, out);
    }

    pub fn finish(&mut self, out: &mut Vec<(usize, Update)>) {
        self.0.finish(out);
    }
}

pub fn install(
    root: &Path,
    tier: Tier,
    english: bool,
    progress: &mut dyn FnMut(u64, u64),
    cancel: &AtomicBool,
) -> Result<(), Failure> {
    milly_speech::install(root, tier, english, progress, cancel, &WebDownload)
}

pub fn transcribe_samples(root: &Path, samples: &[f32]) -> Result<String, String> {
    milly_speech::transcribe_samples(
        root,
        samples,
        crate::threads::count(crate::threads::Work::Burst),
    )
}

pub fn transcribe_wav(root: &Path, path: &Path) -> Result<(String, Wav), String> {
    milly_speech::transcribe_wav(
        root,
        path,
        crate::threads::count(crate::threads::Work::Burst),
    )
}

#[cfg(test)]
#[path = "session_tests.rs"]
mod tests;

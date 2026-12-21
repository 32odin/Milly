use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::Duration;

use aquilum_core::Core;
use aquilum_core::search::error::SearchError;
use aquilum_core::search::models::SearchResponse;
use aquilum_core::search::query::Request;
use aquilum_core::text::cancel::{Cancel, Generation};

use super::{Answer, Failure, SearchMode, SearchRow};

const TYPING_DELAY: Duration = Duration::from_millis(70);

pub(in crate::app) struct Found {
    pub(super) generation: u64,
    pub(super) response: Result<Answer, Failure>,
}

struct Ask {
    workspace: PathBuf,
    query: String,
    mode: SearchMode,
    cancel: Cancel,
}

pub(super) struct Worker {
    asks: Sender<Ask>,
    generation: Generation,
}

impl Worker {
    pub(super) fn spawn(core: Arc<Core>, found: Sender<Found>, wake: Arc<dyn Fn() + Send + Sync>) -> Self {
        let (asks, inbox) = channel();
        let started = aquilum_core::threads::spawn("поиск Ctrl+O", move || serve(&core, &inbox, &found, &*wake));
        if let Err(error) = started {
            report!("поток поиска не запущен: {error}");
        }
        Self { asks, generation: Generation::default() }
    }

    pub(super) fn ask(&self, workspace: PathBuf, query: String, mode: SearchMode) {
        let cancel = self.generation.next();
        let _ = self.asks.send(Ask { workspace, query, mode, cancel });
    }

    pub(super) fn stop(&self) {
        self.generation.stop();
    }

    pub(super) fn current(&self) -> u64 {
        self.generation.current()
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.generation.stop();
    }
}

fn latest(inbox: &Receiver<Ask>, mut ask: Ask) -> Option<Ask> {
    loop {
        match inbox.recv_timeout(TYPING_DELAY) {
            Ok(newer) => ask = newer,
            Err(RecvTimeoutError::Timeout) => return Some(ask),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

fn lexical(core: &Core, ask: &Ask) -> Result<SearchResponse, SearchError> {
    let request = Request { cancel: ask.cancel.clone(), ..Request::new(&ask.query) };
    core.search.search(&ask.workspace.to_string_lossy(), &request)
}

fn answer(response: SearchResponse) -> Answer {
    let SearchResponse { query_terms, results, status, .. } = response;
    let rows = results
        .into_iter()
        .map(|result| SearchRow { result, line: None, semantic: false, lexical: true })
        .collect();
    Answer { rows, terms: query_terms, status }
}

fn serve(core: &Core, inbox: &Receiver<Ask>, found: &Sender<Found>, wake: &(dyn Fn() + Send + Sync)) {
    while let Ok(first) = inbox.recv() {
        let Some(ask) = latest(inbox, first) else { return };
        let result = match ask.mode {
            SearchMode::Regex => match super::regex::search(&ask.workspace, &ask.query, &ask.cancel) {
                Ok(response) => Ok(answer(response)),
                Err(SearchError::Cancelled) => continue,
                Err(error) => Err(Failure::Lexical(format!("{error:?}"))),
            },
            SearchMode::Lexical => match lexical(core, &ask) {
                Ok(response) => Ok(answer(response)),
                Err(SearchError::Cancelled) => continue,
                Err(error) => Err(Failure::Lexical(format!("{error:?}"))),
            },
            SearchMode::Semantic => super::semantic::search(core, &ask.workspace, &ask.query, None),
            SearchMode::Hybrid => match lexical(core, &ask) {
                Ok(lexical) => super::semantic::search(core, &ask.workspace, &ask.query, Some(lexical)),
                Err(SearchError::Cancelled) => continue,
                Err(error) => Err(Failure::Lexical(format!("{error:?}"))),
            },
        };
        if ask.cancel.is_cancelled() {
            continue;
        }
        if found.send(Found { generation: ask.cancel.generation(), response: result }).is_err() {
            return;
        }
        wake();
    }
}

#[cfg(all(test, feature = "memory-probe"))]
impl Found {
    pub fn generation(&self) -> u64 {
        self.generation
    }
}

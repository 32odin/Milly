use std::sync::{Arc, Mutex};

use milly_api::{DocumentApi, DocumentInfo, Error};

/// Shared document state for plugins (ADR-0021). Native sets the active
/// document before a command runs and drains `open` requests afterwards; the
/// queue itself never touches the file tree or the reader.
#[derive(Clone, Default)]
pub struct DocumentQueue {
    state: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    active: Option<DocumentInfo>,
    open: Vec<String>,
}

impl DocumentQueue {
    pub fn new() -> Self {
        DocumentQueue::default()
    }

    /// Publish what the active tab shows (or `None` when nothing is open).
    pub fn set_active(&self, info: Option<DocumentInfo>) {
        if let Ok(mut state) = self.state.lock() {
            state.active = info;
        }
    }

    /// Take the paths a plugin asked to open, in request order.
    pub fn take_open(&self) -> Vec<String> {
        match self.state.lock() {
            Ok(mut state) => std::mem::take(&mut state.open),
            Err(_) => Vec::new(),
        }
    }
}

impl DocumentApi for DocumentQueue {
    fn active(&self) -> Option<DocumentInfo> {
        self.state.lock().ok().and_then(|state| state.active.clone())
    }

    fn open(&mut self, path: &str) -> Result<(), Error> {
        let path = path.trim();
        if path.is_empty() {
            return Err(Error::Document("empty path".into()));
        }
        match self.state.lock() {
            Ok(mut state) => {
                if !state.open.iter().any(|queued| queued == path) {
                    state.open.push(path.to_owned());
                }
                Ok(())
            }
            Err(_) => Err(Error::Document("document queue is poisoned".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(path: &str, format: &str) -> DocumentInfo {
        DocumentInfo {
            path: path.into(),
            title: path.into(),
            format: format.into(),
            pages: 10,
            position: 0.25,
        }
    }

    #[test]
    fn the_active_document_is_visible_to_plugins() {
        let queue = DocumentQueue::new();
        assert_eq!(queue.active(), None);

        queue.set_active(Some(info("Books/a.epub", "epub")));
        let active = queue.active().expect("active document");
        assert_eq!(active.path, "Books/a.epub");
        assert_eq!(active.format, "epub");

        queue.set_active(None);
        assert_eq!(queue.active(), None);
    }

    #[test]
    fn opens_are_queued_in_order_and_deduplicated() {
        let mut queue = DocumentQueue::new();
        queue.open("Books/a.pdf").unwrap();
        queue.open("Books/b.epub").unwrap();
        queue.open("Books/a.pdf").unwrap();

        assert_eq!(queue.take_open(), ["Books/a.pdf", "Books/b.epub"]);
        assert!(queue.take_open().is_empty());
    }

    #[test]
    fn an_empty_path_is_rejected() {
        let mut queue = DocumentQueue::new();
        assert!(matches!(queue.open("  "), Err(Error::Document(_))));
    }
}

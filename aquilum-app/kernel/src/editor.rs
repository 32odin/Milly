use std::sync::{Arc, Mutex};

use milly_api::EditorApi;

/// Queue between a plugin command and the native editor. Commands run on the
/// UI thread but must not borrow widgets; insertions are applied after the
/// command returns.
#[derive(Clone, Default)]
pub struct EditorQueue {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    path: Option<String>,
    insertions: Vec<String>,
}

impl EditorQueue {
    pub fn new() -> Self {
        EditorQueue::default()
    }

    /// Called by the host before a plugin command runs.
    pub fn set_note(&self, path: Option<String>) {
        if let Ok(mut state) = self.inner.lock() {
            state.path = path;
        }
    }

    /// Take pending insertions; the editor applies them in order.
    pub fn take(&self) -> Vec<String> {
        self.inner
            .lock()
            .map(|mut state| std::mem::take(&mut state.insertions))
            .unwrap_or_default()
    }
}

impl EditorApi for EditorQueue {
    fn note_path(&self) -> Option<String> {
        self.inner.lock().ok()?.path.clone()
    }

    fn insert_text(&mut self, text: &str) {
        if let Ok(mut state) = self.inner.lock() {
            state.insertions.push(text.to_owned());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insertions_are_queued_and_taken_once() {
        let queue = EditorQueue::new();
        queue.set_note(Some("C:/vault/a.md".into()));
        let mut api: Box<dyn EditorApi> = Box::new(queue.clone());
        assert_eq!(api.note_path().as_deref(), Some("C:/vault/a.md"));
        api.insert_text("one");
        api.insert_text("two");
        assert_eq!(queue.take(), ["one", "two"]);
        assert!(queue.take().is_empty());
    }
}

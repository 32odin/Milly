use std::ops::Range;
use std::sync::{Arc, Mutex};

use milly_api::EditorApi;

/// One queued editor change. Byte offsets refer to the text as it is when the
/// change is applied, so a plugin that queues several edits must account for the
/// earlier ones.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextEdit {
    /// Replace the current selection.
    Insert(String),
    /// Replace a byte range with new text (ADR-0019).
    Replace { range: Range<usize>, text: String },
}

/// Queue between a plugin command and the native editor. Commands run on the UI
/// thread but must not borrow widgets; edits are applied after the command.
#[derive(Clone, Default)]
pub struct EditorQueue {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    path: Option<String>,
    edits: Vec<TextEdit>,
    /// Whether the active plugin may queue edits (`vault_write`). Fail closed.
    allowed: bool,
    denied: usize,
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

    /// Allow or deny queued edits; returns the previous setting.
    pub(crate) fn set_allowed(&self, allowed: bool) -> bool {
        self.inner
            .lock()
            .map(|mut state| {
                let previous = state.allowed;
                state.allowed = allowed;
                previous
            })
            .unwrap_or(false)
    }

    /// Number of edits rejected since the last call.
    pub(crate) fn take_denied(&self) -> usize {
        self.inner
            .lock()
            .map(|mut state| std::mem::take(&mut state.denied))
            .unwrap_or(0)
    }

    /// Take pending edits; the editor applies them in order.
    pub fn take(&self) -> Vec<TextEdit> {
        self.inner
            .lock()
            .map(|mut state| std::mem::take(&mut state.edits))
            .unwrap_or_default()
    }
}

impl EditorApi for EditorQueue {
    fn note_path(&self) -> Option<String> {
        self.inner.lock().ok()?.path.clone()
    }

    fn insert_text(&mut self, text: &str) {
        if let Ok(mut state) = self.inner.lock() {
            if state.allowed {
                state.edits.push(TextEdit::Insert(text.to_owned()));
            } else {
                state.denied += 1;
            }
        }
    }

    fn replace_range(&mut self, range: Range<usize>, text: &str) {
        if let Ok(mut state) = self.inner.lock() {
            if state.allowed {
                state.edits.push(TextEdit::Replace {
                    range,
                    text: text.to_owned(),
                });
            } else {
                state.denied += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_are_queued_and_taken_once() {
        let queue = EditorQueue::new();
        queue.set_note(Some("C:/vault/a.md".into()));
        queue.set_allowed(true);
        let mut api: Box<dyn EditorApi> = Box::new(queue.clone());
        assert_eq!(api.note_path().as_deref(), Some("C:/vault/a.md"));
        api.insert_text("one");
        api.replace_range(0..1, "two");
        assert_eq!(
            queue.take(),
            [
                TextEdit::Insert("one".into()),
                TextEdit::Replace {
                    range: 0..1,
                    text: "two".into()
                }
            ]
        );
        assert!(queue.take().is_empty());
    }

    #[test]
    fn edits_are_dropped_until_write_is_allowed() {
        let queue = EditorQueue::new();
        let mut api: Box<dyn EditorApi> = Box::new(queue.clone());
        api.insert_text("denied");
        api.replace_range(0..1, "denied");
        assert!(queue.take().is_empty());
        assert_eq!(queue.take_denied(), 2);

        queue.set_allowed(true);
        api.insert_text("allowed");
        assert_eq!(queue.take(), [TextEdit::Insert("allowed".into())]);
        assert_eq!(queue.take_denied(), 0);
    }
}

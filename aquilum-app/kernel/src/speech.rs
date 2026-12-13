use std::sync::{Arc, Mutex};

use milly_api::{SpeechAction, SpeechApi};

/// Queue between a plugin command and the native dictation pipeline. Commands
/// report state and request actions; the app applies them afterwards.
#[derive(Clone, Default)]
pub struct SpeechQueue {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    active: bool,
    paused: bool,
    ready: bool,
    source: String,
    allowed: bool,
    actions: Vec<SpeechAction>,
}

impl SpeechQueue {
    pub fn new() -> Self {
        SpeechQueue::default()
    }

    pub fn set_context(&self, active: bool, paused: bool, ready: bool, source: String) {
        if let Ok(mut state) = self.inner.lock() {
            state.active = active;
            state.paused = paused;
            state.ready = ready;
            state.source = source;
        }
    }

    pub fn set_allowed(&self, allowed: bool) {
        if let Ok(mut state) = self.inner.lock() {
            state.allowed = allowed;
        }
    }

    pub fn take_actions(&self) -> Vec<SpeechAction> {
        self.inner
            .lock()
            .map(|mut state| std::mem::take(&mut state.actions))
            .unwrap_or_default()
    }
}

impl SpeechApi for SpeechQueue {
    fn active(&self) -> bool {
        self.inner.lock().map(|state| state.active).unwrap_or(false)
    }

    fn paused(&self) -> bool {
        self.inner.lock().map(|state| state.paused).unwrap_or(false)
    }

    fn ready(&self) -> bool {
        self.inner.lock().map(|state| state.ready).unwrap_or(false)
    }

    fn source(&self) -> String {
        self.inner
            .lock()
            .map(|state| state.source.clone())
            .unwrap_or_default()
    }

    fn control(&mut self, action: SpeechAction) -> bool {
        let Ok(mut state) = self.inner.lock() else {
            return false;
        };
        if !state.allowed {
            return false;
        }
        state.actions.push(action);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_need_the_microphone_permission() {
        let speech = SpeechQueue::new();
        speech.set_context(true, true, false, "microphone".into());
        assert!(speech.active() && speech.paused() && !speech.ready());
        assert_eq!(speech.source(), "microphone");
        let mut api = speech.clone();
        assert!(!api.control(SpeechAction::Pause));
        assert!(speech.take_actions().is_empty());

        speech.set_allowed(true);
        assert!(api.control(SpeechAction::Resume));
        assert!(api.control(SpeechAction::Toggle));
        assert_eq!(
            speech.take_actions(),
            [SpeechAction::Resume, SpeechAction::Toggle]
        );
        assert!(speech.take_actions().is_empty());
    }
}

use std::sync::{Arc, Mutex};

use milly_api::SpeechApi;

/// Queue between a plugin command and the native dictation pipeline. The
/// command only asks for a toggle; the app starts/stops dictation afterwards.
#[derive(Clone, Default)]
pub struct SpeechQueue {
    inner: Arc<Mutex<State>>,
}

#[derive(Default)]
struct State {
    active: bool,
    allowed: bool,
    toggle: bool,
}

impl SpeechQueue {
    pub fn new() -> Self {
        SpeechQueue::default()
    }

    pub fn set_context(&self, active: bool) {
        if let Ok(mut state) = self.inner.lock() {
            state.active = active;
        }
    }

    pub fn set_allowed(&self, allowed: bool) {
        if let Ok(mut state) = self.inner.lock() {
            state.allowed = allowed;
        }
    }

    pub fn take_toggle(&self) -> bool {
        self.inner
            .lock()
            .map(|mut state| std::mem::take(&mut state.toggle))
            .unwrap_or(false)
    }
}

impl SpeechApi for SpeechQueue {
    fn active(&self) -> bool {
        self.inner.lock().map(|state| state.active).unwrap_or(false)
    }

    fn toggle(&mut self) -> bool {
        let Ok(mut state) = self.inner.lock() else {
            return false;
        };
        if !state.allowed {
            return false;
        }
        state.toggle = true;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_need_the_microphone_permission() {
        let speech = SpeechQueue::new();
        speech.set_context(true);
        assert!(speech.active());
        let mut api = speech.clone();
        assert!(!api.toggle());
        assert!(!speech.take_toggle());

        speech.set_allowed(true);
        assert!(api.toggle());
        assert!(speech.take_toggle());
        assert!(!speech.take_toggle());
    }
}

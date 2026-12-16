use std::sync::{Arc, Mutex};

use milly_api::{SpeechAction, SpeechApi, SpeechEvent, SpeechHandler, Subscription};

/// Queue between a plugin command and the native dictation pipeline. Commands
/// report state and request actions; the app applies them afterwards.
#[derive(Clone, Default)]
pub struct SpeechQueue {
    inner: Arc<Mutex<State>>,
    subscribers: Arc<Mutex<Subscribers>>,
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

/// Dictation observers (ADR-0018). Kept on a separate lock so a handler can
/// still read `active()`/`source()` without a deadlock.
#[derive(Default)]
struct Subscribers {
    handlers: Vec<(Subscription, SpeechHandler)>,
    next: u64,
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

    /// Deliver a partial/final result to observers (ADR-0018). Observation
    /// only: the host still inserts the text into the editor.
    pub fn emit(&self, event: &SpeechEvent) {
        if let Ok(mut subscribers) = self.subscribers.lock() {
            for (_, handler) in &mut subscribers.handlers {
                handler(event);
            }
        }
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

    fn subscribe(&mut self, handler: SpeechHandler) -> Subscription {
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|error| error.into_inner());
        subscribers.next += 1;
        let subscription = Subscription::new(subscribers.next);
        subscribers.handlers.push((subscription, handler));
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let mut subscribers = self.subscribers.lock().unwrap_or_else(|error| error.into_inner());
        let before = subscribers.handlers.len();
        subscribers.handlers.retain(|(token, _)| *token != subscription);
        subscribers.handlers.len() != before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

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

    #[test]
    fn cancelled_speech_subscribers_stop_receiving_results() {
        let speech = SpeechQueue::new();
        let seen = Arc::new(AtomicUsize::new(0));
        let sink = Arc::clone(&seen);
        let subscription = speech.clone().subscribe(Box::new(move |_event: &SpeechEvent| {
            sink.fetch_add(1, Ordering::SeqCst);
        }));
        assert!(speech.clone().cancel(subscription));
        assert!(!speech.clone().cancel(subscription));
        speech.emit(&SpeechEvent {
            text: "hello".into(),
            is_final: true,
        });
        assert_eq!(seen.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn subscribers_observe_partial_and_final_results() {
        let speech = SpeechQueue::new();
        let partial = Arc::new(AtomicUsize::new(0));
        let finals = Arc::new(AtomicUsize::new(0));
        let (partial_sink, finals_sink) = (Arc::clone(&partial), Arc::clone(&finals));
        speech.clone().subscribe(Box::new(move |event: &SpeechEvent| {
            let counter = if event.is_final { &finals_sink } else { &partial_sink };
            counter.fetch_add(1, Ordering::SeqCst);
        }));

        speech.emit(&SpeechEvent { text: "hel".into(), is_final: false });
        speech.emit(&SpeechEvent { text: "hello".into(), is_final: true });
        speech.emit(&SpeechEvent { text: "hello world".into(), is_final: true });

        assert_eq!(
            (partial.load(Ordering::SeqCst), finals.load(Ordering::SeqCst)),
            (1, 2),
            "subscribers see every partial and final result"
        );
    }
}

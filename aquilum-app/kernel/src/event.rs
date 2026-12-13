use milly_api::{Event, EventBus, EventHandler, EventKind, Subscription};

/// Plugin event subscriptions. Handlers run on the host thread that emits.
#[derive(Default)]
pub struct EventRegistry {
    handlers: Vec<(EventKind, EventHandler)>,
    next: u64,
}

impl EventRegistry {
    pub fn emit(&mut self, event: &Event) {
        for (kind, handler) in &mut self.handlers {
            if *kind == event.kind {
                handler(event);
            }
        }
    }
}

impl EventBus for EventRegistry {
    fn subscribe(&mut self, kind: EventKind, handler: EventHandler) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.handlers.push((kind, handler));
        subscription
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn a_subscriber_sees_only_its_event_kind() {
        let mut events = EventRegistry::default();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        events.subscribe(
            EventKind::NoteOpened,
            Box::new(move |event| sink.lock().unwrap().push(event.path.clone())),
        );

        events.emit(&Event {
            kind: EventKind::NoteSaved,
            path: Some("saved.md".into()),
        });
        events.emit(&Event {
            kind: EventKind::NoteOpened,
            path: Some("opened.md".into()),
        });

        assert_eq!(
            *seen.lock().unwrap(),
            [Some("opened.md".to_owned())],
            "обработчик получил только своё событие"
        );
    }
}

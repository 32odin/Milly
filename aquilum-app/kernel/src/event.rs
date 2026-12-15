use milly_api::{
    Event, EventActionHandler, EventBus, EventHandler, EventKind, Permissions, Subscription,
};

/// Plugin event subscriptions. Handlers run on the host thread that emits.
#[derive(Default)]
pub struct EventRegistry {
    handlers: Vec<(EventKind, EventHandler)>,
    actions: Vec<Action>,
    next: u64,
}

struct Action {
    kind: EventKind,
    permissions: Permissions,
    handler: EventActionHandler,
}

impl EventRegistry {
    pub fn emit(&mut self, event: &Event) {
        for (kind, handler) in &mut self.handlers {
            if *kind == event.kind {
                handler(event);
            }
        }
    }

    /// Take the action handlers for one event kind while the host applies their
    /// results. Taking them avoids borrowing the whole registry and the host.
    pub fn take_actions(&mut self, kind: EventKind) -> Vec<(Permissions, EventActionHandler)> {
        let mut taken = Vec::new();
        let mut rest = Vec::with_capacity(self.actions.len());
        for action in self.actions.drain(..) {
            if action.kind == kind {
                taken.push((action.permissions, action.handler));
            } else {
                rest.push(action);
            }
        }
        self.actions = rest;
        taken
    }

    pub fn restore_actions(
        &mut self,
        kind: EventKind,
        actions: Vec<(Permissions, EventActionHandler)>,
    ) {
        self.actions.extend(actions.into_iter().map(|(permissions, handler)| Action {
            kind,
            permissions,
            handler,
        }));
    }
}

impl EventBus for EventRegistry {
    fn subscribe(&mut self, kind: EventKind, handler: EventHandler) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.handlers.push((kind, handler));
        subscription
    }

    fn subscribe_actions(
        &mut self,
        kind: EventKind,
        permissions: Permissions,
        handler: EventActionHandler,
    ) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.actions.push(Action {
            kind,
            permissions,
            handler,
        });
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
            from: None,
        });
        events.emit(&Event {
            kind: EventKind::NoteOpened,
            path: Some("opened.md".into()),
            from: None,
        });

        assert_eq!(
            *seen.lock().unwrap(),
            [Some("opened.md".to_owned())],
            "обработчик получил только своё событие"
        );
    }
}

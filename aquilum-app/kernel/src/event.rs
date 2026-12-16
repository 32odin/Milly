use milly_api::{
    Event, EventActionHandler, EventBus, EventHandler, EventKind, Permissions, Subscription,
};

/// Plugin event subscriptions. Handlers run on the host thread that emits.
#[derive(Default)]
pub struct EventRegistry {
    handlers: Vec<Handler>,
    actions: Vec<Action>,
    next: u64,
}

struct Handler {
    subscription: Subscription,
    kind: EventKind,
    handler: EventHandler,
}

struct Action {
    subscription: Subscription,
    kind: EventKind,
    permissions: Permissions,
    handler: EventActionHandler,
}

impl EventRegistry {
    pub fn emit(&mut self, event: &Event) {
        for handler in &mut self.handlers {
            if handler.kind == event.kind {
                (handler.handler)(event);
            }
        }
    }

    /// Take the action handlers for one event kind while the host applies their
    /// results. Taking them avoids borrowing the whole registry and the host.
    pub fn take_actions(
        &mut self,
        kind: EventKind,
    ) -> Vec<(Subscription, Permissions, EventActionHandler)> {
        let mut taken = Vec::new();
        let mut rest = Vec::with_capacity(self.actions.len());
        for action in self.actions.drain(..) {
            if action.kind == kind {
                taken.push((action.subscription, action.permissions, action.handler));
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
        actions: Vec<(Subscription, Permissions, EventActionHandler)>,
    ) {
        self.actions.extend(
            actions
                .into_iter()
                .map(|(subscription, permissions, handler)| Action {
                    subscription,
                    kind,
                    permissions,
                    handler,
                }),
        );
    }
}

impl EventBus for EventRegistry {
    fn subscribe(&mut self, kind: EventKind, handler: EventHandler) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.handlers.push(Handler {
            subscription,
            kind,
            handler,
        });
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
            subscription,
            kind,
            permissions,
            handler,
        });
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let handlers_before = self.handlers.len();
        self.handlers.retain(|handler| handler.subscription != subscription);
        let actions_before = self.actions.len();
        self.actions.retain(|action| action.subscription != subscription);
        self.handlers.len() != handlers_before || self.actions.len() != actions_before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::EventResult;
    use std::sync::{Arc, Mutex};

    #[test]
    fn cancelling_an_event_subscription_stops_delivery() {
        let mut events = EventRegistry::default();
        let seen = Arc::new(Mutex::new(0));
        let sink = Arc::clone(&seen);
        let subscription = events.subscribe(
            EventKind::NoteOpened,
            Box::new(move |_event| *sink.lock().unwrap() += 1),
        );
        let action = events.subscribe_actions(
            EventKind::NoteOpened,
            Permissions::default(),
            Box::new(move |_event| EventResult::default()),
        );
        assert!(events.cancel(subscription));
        assert!(!events.cancel(subscription));
        assert!(events.cancel(action));
        events.emit(&Event {
            kind: EventKind::NoteOpened,
            path: Some("opened.md".into()),
            from: None,
        });
        assert_eq!(*seen.lock().unwrap(), 0);
        assert!(events.take_actions(EventKind::NoteOpened).is_empty());
    }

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

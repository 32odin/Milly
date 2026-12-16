use milly_api::{Slot, Subscription, View, ViewBody, ViewEvent, ViewHandler, ViewId, ViewRegistrar};

/// Plugin views registered by id (ADR-0020). The host renders them in their slot
/// and routes hits back to subscribers; the plugin owns the state and pushes
/// updates by id.
#[derive(Default)]
pub struct ViewRegistry {
    views: Vec<(ViewId, Subscription, View)>,
    handlers: Vec<(Subscription, ViewHandler)>,
    next: u64,
}

impl ViewRegistry {
    pub fn new() -> Self {
        ViewRegistry::default()
    }

    /// Views registered for `slot`, in registration order. The native layer
    /// reads this to render.
    pub fn for_slot(&self, slot: Slot) -> impl Iterator<Item = &View> + '_ {
        self.views
            .iter()
            .map(|(_, _, view)| view)
            .filter(move |view| view.slot == slot)
    }

    /// Route a structured hit to the plugins that subscribed.
    pub fn emit(&mut self, event: &ViewEvent) {
        for (_, handler) in &mut self.handlers {
            handler(event);
        }
    }
}

impl ViewRegistrar for ViewRegistry {
    fn register(&mut self, spec: View) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        let id = spec.view_id();
        match self.views.iter_mut().find(|(existing, ..)| *existing == id) {
            Some((_, slot, existing)) => {
                *slot = subscription;
                *existing = spec;
            }
            None => self.views.push((id, subscription, spec)),
        }
        subscription
    }

    fn update(&mut self, id: &ViewId, body: ViewBody) -> bool {
        match self.views.iter_mut().find(|(existing, ..)| existing == id) {
            Some((_, _, view)) => {
                view.body = body;
                true
            }
            None => false,
        }
    }

    fn subscribe(&mut self, handler: ViewHandler) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.handlers.push((subscription, handler));
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let views_before = self.views.len();
        self.views.retain(|(_, token, _)| *token != subscription);
        let handlers_before = self.handlers.len();
        self.handlers.retain(|(token, _)| *token != subscription);
        self.views.len() != views_before || self.handlers.len() != handlers_before
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Placement, ViewEventKind};
    use std::sync::{Arc, Mutex};

    fn view(id: &str, slot: Slot, body: ViewBody) -> View {
        View {
            id: id.into(),
            slot,
            placement: Placement::Start,
            body,
        }
    }

    #[test]
    fn views_register_per_slot_and_update_by_id() {
        let mut registry = ViewRegistry::new();
        registry.register(view("a", Slot::Statusbar, ViewBody::Text("hi".into())));
        registry.register(view("b", Slot::Overlay, ViewBody::Text("over".into())));

        let statusbar: Vec<&str> = registry
            .for_slot(Slot::Statusbar)
            .map(|view| view.id.as_str())
            .collect();
        assert_eq!(statusbar, ["a"]);

        assert!(registry.update(
            &ViewId::from("a"),
            ViewBody::Button {
                id: "a.go".into(),
                label: "Go".into()
            }
        ));
        assert!(!registry.update(&ViewId::from("missing"), ViewBody::Text("x".into())));
    }

    #[test]
    fn cancelling_a_view_or_handler_stops_it() {
        let mut registry = ViewRegistry::new();
        let view = registry.register(view("a", Slot::Statusbar, ViewBody::Text("hi".into())));
        let seen = Arc::new(Mutex::new(0));
        let sink = Arc::clone(&seen);
        let handler = registry.subscribe(Box::new(move |_event: &ViewEvent| {
            *sink.lock().unwrap() += 1
        }));
        assert!(registry.cancel(view));
        assert!(registry.for_slot(Slot::Statusbar).next().is_none());
        assert!(registry.cancel(handler));
        registry.emit(&ViewEvent {
            view: "a".into(),
            hit: "a.go".into(),
            kind: ViewEventKind::Click,
        });
        assert_eq!(*seen.lock().unwrap(), 0);
    }

    #[test]
    fn subscribers_receive_structured_hits() {
        let mut registry = ViewRegistry::new();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let sink = Arc::clone(&seen);
        registry.subscribe(Box::new(move |event: &ViewEvent| {
            sink.lock().unwrap().push(event.hit.clone())
        }));

        registry.emit(&ViewEvent {
            view: "a".into(),
            hit: "a.go".into(),
            kind: ViewEventKind::Click,
        });
        assert_eq!(*seen.lock().unwrap(), ["a.go"]);
    }
}

use milly_api::{Slot, Subscription, View, ViewBody, ViewEvent, ViewHandler, ViewId, ViewRegistrar};

/// Plugin views registered by id (ADR-0020). The host renders them in their slot
/// and routes hits back to subscribers; the plugin owns the state and pushes
/// updates by id.
#[derive(Default)]
pub struct ViewRegistry {
    views: Vec<(ViewId, View)>,
    handlers: Vec<ViewHandler>,
    next: u64,
}

impl ViewRegistry {
    pub fn new() -> Self {
        ViewRegistry::default()
    }

    /// Views registered for `slot`, in registration order. The native layer
    /// reads this to render.
    pub fn for_slot(&self, slot: Slot) -> impl Iterator<Item = &View> + '_ {
        self.views.iter().map(|(_, view)| view).filter(move |view| view.slot == slot)
    }

    /// Route a structured hit to the plugins that subscribed.
    pub fn emit(&mut self, event: &ViewEvent) {
        for handler in &mut self.handlers {
            handler(event);
        }
    }
}

impl ViewRegistrar for ViewRegistry {
    fn register(&mut self, spec: View) -> Subscription {
        let id = ViewId::from(spec.id.clone());
        match self.views.iter_mut().find(|(existing, _)| *existing == id) {
            Some((_, existing)) => *existing = spec,
            None => self.views.push((id, spec)),
        }
        self.next += 1;
        Subscription::new(self.next)
    }

    fn update(&mut self, id: &str, body: ViewBody) -> bool {
        let id = ViewId::from(id);
        match self.views.iter_mut().find(|(existing, _)| *existing == id) {
            Some((_, view)) => {
                view.body = body;
                true
            }
            None => false,
        }
    }

    fn subscribe(&mut self, handler: ViewHandler) -> Subscription {
        self.next += 1;
        let subscription = Subscription::new(self.next);
        self.handlers.push(handler);
        subscription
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
            "a",
            ViewBody::Button {
                id: "a.go".into(),
                label: "Go".into()
            }
        ));
        assert!(!registry.update("missing", ViewBody::Text("x".into())));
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

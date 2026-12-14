use milly_api::{Slot, Subscription, View, ViewBody, ViewRegistrar};

/// Plugin views registered by id (ADR-0020). The host renders them in their slot;
/// the plugin owns the state and pushes updates by id.
#[derive(Default)]
pub struct ViewRegistry {
    views: Vec<View>,
    next: u64,
}

impl ViewRegistry {
    pub fn new() -> Self {
        ViewRegistry::default()
    }

    /// Views registered for `slot`, in registration order. The native layer
    /// reads this to render.
    pub fn for_slot(&self, slot: Slot) -> impl Iterator<Item = &View> + '_ {
        self.views.iter().filter(move |view| view.slot == slot)
    }
}

impl ViewRegistrar for ViewRegistry {
    fn register(&mut self, spec: View) -> Subscription {
        match self.views.iter_mut().find(|view| view.id == spec.id) {
            Some(existing) => *existing = spec,
            None => self.views.push(spec),
        }
        self.next += 1;
        Subscription::new(self.next)
    }

    fn update(&mut self, id: &str, body: ViewBody) -> bool {
        match self.views.iter_mut().find(|view| view.id == id) {
            Some(view) => {
                view.body = body;
                true
            }
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::Placement;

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
}

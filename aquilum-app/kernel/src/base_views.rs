use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use milly_api::{
    BaseViewKind, BaseViewLookup, BaseViewRegistrar, BaseViewRender, BaseViewRequest, Scene,
    Subscription,
};

/// Plugin-provided `.base` view types (ADR-0023). Cheap to clone: the app and
/// the renderer registry share one handle.
#[derive(Clone, Default)]
pub struct BaseViewRegistry {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Default)]
struct Inner {
    views: BTreeMap<BaseViewKind, (Subscription, BaseViewRender)>,
    next: u64,
}

impl BaseViewRegistry {
    pub fn new() -> Self {
        BaseViewRegistry::default()
    }
}

impl BaseViewLookup for BaseViewRegistry {
    fn render_base_view(&self, kind: &BaseViewKind, request: &BaseViewRequest<'_>) -> Option<Scene> {
        let key = BaseViewKind::from(kind.as_str().to_ascii_lowercase());
        let render = {
            let inner = self.inner.lock().ok()?;
            inner.views.get(&key)?.1.clone()
        };
        render(request)
    }
}

impl BaseViewRegistrar for BaseViewRegistry {
    fn register_base_view(&mut self, kind: BaseViewKind, render: BaseViewRender) -> Subscription {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.next += 1;
        let subscription = Subscription::new(inner.next);
        inner
            .views
            .insert(BaseViewKind::from(kind.as_str().to_ascii_lowercase()), (subscription, render));
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(key) = inner
            .views
            .iter()
            .find_map(|(kind, (token, _))| (*token == subscription).then(|| kind.clone()))
        else {
            return false;
        };
        inner.views.remove(&key);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, SceneItem, TextSpan};

    fn request<'a>(kind: &'a BaseViewKind) -> BaseViewRequest<'a> {
        BaseViewRequest {
            kind,
            body: "views:\n  - type: demo\n",
            context: milly_api::RenderContext {
                width: 320.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
        }
    }

    #[test]
    fn cancelling_a_base_view_removes_it() {
        let mut registry = BaseViewRegistry::new();
        let kind = BaseViewKind::from("demo");
        let subscription = registry.register_base_view(kind.clone(), Arc::new(|_| Some(Scene::new())));
        assert!(registry.cancel(subscription));
        assert!(!registry.cancel(subscription));
        assert!(registry.render_base_view(&kind, &request(&kind)).is_none());
    }

    #[test]
    fn registered_views_are_case_insensitive_and_run() {
        let mut registry = BaseViewRegistry::new();
        registry.register_base_view(
            BaseViewKind::from("Demo"),
            Arc::new(|request| {
                let mut scene = Scene::new();
                scene.push(SceneItem::Text {
                    spans: vec![TextSpan::new(request.kind.as_str().to_owned())],
                    at: milly_api::Point::new(0.0, 0.0),
                    size: 14.0,
                    brush: milly_api::Brush::Token("text".into()),
                });
                Some(scene)
            }),
        );

        let demo = BaseViewKind::from("demo");
        let missing = BaseViewKind::from("missing");
        let scene = registry
            .render_base_view(&demo, &request(&demo))
            .expect("view");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "demo")
        )));
        assert!(registry.render_base_view(&missing, &request(&missing)).is_none());
    }
}

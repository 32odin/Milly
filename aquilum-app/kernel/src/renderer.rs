use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use milly_api::{
    ActivePlugin, Approximate, BlockNeeds, BlockRender, DataviewResult, LinkEntry, NoteEntry,
    Permissions, RenderContext, RenderRequest, RendererRegistrar, Scene, Subscription, TabId,
    TabNeeds, TabRegistrar, TabRender, TabRenderRequest, TabSpec, TaskEntry, TextMeasure,
};

use crate::base_views::BaseViewRegistry;

/// Fenced-block renderers registered by plugins. The registry itself is cheap
/// to clone: the app shares one handle with the editor's resolver while
/// `KernelHost` keeps handing it to plugins.
#[derive(Clone, Default)]
pub struct RendererRegistry {
    inner: Arc<Mutex<Inner>>,
}

struct Entry {
    render: BlockRender,
    needs_notes: bool,
    needs_dataview: bool,
    needs_tasks: bool,
    needs_links: bool,
    subscription: Subscription,
}

struct TabEntry {
    spec: TabSpec,
    render: TabRender,
    needs_notes: bool,
    needs_tasks: bool,
    needs_links: bool,
    subscription: Subscription,
}

/// Extra host data passed to block renderers (ADR-0060, ADR-0061).
#[derive(Clone, Copy, Default)]
pub struct RenderInputs<'a> {
    pub notes: &'a [NoteEntry],
    pub dataview: Option<&'a DataviewResult>,
    pub tasks: &'a [TaskEntry],
    pub document_path: Option<&'a str>,
    pub links: &'a [LinkEntry],
    pub today: &'a str,
    pub hour: u8,
}

struct Inner {
    blocks: BTreeMap<String, Entry>,
    tabs: BTreeMap<TabId, TabEntry>,
    measure: Arc<dyn TextMeasure>,
    permissions: Permissions,
    plugins: Vec<ActivePlugin>,
    base_views: BaseViewRegistry,
    next: u64,
}

impl Default for Inner {
    fn default() -> Self {
        Inner {
            blocks: BTreeMap::new(),
            tabs: BTreeMap::new(),
            measure: Arc::new(Approximate),
            permissions: Permissions::default(),
            plugins: Vec::new(),
            base_views: BaseViewRegistry::new(),
            next: 0,
        }
    }
}

impl Inner {
    fn readable(&self, needs: bool) -> bool {
        needs && self.permissions.vault_read
    }

    fn next_subscription(&mut self) -> Subscription {
        self.next += 1;
        Subscription::new(self.next)
    }
}

impl RendererRegistry {
    pub fn new() -> Self {
        RendererRegistry::default()
    }

    pub fn can_render(&self, language: &str) -> bool {
        self.inner
            .lock()
            .map(|inner| inner.blocks.contains_key(&normalize(language)))
            .unwrap_or(false)
    }

    /// Whether the renderer asked for Markdown tasks and may read the vault
    /// (ADR-0060).
    pub fn needs_tasks(&self, language: &str) -> bool {
        self.inner
            .lock()
            .map(|inner| {
                inner
                    .blocks
                    .get(&normalize(language))
                    .is_some_and(|entry| entry.needs_tasks)
            })
            .unwrap_or(false)
    }

    /// Whether the renderer asked for active-note links and may read the
    /// vault (ADR-0061).
    pub fn needs_links(&self, language: &str) -> bool {
        self.inner
            .lock()
            .map(|inner| {
                inner
                    .blocks
                    .get(&normalize(language))
                    .is_some_and(|entry| entry.needs_links)
            })
            .unwrap_or(false)
    }

    /// Whether the renderer asked for notes and its plugin may read the vault.
    /// The editor fetches notes only for these languages.
    pub fn needs_notes(&self, language: &str) -> bool {
        self.inner
            .lock()
            .map(|inner| {
                inner
                    .blocks
                    .get(&normalize(language))
                    .is_some_and(|entry| entry.needs_notes)
            })
            .unwrap_or(false)
    }

    /// Whether the renderer asked for a Dataview query and may read the vault.
    pub fn needs_dataview(&self, language: &str) -> bool {
        self.inner
            .lock()
            .map(|inner| {
                inner
                    .blocks
                    .get(&normalize(language))
                    .is_some_and(|entry| entry.needs_dataview)
            })
            .unwrap_or(false)
    }

    /// Replace the text measurer used for render requests. Native installs one
    /// backed by Parley; the headless default approximates.
    pub fn set_measure(&self, measure: Arc<dyn TextMeasure>) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.measure = measure;
        }
    }

    pub(crate) fn set_permissions(&self, permissions: Permissions) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.permissions = permissions;
        }
    }

    /// Publish the active plugins with versions for the current vault
    /// (ADR-0023, ADR-0036). Base renderers resolve `requires` against them.
    pub fn set_active_plugins(&self, plugins: Vec<ActivePlugin>) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.plugins = plugins;
        }
    }

    pub(crate) fn set_base_views(&mut self, base_views: BaseViewRegistry) {
        if let Ok(mut inner) = self.inner.lock() {
            inner.base_views = base_views;
        }
    }

    /// Run the renderer for `language`. The handler is cloned out of the map
    /// before it runs, so plugin code never executes while the registry lock is
    /// held.
    pub fn render(
        &self,
        language: &str,
        body: &str,
        width: f64,
        font_size: f32,
        notes: &[NoteEntry],
        dataview: Option<&DataviewResult>,
    ) -> Option<Scene> {
        self.render_with_tasks(language, body, width, font_size, notes, dataview, &[])
    }

    /// Like [`RendererRegistry::render`], with Markdown tasks for task panels
    /// (ADR-0060).
    #[allow(clippy::too_many_arguments)]
    pub fn render_with_tasks(
        &self,
        language: &str,
        body: &str,
        width: f64,
        font_size: f32,
        notes: &[NoteEntry],
        dataview: Option<&DataviewResult>,
        tasks: &[TaskEntry],
    ) -> Option<Scene> {
        self.render_with_inputs(
            language,
            body,
            width,
            font_size,
            RenderInputs {
                notes,
                dataview,
                tasks,
                ..RenderInputs::default()
            },
        )
    }

    fn context<'a>(
        width: f64,
        font_size: f32,
        measure: &'a dyn TextMeasure,
        plugins: &'a [ActivePlugin],
        inputs: RenderInputs<'a>,
    ) -> RenderContext<'a> {
        RenderContext {
            width,
            font_size,
            measure,
            notes: inputs.notes,
            plugins,
            dataview: inputs.dataview,
            tasks: inputs.tasks,
            document_path: inputs.document_path,
            links: inputs.links,
            today: inputs.today,
            hour: inputs.hour,
        }
    }

    /// Render a block with the full set of host data a renderer may request.
    pub fn render_with_inputs(
        &self,
        language: &str,
        body: &str,
        width: f64,
        font_size: f32,
        inputs: RenderInputs<'_>,
    ) -> Option<Scene> {
        let (render, measure, plugins, base_views) = {
            let inner = self.inner.lock().ok()?;
            (
                inner.blocks.get(&normalize(language))?.render.clone(),
                Arc::clone(&inner.measure),
                inner.plugins.clone(),
                inner.base_views.clone(),
            )
        };
        render(&RenderRequest {
            language,
            body,
            context: Self::context(width, font_size, &*measure, &plugins, inputs),
            base_views: &base_views,
        })
    }

    /// Registered plugin tabs in id order.
    pub fn tabs(&self) -> Vec<TabSpec> {
        self.inner
            .lock()
            .map(|inner| inner.tabs.values().map(|entry| entry.spec.clone()).collect())
            .unwrap_or_default()
    }

    /// One registered plugin tab by id.
    pub fn tab(&self, id: &str) -> Option<TabSpec> {
        let key = TabId::from(id);
        self.inner.lock().ok()?.tabs.get(&key).map(|entry| entry.spec.clone())
    }

    /// Effective data needs of a plugin tab after permission gating.
    pub fn tab_needs(&self, id: &str) -> TabNeeds {
        let key = TabId::from(id);
        self.inner
            .lock()
            .ok()
            .and_then(|inner| {
                inner.tabs.get(&key).map(|entry| TabNeeds {
                    notes: entry.needs_notes,
                    tasks: entry.needs_tasks,
                    links: entry.needs_links,
                })
            })
            .unwrap_or_default()
    }

    /// Render a plugin tab scene. The host owns the tab chrome, scrolling and
    /// hit routing; the renderer only receives data and returns a scene.
    pub fn render_tab(
        &self,
        id: &str,
        query: &str,
        width: f64,
        font_size: f32,
        inputs: RenderInputs<'_>,
    ) -> Option<Scene> {
        let key = TabId::from(id);
        let (spec, render, measure, plugins) = {
            let inner = self.inner.lock().ok()?;
            let entry = inner.tabs.get(&key)?;
            (
                entry.spec.clone(),
                entry.render.clone(),
                Arc::clone(&inner.measure),
                inner.plugins.clone(),
            )
        };
        render(&TabRenderRequest {
            context: Self::context(width, font_size, &*measure, &plugins, inputs),
            id: spec.id.as_str(),
            title: &spec.title,
            query,
        })
    }
}

impl TabRegistrar for RendererRegistry {
    fn register(&mut self, spec: TabSpec, needs: TabNeeds, render: TabRender) -> Subscription {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let subscription = inner.next_subscription();
        let needs_notes = inner.readable(needs.notes);
        let needs_tasks = inner.readable(needs.tasks);
        let needs_links = inner.readable(needs.links);
        inner.tabs.insert(
            spec.id.clone(),
            TabEntry {
                spec,
                render,
                needs_notes,
                needs_tasks,
                needs_links,
                subscription,
            },
        );
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(language) = inner
            .blocks
            .iter()
            .find_map(|(language, entry)| (entry.subscription == subscription).then(|| language.clone()))
        {
            inner.blocks.remove(&language);
            return true;
        }
        let Some(id) = inner
            .tabs
            .iter()
            .find_map(|(id, entry)| (entry.subscription == subscription).then(|| id.clone()))
        else {
            return false;
        };
        inner.tabs.remove(&id);
        true
    }
}

impl RendererRegistrar for RendererRegistry {
    fn register_block(&mut self, language: String, render: BlockRender) -> Subscription {
        self.register_block_with(language, BlockNeeds::default(), render)
    }

    fn register_block_with(
        &mut self,
        language: String,
        needs: BlockNeeds,
        render: BlockRender,
    ) -> Subscription {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let subscription = inner.next_subscription();
        let needs_notes = inner.readable(needs.notes);
        let needs_dataview = inner.readable(needs.dataview);
        let needs_tasks = inner.readable(needs.tasks);
        let needs_links = inner.readable(needs.links);
        inner.blocks.insert(
            normalize(&language),
            Entry {
                render,
                needs_notes,
                needs_dataview,
                needs_tasks,
                needs_links,
                subscription,
            },
        );
        subscription
    }

    fn cancel(&mut self, subscription: Subscription) -> bool {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let Some(language) = inner
            .blocks
            .iter()
            .find_map(|(language, entry)| (entry.subscription == subscription).then(|| language.clone()))
        else {
            return false;
        };
        inner.blocks.remove(&language);
        true
    }
}

fn normalize(language: &str) -> String {
    language
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{BlockRender, RendererRegistrar};
    use std::sync::Mutex;

    #[test]
    fn cancelling_a_block_renderer_removes_it() {
        let mut registry = RendererRegistry::new();
        let subscription = registry.register_block("demo".into(), Arc::new(|_| Some(Scene::new())));
        assert!(registry.can_render("demo"));
        assert!(RendererRegistrar::cancel(&mut registry, subscription));
        assert!(!RendererRegistrar::cancel(&mut registry, subscription));
        assert!(!registry.can_render("demo"));
        assert!(registry.render("demo", "", 100.0, 12.0, &[], None).is_none());
    }

    #[test]
    fn plugin_tabs_are_registered_rendered_and_gated_by_vault_read() {
        use milly_api::{TabId, TabNeeds, TabRegistrar, TabSpec};

        let mut registry = RendererRegistry::new();
        let subscription = registry.register(
            TabSpec {
                id: TabId::from("today"),
                title: "Today".into(),
                omnibox: Some("Search".into()),
            },
            TabNeeds {
                notes: true,
                tasks: true,
                links: true,
            },
            Arc::new(|request| {
                assert_eq!(request.id(), "today");
                assert_eq!(request.title(), "Today");
                assert_eq!(request.query(), "plan");
                let mut scene = Scene::new();
                scene.push(milly_api::SceneItem::Text {
                    spans: vec![milly_api::TextSpan::new(format!(
                        "{}:{}:{}",
                        request.today(),
                        request.hour(),
                        request.query()
                    ))],
                    at: milly_api::Point::new(0.0, 0.0),
                    size: 14.0,
                    brush: milly_api::Brush::Token("text".into()),
                });
                Some(scene)
            }),
        );
        let specs = registry.tabs();
        assert_eq!(specs.len(), 1);
        assert_eq!(specs[0].title, "Today");
        assert_eq!(specs[0].omnibox.as_deref(), Some("Search"));
        let needs = registry.tab_needs("today");
        assert!(!needs.notes && !needs.tasks && !needs.links, "needs require vault_read");
        let scene = registry
            .render_tab(
                "today",
                "plan",
                320.0,
                14.0,
                RenderInputs {
                    today: "2026-12-22",
                    hour: 9,
                    ..RenderInputs::default()
                },
            )
            .expect("tab scene");
        assert!(matches!(
            &scene.items[0],
            milly_api::SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text == "2026-12-22:9:plan")
        ));
        assert!(registry.render_tab("missing", "", 320.0, 14.0, RenderInputs::default()).is_none());
        assert!(TabRegistrar::cancel(&mut registry, subscription));
        assert!(registry.tab("today").is_none());
        assert!(!TabRegistrar::cancel(&mut registry, subscription));
    }

    #[test]
    fn renderers_see_the_active_plugins_of_the_vault() {
        let mut registry = RendererRegistry::new();
        let seen = Arc::new(Mutex::new(Vec::new()));
        let captured = Arc::clone(&seen);
        let render: BlockRender = Arc::new(move |request| {
            *captured.lock().unwrap() = request.plugins().to_vec();
            None
        });
        registry.register_block("demo".into(), render);
        registry.set_active_plugins(vec![ActivePlugin::new("milly.bases", "0.1.0")]);

        let _ = registry.render("demo", "", 100.0, 12.0, &[], None);
        assert_eq!(
            *seen.lock().unwrap(),
            [ActivePlugin::new("milly.bases", "0.1.0")]
        );
    }
}

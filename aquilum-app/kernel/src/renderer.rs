use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use milly_api::{
    ActivePlugin, Approximate, BlockNeeds, BlockRender, DataviewResult, LinkEntry, NoteEntry,
    Permissions, RenderContext, RenderRequest, RendererRegistrar, Scene, Subscription, TaskEntry,
    TextMeasure,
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
            measure: Arc::new(Approximate),
            permissions: Permissions::default(),
            plugins: Vec::new(),
            base_views: BaseViewRegistry::new(),
            next: 0,
        }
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
            context: RenderContext {
                width,
                font_size,
                measure: &*measure,
                notes: inputs.notes,
                plugins: &plugins,
                dataview: inputs.dataview,
                tasks: inputs.tasks,
                document_path: inputs.document_path,
                links: inputs.links,
                today: inputs.today,
                hour: inputs.hour,
            },
            base_views: &base_views,
        })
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
        inner.next += 1;
        let subscription = Subscription::new(inner.next);
        let needs_notes = needs.notes && inner.permissions.vault_read;
        let needs_dataview = needs.dataview && inner.permissions.vault_read;
        let needs_tasks = needs.tasks && inner.permissions.vault_read;
        let needs_links = needs.links && inner.permissions.vault_read;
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
        assert!(registry.cancel(subscription));
        assert!(!registry.cancel(subscription));
        assert!(!registry.can_render("demo"));
        assert!(registry.render("demo", "", 100.0, 12.0, &[], None).is_none());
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

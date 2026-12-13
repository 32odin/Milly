use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use milly_api::{BlockRender, RenderRequest, RendererRegistrar, Scene, Subscription};

/// Fenced-block renderers registered by plugins. The registry itself is cheap
/// to clone: the app shares one handle with the editor's resolver while
/// `KernelHost` keeps handing it to plugins.
#[derive(Clone, Default)]
pub struct RendererRegistry {
    inner: Arc<Mutex<Inner>>,
}

#[derive(Default)]
struct Inner {
    blocks: BTreeMap<String, BlockRender>,
    next: u64,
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

    /// Run the renderer for `language`. The handler is cloned out of the map
    /// before it runs, so plugin code never executes while the registry lock is
    /// held.
    pub fn render(&self, language: &str, body: &str, width: f64, font_size: f32) -> Option<Scene> {
        let render = self
            .inner
            .lock()
            .ok()?
            .blocks
            .get(&normalize(language))
            .cloned()?;
        render(&RenderRequest {
            language,
            body,
            width,
            font_size,
        })
    }
}

impl RendererRegistrar for RendererRegistry {
    fn register_block(&mut self, language: String, render: BlockRender) -> Subscription {
        let mut inner = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        inner.next += 1;
        let subscription = Subscription::new(inner.next);
        inner.blocks.insert(normalize(&language), render);
        subscription
    }
}

fn normalize(language: &str) -> String {
    language
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase()
}

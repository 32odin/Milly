//! Mermaid as a compile-time Milly plugin.
//!
//! The vendored parser in `native` only builds a graph; this plugin uses the
//! upstream renderer to get SVG and adapts that SVG to a neutral [`Scene`].
//! Text becomes spans; glyph runs are not involved.

mod svg;

use std::sync::Arc;

use milly_api::{Error, Host, Manifest, Plugin, PluginId, RenderRequest, Scene};

pub const MANIFEST: &str = r#"
id = "milly.mermaid"
name = "Mermaid"
version = "0.1.0"
api_version = 1
description = "Renders mermaid fenced blocks as scenes"
"#;

pub struct Mermaid;

impl Plugin for Mermaid {
    fn id(&self) -> PluginId {
        PluginId::from("milly.mermaid")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block("mermaid".into(), Arc::new(render));
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let svg = mermaid_rs_renderer::render(request.body).ok()?;
    svg::scene(&svg, request.measure())
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("mermaid manifest")
}

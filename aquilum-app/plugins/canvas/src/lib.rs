//! JSON Canvas 1.0 viewing and editing as a compile-time Milly plugin.
//!
//! The plugin parses the `.canvas` JSON and turns it into a neutral [`Scene`]:
//! groups behind the edges and nodes, text cards, live note cards, file/link
//! cards, labels and clickable hit regions. The edit helpers mutate the JSON
//! value in place so unknown top-level, node and edge fields survive a save.
//! Writing files, undo history and resolving attachment previews belong to the
//! host.

mod scene;

pub use milly_formats::canvas::{
    Canvas, Edge, Node, NodeKind, add_edge, add_file_node, add_link_node, add_text_node,
    delete_edge, delete_node, move_node, parse, rename_file_links,
};
pub use scene::{render_scene, render_scene_with_notes};

use std::sync::Arc;

use milly_api::{BlockNeeds, Error, Host, Manifest, Plugin, PluginId, RenderRequest, Scene};

pub const MANIFEST: &str = r#"
id = "milly.canvas"
name = "Canvas"
version = "0.2.0"
api_version = 1
description = "JSON Canvas 1.0 boards with editing"

[permissions]
vault_read = true
vault_write = true
"#;

pub struct CanvasPlugin;

impl Plugin for CanvasPlugin {
    fn id(&self) -> PluginId {
        PluginId::from("milly.canvas")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block_with(
            "canvas".into(),
            BlockNeeds {
                notes: true,
                dataview: false,
                tasks: false,
                links: false,
            },
            Arc::new(render),
        );
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let body = request.body;
    let result = if body.trim().is_empty() {
        Err("file is empty".to_owned())
    } else {
        parse(body)
    };
    Some(match result {
        Ok(canvas) => render_scene_with_notes(
            &canvas,
            request.notes(),
            request.width(),
            request.font_size(),
            request.measure(),
        ),
        Err(error) => scene::error_scene(
            &format!("Invalid JSON Canvas: {error}"),
            request.width(),
            request.font_size(),
            request.measure(),
        ),
    })
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("canvas manifest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_manifest_registers_the_canvas_id() {
        let manifest = manifest();
        assert_eq!(manifest.id, "milly.canvas");
        assert!(manifest.permissions.vault_read);
        assert!(manifest.permissions.vault_write);
    }

    #[test]
    fn broken_canvas_json_renders_a_clear_error_scene() {
        let request = RenderRequest {
            language: "canvas",
            body: "{ broken",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &milly_api::Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &milly_api::NoBaseViews,
        };
        let scene = render(&request).expect("error scene is still shown");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            milly_api::SceneItem::Text { spans, .. }
                if spans.iter().any(|span| span.text.contains("Invalid JSON Canvas"))
        )));
    }
}

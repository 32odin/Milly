//! Dataview as a compile-time Milly plugin.
//!
//! The query parser and evaluator stay in `core` (no mass move): the host runs
//! the fence body and passes a neutral [`DataviewResult`] in `RenderRequest`.
//! The plugin only turns the result into a table scene.

use std::sync::Arc;

use milly_api::{BlockNeeds, Error, Host, Manifest, Plugin, PluginId, RenderRequest, Scene};

pub const MANIFEST: &str = r#"
id = "milly.dataview"
name = "Dataview"
version = "0.1.0"
api_version = 1
description = "Renders ```dataview queries as tables"

[permissions]
vault_read = true
"#;

pub struct Dataview;

impl Plugin for Dataview {
    fn id(&self) -> PluginId {
        PluginId::from("milly.dataview")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block_with(
            "dataview".into(),
            BlockNeeds {
                notes: false,
                dataview: true,
                tasks: false,
                links: false,
            },
            Arc::new(render),
        );
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let result = request.dataview()?;
    Some(milly_api::table_scene(
        &result.columns,
        &result.rows,
        request.font_size(),
        request.measure(),
    ))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("dataview manifest")
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, DataviewResult};

    fn request<'a>(result: &'a DataviewResult) -> RenderRequest<'a> {
        RenderRequest {
            language: "dataview",
            body: "TABLE file.name",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: Some(result),
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &milly_api::NoBaseViews,
        }
    }

    #[test]
    fn a_result_becomes_a_table_scene() {
        let result = DataviewResult {
            title: Some("Books".into()),
            columns: vec!["File".into(), "Rating".into()],
            rows: vec![vec!["a".into(), "5".into()]],
            truncated: false,
        };
        let scene = render(&request(&result)).expect("scene");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            milly_api::SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "Rating")
        )));
    }

    #[test]
    fn a_missing_result_is_not_rendered() {
        let request = RenderRequest {
            language: "dataview",
            body: "TABLE file.name",
            context: milly_api::RenderContext {
                width: 400.0,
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
            base_views: &milly_api::NoBaseViews,
        };
        assert!(render(&request).is_none());
    }
}

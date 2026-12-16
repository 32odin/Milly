//! Obsidian Bases (v1 subset) as a compile-time Milly plugin.
//!
//! A ` ```base ` fence holds a small YAML document: filters, a table view with
//! ordered properties, sorting and a limit. The plugin receives the notes of
//! the active scope through `RenderRequest::notes` and renders a table scene.

mod base;
mod filter;
mod table;

use std::sync::Arc;

use milly_api::{
    BaseViewRequest, BlockNeeds, Error, Host, Manifest, Plugin, PluginId, RenderRequest, Scene,
};

pub const MANIFEST: &str = r#"
id = "milly.bases"
name = "Bases"
version = "0.1.0"
api_version = 7
description = "Obsidian Bases v1 tables (filters, order, sort, limit)"

[permissions]
vault_read = true
"#;

pub struct Bases;

impl Plugin for Bases {
    fn id(&self) -> PluginId {
        PluginId::from("milly.bases")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block_with(
            "base".into(),
            BlockNeeds {
                notes: true,
                dataview: false,
            },
            Arc::new(render),
        );
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let base = base::Base::parse(request.body)?;
    if let Some(missing) = base.missing(request.plugins()) {
        return Some(table::missing(request, missing));
    }
    let Some(kind) = base.view.as_deref().filter(|kind| *kind != "table") else {
        return Some(table::table(&base, request));
    };
    let kind_id = milly_api::BaseViewKind::from(kind);
    let view = BaseViewRequest {
        kind: &kind_id,
        body: request.body,
        context: milly_api::RenderContext {
            dataview: None,
            ..request.context()
        },
    };
    request
        .base_views()
        .render_base_view(&kind_id, &view)
        .or_else(|| Some(table::missing_view(request, kind)))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("bases manifest")
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, BaseViewLookup, Brush, NoBaseViews, Point, SceneItem, TextSpan};

    struct Demo;

    impl BaseViewLookup for Demo {
        fn render_base_view(&self, kind: &milly_api::BaseViewKind, _request: &BaseViewRequest<'_>) -> Option<Scene> {
            let mut scene = Scene::new();
            scene.push(SceneItem::Text {
                spans: vec![TextSpan::new(format!("demo view {}", kind.as_str()))],
                at: Point::new(0.0, 0.0),
                size: 14.0,
                brush: Brush::Token("text".into()),
            });
            Some(scene)
        }
    }

    fn request<'a>(body: &'a str, base_views: &'a dyn BaseViewLookup) -> RenderRequest<'a> {
        RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
            },
            base_views,
        }
    }

    fn texts(scene: &Scene) -> Vec<String> {
        scene
            .items
            .iter()
            .filter_map(|item| match item {
                SceneItem::Text { spans, .. } => Some(
                    spans
                        .iter()
                        .map(|span| span.text.clone())
                        .collect::<String>(),
                ),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_plugin_view_type_is_dispatched() {
        let scene = render(&request("views:\n  - type: demo\n", &Demo)).expect("scene");
        assert!(texts(&scene).iter().any(|text| text == "demo view demo"));
    }

    #[test]
    fn a_missing_view_type_explains_itself() {
        let scene = render(&request("views:\n  - type: calendar\n", &NoBaseViews)).expect("scene");
        assert!(texts(&scene)
            .iter()
            .any(|text| text == "Base view `calendar` is not available"));
    }

    #[test]
    fn a_base_reports_an_incompatible_plugin_version() {
        let plugins = [milly_api::ActivePlugin::new("milly.calendar", "0.1.0")];
        let body = "requires:\n  - id: milly.calendar\n    version: '>=0.2'\n";
        let request = RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &plugins,
                dataview: None,
            },
            base_views: &NoBaseViews,
        };
        let scene = render(&request).expect("scene");
        let text = texts(&scene).join(" ");
        assert!(text.contains("Base requires milly.calendar >=0.2 (active 0.1.0)"), "{text}");
    }
}

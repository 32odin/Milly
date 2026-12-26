//! Obsidian Bases (v1.1 subset) as a compile-time Milly plugin.
//!
//! A ` ```base ` fence holds a YAML document with filters, formulas,
//! properties, summaries and a table/list view with sorting, grouping and a
//! limit. The plugin receives the notes of the active scope through
//! `RenderRequest::notes` and renders a neutral scene.

mod base;
mod edit;
mod filter;
mod list;
mod table;

pub use edit::{BasePatch, SortSpec, write_base, write_fence};

use std::sync::Arc;

use milly_api::{
    BaseViewRequest, BlockNeeds, CommandResult, CommandSpec, Error, Host, Manifest, Plugin,
    PluginId, RenderRequest, Scene,
};

pub const MANIFEST: &str = r#"
id = "milly.bases"
name = "Bases"
version = "0.2.0"
api_version = 7
description = "Obsidian Bases views and YAML editing (filters, formulas, summaries, groupBy)"

[permissions]
vault_read = true
vault_write = true

[[commands]]
id = "bases.viewTable"
title = "Bases: switch the base block to table view"

[[commands]]
id = "bases.viewList"
title = "Bases: switch the base block to list view"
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
                tasks: false,
                links: false,
            },
            Arc::new(render),
        );
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec::new(
                "bases.viewTable",
                "Bases: switch the base block to table view",
            ),
            Box::new(|host| switch_view(host, "table")),
        );
        commands.register(
            CommandSpec::new(
                "bases.viewList",
                "Bases: switch the base block to list view",
            ),
            Box::new(|host| switch_view(host, "list")),
        );
        Ok(())
    }
}

fn switch_view(host: &mut dyn Host, view: &str) -> Result<CommandResult, Error> {
    let active = host.documents().and_then(|documents| documents.active());
    let Some(document) = active else {
        return Ok(CommandResult::message("Bases: no active note"));
    };
    if !document.format.eq_ignore_ascii_case("md") && !document.format.eq_ignore_ascii_case("txt") {
        return Err(Error::Vault(
            "Bases: open a Markdown note with a base block first".into(),
        ));
    }
    let vault = host
        .vault()
        .ok_or_else(|| Error::Vault("host has no vault".into()))?;
    let version = vault.read_versioned(&document.path)?;
    let patch = BasePatch {
        view: Some(view.to_owned()),
        ..BasePatch::default()
    };
    let updated = write_fence(&version.text, &patch).map_err(Error::Vault)?;
    if updated != version.text {
        vault.write(&document.path, &updated, Some(&version.hash))?;
    }
    Ok(CommandResult::message(format!("Base view: {view}")))
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let base = match base::Base::parse(request.body) {
        Ok(base) => base,
        Err(error) => return Some(table::error(request, &error)),
    };
    if let Some(missing) = base.missing(request.plugins()) {
        return Some(table::missing(request, missing));
    }
    match &base.view {
        base::ViewKind::Table => Some(table::table(&base, request)),
        base::ViewKind::List => Some(list::list(&base, request)),
        base::ViewKind::Plugin(kind) => {
            let kind_id = milly_api::BaseViewKind::from(kind.as_str());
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
    }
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
        fn render_base_view(
            &self,
            kind: &milly_api::BaseViewKind,
            _request: &BaseViewRequest<'_>,
        ) -> Option<Scene> {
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
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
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
        assert!(
            texts(&scene)
                .iter()
                .any(|text| text == "Base view `calendar` is not available")
        );
    }

    #[test]
    fn list_view_is_rendered_with_notes_and_cells() {
        let note = milly_api::NoteEntry {
            path: "Books/a.md".into(),
            title: "a".into(),
            fields: vec![milly_api::NoteField {
                key: "rating".into(),
                value: milly_api::FieldValue::Number(5.0),
            }],
            modified_ms: 0,
        };
        let request = RenderRequest {
            language: "base",
            body: "views:\n  - type: list\n    order: [file.name, rating]\n",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: std::slice::from_ref(&note),
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &NoBaseViews,
        };
        let scene = render(&request).expect("list scene");
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "a"));
        assert!(texts.iter().any(|text| text == "rating: 5"));
        assert!(
            scene
                .hits
                .iter()
                .any(|hit| hit.id == "property:Books/a.md:rating")
        );
        assert!(scene.hits.iter().any(|hit| hit.id == "base:view:table"));
    }

    #[test]
    fn broken_yaml_or_filter_renders_a_readable_error_scene() {
        let scene = render(&request("filters: 'type =='\n", &NoBaseViews)).expect("error scene");
        let text = texts(&scene).join(" ");
        assert!(text.contains("Invalid filter"), "{text}");
        assert!(!scene.items.iter().any(|item| matches!(item, milly_api::SceneItem::Rect { stroke: Some(_), .. })), "notice relies on the shared embed card, not a nested frame");
        let scene = render(&request("views: [", &NoBaseViews)).expect("error scene");
        let text = texts(&scene).join(" ");
        assert!(text.contains("Invalid YAML"), "{text}");
    }

    #[test]
    fn the_manifest_declares_bases_commands_and_write_permission() {
        let manifest = manifest();
        assert!(manifest.permissions.vault_write);
        assert!(
            manifest
                .description
                .as_deref()
                .is_some_and(|description| description.contains("formulas"))
        );
        assert_eq!(manifest.version, "0.2.0");
        for id in ["bases.viewTable", "bases.viewList"] {
            assert!(
                manifest
                    .commands
                    .iter()
                    .any(|command| command.id.as_str() == id),
                "{id}"
            );
        }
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
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &NoBaseViews,
        };
        let scene = render(&request).expect("scene");
        let text = texts(&scene).join(" ");
        assert!(
            text.contains("Base requires milly.calendar >=0.2 (active 0.1.0)"),
            "{text}"
        );
    }

    #[test]
    fn formulas_summaries_and_groups_render_through_the_base_renderer() {
        let notes = vec![
            milly_api::NoteEntry {
                path: "Books/a.md".into(),
                title: "a".into(),
                fields: vec![
                    milly_api::NoteField {
                        key: "status".into(),
                        value: milly_api::FieldValue::Text("active".into()),
                    },
                    milly_api::NoteField {
                        key: "price".into(),
                        value: milly_api::FieldValue::Number(10.0),
                    },
                    milly_api::NoteField {
                        key: "quantity".into(),
                        value: milly_api::FieldValue::Number(2.0),
                    },
                ],
                modified_ms: 0,
            },
            milly_api::NoteEntry {
                path: "Books/b.md".into(),
                title: "b".into(),
                fields: vec![
                    milly_api::NoteField {
                        key: "status".into(),
                        value: milly_api::FieldValue::Text("done".into()),
                    },
                    milly_api::NoteField {
                        key: "price".into(),
                        value: milly_api::FieldValue::Number(4.0),
                    },
                    milly_api::NoteField {
                        key: "quantity".into(),
                        value: milly_api::FieldValue::Number(3.0),
                    },
                ],
                modified_ms: 0,
            },
        ];
        let body = "formulas:\n  total: price * quantity\nproperties:\n  file.name: {}\n  formula.total: {}\nviews:\n  - type: table\n    order: [file.name, status, formula.total]\n    groupBy:\n      property: status\n      direction: ASC\n    summaries:\n      formula.total: Sum\n";
        let request = RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width: 500.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &notes,
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &NoBaseViews,
        };
        let scene = render(&request).expect("scene");
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "total"), "{texts:?}");
        assert!(
            texts.iter().any(|text| text == "status: active (1)"),
            "{texts:?}"
        );
        assert!(
            texts.iter().any(|text| text == "status: done (1)"),
            "{texts:?}"
        );
        assert!(texts.iter().any(|text| text == "20"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "12"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "Sum: 20"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "Sum: 12"), "{texts:?}");
        assert!(
            scene
                .hits
                .iter()
                .any(|hit| hit.id == "property:Books/a.md:formula.total")
        );
    }

    #[test]
    fn invalid_formula_summary_and_group_by_blocks_render_readable_errors() {
        let formula =
            render(&request("formulas:\n  broken: price *\n", &NoBaseViews)).expect("error scene");
        assert!(
            texts(&formula)
                .join(" ")
                .contains("Invalid formula `broken`")
        );
        let summary =
            render(&request("summaries:\n  rating: Median\n", &NoBaseViews)).expect("error scene");
        assert!(
            texts(&summary)
                .join(" ")
                .contains("Unsupported summary `Median`")
        );
        let group = render(&request(
            "views:\n  - type: table\n    groupBy:\n      property: status\n      direction: sideways\n",
            &NoBaseViews,
        ))
        .expect("error scene");
        assert!(
            texts(&group)
                .join(" ")
                .contains("Invalid groupBy direction")
        );
    }
}

//! Base table -> Scene.

use milly_api::{
    Brush, NoteEntry, Point, Rect, RenderRequest, Scene, SceneItem, Stroke, TextSpan,
};

use super::base::{Base, Missing, Requirement};
use super::filter::value_of;

pub(crate) fn table(base: &Base, request: &RenderRequest<'_>) -> Scene {
    let rows = base.rows(request.notes());
    let columns = base.column_names(&rows);
    let headers = columns
        .iter()
        .map(|column| header(column))
        .collect::<Vec<_>>();
    let cells = rows
        .iter()
        .map(|note| columns.iter().map(|column| cell(column, note)).collect())
        .collect::<Vec<Vec<_>>>();
    milly_api::table_scene(&headers, &cells, request.font_size(), request.measure())
}

/// A base that needs a plugin not active in this vault (or an incompatible
/// version) must say so instead of silently rendering a different table
/// (ADR-0023, ADR-0036).
pub(crate) fn missing(request: &RenderRequest<'_>, missing: Missing<'_>) -> Scene {
    match missing {
        Missing::Absent(required) => absent(request, required),
        Missing::Version {
            requirement,
            active,
        } => {
            let version = requirement
                .version
                .as_deref()
                .map_or_else(String::new, |version| format!(" {version}"));
            notice(
                request,
                &format!(
                    "Base requires {}{version} (active {active})",
                    requirement.id
                ),
                "Install a compatible version of the plugin",
            )
        }
        Missing::Invalid { requirement } => {
            let version = requirement.version.as_deref().unwrap_or_default();
            notice(
                request,
                &format!(
                    "Base requires {} with invalid version `{version}`",
                    requirement.id
                ),
                "Use comma-separated comparators like >=0.2,<0.3",
            )
        }
    }
}

fn absent(request: &RenderRequest<'_>, required: &Requirement) -> Scene {
    let version = required
        .version
        .as_deref()
        .map_or_else(String::new, |version| format!(" {version}"));
    notice(
        request,
        &format!("Base requires {}{version}", required.id),
        "Enable it in .milly/vault.toml",
    )
}

pub(crate) fn missing_view(request: &RenderRequest<'_>, kind: &str) -> Scene {
    notice(
        request,
        &format!("Base view `{kind}` is not available"),
        "Install or enable a plugin that provides this view",
    )
}

fn notice(request: &RenderRequest<'_>, message: &str, hint: &str) -> Scene {
    let size = request.font_size().max(12.0);
    let width = request.width().clamp(240.0, 520.0);
    let mut scene = Scene::new();
    let fill = Some(Brush::Token("surface".into()));
    let outline = Some(Stroke::new(1.0, Brush::Token("accent".into())));
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, 64.0),
        radius: 8.0,
        fill,
        stroke: outline,
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(message.to_owned())],
        at: Point::new(12.0, 12.0),
        size,
        brush: Brush::Token("text".into()),
    });
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(hint.to_owned())],
        at: Point::new(12.0, 36.0),
        size: size.max(11.0),
        brush: Brush::Token("text-muted".into()),
    });
    scene
}

fn header(column: &str) -> String {
    match column.to_ascii_lowercase().as_str() {
        "file.name" => "Name".into(),
        _ => column.strip_prefix("note.").unwrap_or(column).to_owned(),
    }
}

fn cell(column: &str, note: &NoteEntry) -> String {
    match column.to_ascii_lowercase().as_str() {
        "file.name" => note.title.clone(),
        "file.path" => note.path.clone(),
        "file.folder" => note
            .path
            .rsplit_once('/')
            .map_or(String::new(), |(folder, _)| folder.to_owned()),
        _ => match value_of(note, column) {
            super::filter::Value::Text(text) => text,
            super::filter::Value::Number(number) => format!("{number}"),
            super::filter::Value::Bool(value) => value.to_string(),
            super::filter::Value::List(items) => items.join(", "),
            super::filter::Value::Missing => String::new(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, FieldValue, NoteField, SceneItem};

    #[test]
    fn a_table_contains_headers_and_cells() {
        let note = NoteEntry {
            path: "Books/a.md".into(),
            title: "a".into(),
            fields: vec![NoteField {
                key: "rating".into(),
                value: FieldValue::Number(5.0),
            }],
        };
        let base =
            Base::parse("views:\n  - type: table\n    order: [file.name, rating]\n").unwrap();
        let request = RenderRequest {
            language: "base",
            body: "",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: std::slice::from_ref(&note),
                plugins: &[],
                dataview: None,
            },
            base_views: &milly_api::NoBaseViews,
        };
        let scene = table(&base, &request);
        let texts: Vec<String> = scene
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
            .collect();
        assert!(texts.iter().any(|text| text == "Name"));
        assert!(texts.iter().any(|text| text == "rating"));
        assert!(texts.iter().any(|text| text == "a"));
        assert!(texts.iter().any(|text| text == "5"));
    }

    #[test]
    fn an_empty_table_explains_itself() {
        let base = Base::parse("filters: 'type == \"book\"'\n").unwrap();
        let request = RenderRequest {
            language: "base",
            body: "",
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 14.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
            },
            base_views: &milly_api::NoBaseViews,
        };
        let scene = table(&base, &request);
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "No notes matched")
        )));
    }
}

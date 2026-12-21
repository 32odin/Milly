//! Base table -> Scene.

use milly_api::{
    Brush, HitRegion, NoteEntry, Point, Rect, RenderRequest, Scene, SceneItem, Stroke, TextSpan,
};

use super::base::{Base, Missing, Requirement, ViewKind};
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
    let mut scene =
        milly_api::table_scene(&headers, &cells, request.font_size(), request.measure());
    if !columns.is_empty() {
        let size = request.font_size().max(12.0);
        let row = (f64::from(size) * 1.8).max(28.0);
        let widths: Vec<f64> = columns
            .iter()
            .enumerate()
            .map(|(index, column)| {
                let widest = cells
                    .iter()
                    .map(|row| {
                        request
                            .measure()
                            .measure_text(row.get(index).map_or("", String::as_str), size, None)
                            .width
                    })
                    .fold(
                        request.measure().measure_text(column, size, None).width,
                        f64::max,
                    );
                (widest + 16.0).clamp(60.0, 260.0)
            })
            .collect();
        for (row_index, note) in rows.iter().enumerate() {
            let mut x = 0.0;
            for (index, column) in columns.iter().enumerate() {
                let hit_id = if column.eq_ignore_ascii_case("file.name")
                    || column.eq_ignore_ascii_case("file.path")
                    || column.eq_ignore_ascii_case("file.folder")
                {
                    format!("open:{}", note.path)
                } else {
                    format!("property:{}:{column}", note.path)
                };
                scene.hits.push(HitRegion {
                    id: hit_id,
                    rect: Rect::new(x, row * (row_index + 1) as f64, widths[index], row),
                });
                x += widths[index];
            }
        }
        let table_height = row * (cells.len() + 1) as f64;
        view_switch(&mut scene, base, request, table_height + 8.0);
    }
    scene
}

pub(crate) fn empty_notice(request: &RenderRequest<'_>) -> Scene {
    let size = request.font_size().max(12.0);
    let mut scene = Scene::new();
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new("No notes matched".to_owned())],
        at: Point::new(8.0, 8.0),
        size,
        brush: Brush::Token("text-muted".into()),
    });
    scene
}

pub(crate) fn error(request: &RenderRequest<'_>, message: &str) -> Scene {
    notice(
        request,
        message,
        "Fix the YAML or filter expression and try again",
    )
}

pub(crate) fn view_switch(scene: &mut Scene, base: &Base, request: &RenderRequest<'_>, y: f64) {
    let size = request.font_size().clamp(11.0, 13.0);
    let active = match &base.view {
        ViewKind::Table => "table",
        ViewKind::List => "list",
        ViewKind::Plugin(_) => "",
    };
    let mut x = 0.0;
    for kind in ["table", "list"] {
        let brush = if kind == active {
            Brush::Token("accent".into())
        } else {
            Brush::Token("text-muted".into())
        };
        let label = if kind == "table" { "Table" } else { "List" };
        let width = request
            .measure()
            .measure_text(label, size, None)
            .width
            .max(28.0)
            + 8.0;
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(label.to_owned())],
            at: Point::new(x + 4.0, y + f64::from(size)),
            size,
            brush,
        });
        scene.hits.push(HitRegion {
            id: format!("base:view:{kind}"),
            rect: Rect::new(x, y, width, f64::from(size) * 1.5),
        });
        x += width + 8.0;
    }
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

pub(crate) fn header(column: &str) -> String {
    match column.to_ascii_lowercase().as_str() {
        "file.name" => "Name".into(),
        _ => column.strip_prefix("note.").unwrap_or(column).to_owned(),
    }
}

pub(crate) fn cell(column: &str, note: &NoteEntry) -> String {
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

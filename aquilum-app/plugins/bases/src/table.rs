//! Base table -> Scene (columns, groups, summaries and hits).

use milly_api::{
    Brush, HitRegion, NoteEntry, PathSegment, Point, Rect, RenderRequest, Scene, SceneItem, Stroke,
    TextSpan,
};

use super::base::{Base, Missing, Requirement, ViewKind};

const PAD: f64 = 8.0;
const MIN_WIDTH: f64 = 60.0;
const MAX_WIDTH: f64 = 260.0;
const MAX_CHARS: usize = 42;

enum LayoutRow {
    Group { label: String },
    Note { index: usize },
    Summary { cells: Vec<String> },
}

pub(crate) fn table(base: &Base, request: &RenderRequest<'_>) -> Scene {
    let rows = base.rows(request.notes());
    let columns = base.column_names(&rows);
    if columns.is_empty() {
        return empty_notice(request);
    }
    let size = request.font_size().max(12.0);
    let row_height = (f64::from(size) * 1.8).max(28.0);
    let headers = columns
        .iter()
        .map(|column| header(column))
        .collect::<Vec<_>>();
    let cells = rows
        .iter()
        .map(|note| {
            columns
                .iter()
                .map(|column| truncate(&base.cell(note, column)))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let layout = layout_rows(base, &rows, &columns);
    let widths: Vec<f64> = columns
        .iter()
        .enumerate()
        .map(|(index, _)| {
            let mut widest = request
                .measure()
                .measure_text(&headers[index], size, None)
                .width;
            for row in &cells {
                widest = widest.max(
                    request
                        .measure()
                        .measure_text(row.get(index).map_or("", String::as_str), size, None)
                        .width,
                );
            }
            for item in &layout {
                if let LayoutRow::Summary { cells } = item {
                    let text = cells.get(index).map_or("", String::as_str);
                    widest = widest.max(request.measure().measure_text(text, size, None).width);
                }
            }
            (widest + PAD * 2.0).clamp(MIN_WIDTH, MAX_WIDTH)
        })
        .collect();
    let width: f64 = widths.iter().sum();
    let total_height = row_height * (layout.len() + 1) as f64;
    let mut scene = Scene::new();
    let stripe = Brush::Token("surface-subtle".into());
    let header_fill = Brush::Token("surface".into());
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, row_height),
        radius: 0.0,
        fill: Some(header_fill),
        stroke: None,
    });
    let mut note_row = 0usize;
    for (index, item) in layout.iter().enumerate() {
        let filled = match item {
            LayoutRow::Note { .. } => {
                note_row += 1;
                note_row % 2 == 0
            }
            LayoutRow::Group { .. } | LayoutRow::Summary { .. } => true,
        };
        if filled {
            scene.push(SceneItem::Rect {
                rect: Rect::new(0.0, row_height * (index + 1) as f64, width, row_height),
                radius: 0.0,
                fill: Some(stripe.clone()),
                stroke: None,
            });
        }
    }
    let grid = Brush::Token("border-subtle".into());
    let mut x = 0.0;
    for column_width in &widths {
        x += column_width;
        push_grid_line(&mut scene, (x, 0.0), (x, total_height), &grid);
    }
    for boundary in 0..=layout.len() + 1 {
        let y = row_height * boundary as f64;
        push_grid_line(&mut scene, (0.0, y), (width, y), &grid);
    }
    let baseline = (row_height - f64::from(size)) / 2.0;
    let mut x = 0.0;
    for (index, column) in headers.iter().enumerate() {
        push_table_text(&mut scene, column, x + PAD, baseline, size, "text");
        x += widths[index];
    }
    for (layout_index, item) in layout.iter().enumerate() {
        let top = row_height * (layout_index + 1) as f64;
        let y = top + baseline;
        match item {
            LayoutRow::Group { label } => {
                push_table_text(&mut scene, label, PAD, y, size, "accent");
            }
            LayoutRow::Note { index } => {
                let note = rows[*index];
                let mut x = 0.0;
                for (column_index, column) in columns.iter().enumerate() {
                    let text = cells[*index]
                        .get(column_index)
                        .map_or("", String::as_str)
                        .to_owned();
                    push_table_text(&mut scene, &text, x + PAD, y, size, "text-secondary");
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
                        rect: Rect::new(x, top, widths[column_index], row_height),
                    });
                    x += widths[column_index];
                }
            }
            LayoutRow::Summary { cells } => {
                let mut x = 0.0;
                for (column_index, text) in cells.iter().enumerate() {
                    if !text.is_empty() {
                        push_table_text(&mut scene, text, x + PAD, y, size, "text");
                    }
                    x += widths[column_index];
                }
            }
        }
    }
    if rows.is_empty() {
        push_table_text(
            &mut scene,
            "No notes matched",
            PAD,
            row_height + PAD,
            size,
            "text-muted",
        );
    }
    view_switch(&mut scene, base, request, total_height + 8.0);
    scene
}

fn layout_rows(base: &Base, rows: &[&NoteEntry], columns: &[String]) -> Vec<LayoutRow> {
    let groups = base.group_indices(rows);
    let grouped = base.group_by.is_some();
    let mut layout = Vec::new();
    for (label, indices) in groups {
        if grouped {
            let label = match &base.group_by {
                Some(group_by) => format!(
                    "{}: {} ({})",
                    header(&group_by.property),
                    label,
                    indices.len()
                ),
                None => format!("{label} ({})", indices.len()),
            };
            layout.push(LayoutRow::Group { label });
        }
        for index in &indices {
            layout.push(LayoutRow::Note { index: *index });
        }
        if !base.summaries.is_empty() {
            let group_rows: Vec<&NoteEntry> = indices.iter().map(|index| rows[*index]).collect();
            let cells = columns
                .iter()
                .map(|column| {
                    base.summary_cell(&group_rows, column)
                        .map(|cell| truncate(&cell))
                        .unwrap_or_default()
                })
                .collect();
            layout.push(LayoutRow::Summary { cells });
        }
    }
    layout
}

fn truncate(text: &str) -> String {
    if text.chars().nth(MAX_CHARS).is_none() {
        return text.to_owned();
    }
    let mut shortened = String::with_capacity(MAX_CHARS * 4);
    shortened.extend(text.chars().take(MAX_CHARS - 1));
    shortened.push('…');
    shortened
}

fn push_grid_line(scene: &mut Scene, start: (f64, f64), end: (f64, f64), brush: &Brush) {
    let (x0, y0) = start;
    let (x1, y1) = end;
    scene.push(SceneItem::Path {
        segments: vec![
            PathSegment::MoveTo(Point::new(x0, y0)),
            PathSegment::LineTo(Point::new(x1, y1)),
        ],
        fill: None,
        stroke: Some(Stroke::new(1.0, brush.clone())),
    });
}

fn push_label(scene: &mut Scene, text: &str, x: f64, y: f64, size: f32, brush: Brush) {
    scene.push(SceneItem::Text {
        spans: vec![TextSpan::new(text.to_owned())],
        at: Point::new(x, y),
        size,
        brush,
    });
}

fn push_table_text(scene: &mut Scene, text: &str, x: f64, y: f64, size: f32, token: &str) {
    push_label(scene, text, x, y, size, Brush::Token(token.into()));
}

pub(crate) fn empty_notice(request: &RenderRequest<'_>) -> Scene {
    let size = request.font_size().max(12.0);
    let mut scene = Scene::new();
    push_table_text(&mut scene, "No notes matched", PAD, PAD, size, "text-muted");
    scene
}

pub(crate) fn error(request: &RenderRequest<'_>, message: &str) -> Scene {
    notice(request, message, "Fix the YAML or expression and try again")
}

pub(crate) fn view_switch(scene: &mut Scene, base: &Base, request: &RenderRequest<'_>, y: f64) {
    let size = request.font_size().clamp(11.0, 13.0);
    let active = match &base.view {
        ViewKind::Table => "table",
        ViewKind::List => "list",
        ViewKind::Plugin(_) => "",
    };
    let height = f64::from(size) * 1.5;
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
            + 16.0;
        if kind == active {
            scene.push(SceneItem::Rect {
                rect: Rect::new(x, y, width, height),
                radius: 6.0,
                fill: Some(Brush::Token("surface".into())),
                stroke: Some(Stroke::new(1.0, Brush::Token("border-subtle".into()))),
            });
        }
        push_label(scene, label, x + 8.0, y + f64::from(size), size, brush);
        scene.hits.push(HitRegion {
            id: format!("base:view:{kind}"),
            rect: Rect::new(x, y, width, height),
        });
        x += width + 4.0;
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
    let lower = column.to_ascii_lowercase();
    match lower.as_str() {
        "file.name" => "Name".into(),
        _ if lower.starts_with("note.") => column
            .get(5..)
            .map_or_else(|| column.to_owned(), str::to_owned),
        _ if lower.starts_with("formula.") => column
            .get(8..)
            .map_or_else(|| column.to_owned(), str::to_owned),
        _ => column.to_owned(),
    }
}

pub(crate) fn cell(base: &Base, column: &str, note: &NoteEntry) -> String {
    base.cell(note, column)
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, FieldValue, NoteField, SceneItem};

    fn note(title: &str, fields: Vec<(&str, FieldValue)>) -> NoteEntry {
        NoteEntry {
            path: format!("Books/{title}.md"),
            title: title.into(),
            fields: fields
                .into_iter()
                .map(|(key, value)| NoteField {
                    key: key.into(),
                    value,
                })
                .collect(),
            modified_ms: 0,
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

    fn request<'a>(body: &'a str, notes: &'a [NoteEntry]) -> RenderRequest<'a> {
        RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width: 500.0,
                font_size: 14.0,
                measure: &Approximate,
                notes,
                plugins: &[],
                dataview: None,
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
    fn a_table_contains_headers_and_cells() {
        let note = note("a", vec![("rating", FieldValue::Number(5.0))]);
        let body = "views:\n  - type: table\n    order: [file.name, rating]\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, std::slice::from_ref(&note));
        let scene = table(&base, &request);
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "Name"));
        assert!(texts.iter().any(|text| text == "rating"));
        assert!(texts.iter().any(|text| text == "a"));
        assert!(texts.iter().any(|text| text == "5"));
    }

    #[test]
    fn table_rows_use_theme_tokens_and_stripes() {
        let notes = [
            note("a", vec![("rating", FieldValue::Number(5.0))]),
            note("b", vec![("rating", FieldValue::Number(4.0))]),
        ];
        let body = "views:\n  - type: table\n    order: [file.name, rating]\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, &notes);
        let scene = table(&base, &request);
        let tokens = |wanted: &str| {
            scene.items.iter().any(|item| match item {
                SceneItem::Rect { fill: Some(Brush::Token(token)), .. } => token == wanted,
                SceneItem::Path { stroke: Some(stroke), .. } => matches!(&stroke.brush, Brush::Token(token) if token == wanted),
                _ => false,
            })
        };
        assert!(tokens("surface"), "header fill uses the theme surface token");
        assert!(tokens("surface-subtle"), "alternating rows use the subtle surface token");
        assert!(tokens("border-subtle"), "grid lines use the subtle border token");
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Rect { rect, fill: Some(Brush::Token(fill)), stroke: Some(stroke), .. }
                if fill == "surface" && rect.height <= 24.0 && matches!(&stroke.brush, Brush::Token(token) if token == "border-subtle")
        )), "active view switch renders as a compact pill");
    }

    #[test]
    fn an_empty_table_explains_itself() {
        let base = Base::parse("filters: 'type == \"book\"'\n").unwrap();
        let request = request("", &[]);
        let scene = table(&base, &request);
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "No notes matched")
        )));
    }

    #[test]
    fn formula_columns_are_sorted_displayed_and_hit_like_properties() {
        let notes = vec![
            note(
                "a",
                vec![
                    ("price", FieldValue::Number(10.0)),
                    ("quantity", FieldValue::Number(2.0)),
                ],
            ),
            note(
                "b",
                vec![
                    ("price", FieldValue::Number(3.0)),
                    ("quantity", FieldValue::Number(5.0)),
                ],
            ),
        ];
        let body = "formulas:\n  total: price * quantity\nproperties:\n  file.name: {}\n  formula.total: {}\nviews:\n  - type: table\n    order: [file.name, formula.total]\n    sort:\n      - property: formula.total\n        direction: desc\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, &notes);
        let scene = table(&base, &request);
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "total"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "20"));
        assert!(texts.iter().any(|text| text == "15"));
        let row_b = scene
            .hits
            .iter()
            .find(|hit| hit.id == "property:Books/b.md:formula.total")
            .expect("formula cell hit");
        assert!(row_b.rect.y > 28.0, "sorted order puts b first");
    }

    #[test]
    fn summaries_compute_per_column_and_use_a_view_override() {
        let notes = vec![
            note("a", vec![("rating", FieldValue::Number(3.0))]),
            note("b", vec![("rating", FieldValue::Number(5.0))]),
            note("c", vec![("rating", FieldValue::Number(4.0))]),
        ];
        let body = "summaries:\n  rating: Sum\nviews:\n  - type: table\n    order: [file.name, rating]\n    summaries:\n      rating: Average\n      file.name: Count\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, &notes);
        let scene = table(&base, &request);
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "Avg: 4"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "Count: 3"), "{texts:?}");
        assert!(!texts.iter().any(|text| text == "Sum: 12"));
    }

    #[test]
    fn grouping_orders_groups_and_adds_headers_and_per_group_summaries() {
        let notes = vec![
            note(
                "a",
                vec![
                    ("status", FieldValue::Text("done".into())),
                    ("score", FieldValue::Number(2.0)),
                ],
            ),
            note(
                "b",
                vec![
                    ("status", FieldValue::Text("active".into())),
                    ("score", FieldValue::Number(5.0)),
                ],
            ),
            note(
                "c",
                vec![
                    ("status", FieldValue::Text("done".into())),
                    ("score", FieldValue::Number(4.0)),
                ],
            ),
        ];
        let body = "views:\n  - type: table\n    order: [file.name, status, score]\n    groupBy:\n      property: status\n      direction: ASC\n    summaries:\n      score: Sum\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, &notes);
        let scene = table(&base, &request);
        let texts = texts(&scene);
        assert!(
            texts.iter().any(|text| text == "status: active (1)"),
            "{texts:?}"
        );
        assert!(
            texts.iter().any(|text| text == "status: done (2)"),
            "{texts:?}"
        );
        assert!(texts.iter().any(|text| text == "Sum: 6"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "Sum: 5"), "{texts:?}");
        let active = texts
            .iter()
            .position(|text| text == "status: active (1)")
            .unwrap();
        let done = texts
            .iter()
            .position(|text| text == "status: done (2)")
            .unwrap();
        assert!(active < done, "ascending group order");
    }

    #[test]
    fn long_cells_are_truncated_for_table_display() {
        assert_eq!(truncate("short"), "short");
        let long = "x".repeat(50);
        let cut = truncate(&long);
        assert_eq!(cut.chars().count(), MAX_CHARS);
        assert!(cut.ends_with('…'));
    }
}

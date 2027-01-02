//! Base table -> Scene (columns, groups, summaries and hits).

use milly_api::{
    Brush, HitRegion, NoteEntry, PathSegment, Point, Rect, RenderRequest, Scene, SceneItem, Stroke,
    TextMeasure, TextSpan,
};

use super::base::{Base, Missing, Requirement, ViewKind};

const PAD: f64 = 8.0;
const MIN_COLUMN: f64 = 48.0;
const SWITCH_GAP: f64 = 4.0;
const SWITCH_PAD_X: f64 = 8.0;
const SWITCH_PAD_Y: f64 = 3.0;
const ELLIPSIS: &str = "…";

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
                .map(|column| base.cell(note, column))
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    let layout = layout_rows(base, &rows, &columns);
    let widths = column_widths(request, &headers, &cells, &layout, size);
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
                note_row.is_multiple_of(2)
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
        let room = (widths[index] - PAD * 2.0).max(0.0);
        push_clipped(&mut scene, request.measure(), column, Point::new(x + PAD, baseline), size, "text", room);
        x += widths[index];
    }
    for (layout_index, item) in layout.iter().enumerate() {
        let top = row_height * (layout_index + 1) as f64;
        let y = top + baseline;
        match item {
            LayoutRow::Group { label } => {
                let room = (width - PAD * 2.0).max(0.0);
                push_clipped(&mut scene, request.measure(), label, Point::new(PAD, y), size, "accent", room);
            }
            LayoutRow::Note { index } => {
                let note = rows[*index];
                let mut x = 0.0;
                for (column_index, column) in columns.iter().enumerate() {
                    let raw = cells[*index]
                        .get(column_index)
                        .map_or("", String::as_str);
                    let room = (widths[column_index] - PAD * 2.0).max(0.0);
                    push_clipped(&mut scene, request.measure(), raw, Point::new(x + PAD, y), size, "text-secondary", room);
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
                for (column_index, raw) in cells.iter().enumerate() {
                    let room = (widths[column_index] - PAD * 2.0).max(0.0);
                    push_clipped(&mut scene, request.measure(), raw, Point::new(x + PAD, y), size, "text", room);
                    x += widths[column_index];
                }
            }
        }
    }
    if rows.is_empty() {
        let available = request.width().max(1.0);
        let room = (available - PAD * 2.0).max(0.0);
        push_clipped(&mut scene, request.measure(), "No notes matched", Point::new(PAD, row_height + PAD), size, "text-muted", room);
    }
    view_switch(&mut scene, base, request, total_height + PAD);
    scene
}

fn column_widths(
    request: &RenderRequest<'_>,
    headers: &[String],
    cells: &[Vec<String>],
    layout: &[LayoutRow],
    size: f32,
) -> Vec<f64> {
    let measure = request.measure();
    let natural: Vec<f64> = headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let mut widest = measure.measure_text(header, size, None).width;
            for row in cells {
                if let Some(text) = row.get(index) {
                    widest = widest.max(measure.measure_text(text, size, None).width);
                }
            }
            for item in layout {
                if let LayoutRow::Summary { cells } = item
                    && let Some(text) = cells.get(index)
                {
                    widest = widest.max(measure.measure_text(text, size, None).width);
                }
            }
            widest + PAD * 2.0
        })
        .collect();
    let available = request.width().max(1.0);
    let total: f64 = natural.iter().sum();
    if total <= available {
        return natural;
    }
    let count = natural.len() as f64;
    let min = (available / count).min(MIN_COLUMN);
    if min * count >= available {
        return vec![available / count; natural.len()];
    }
    let extra_total: f64 = natural.iter().map(|width| (width - min).max(0.0)).sum();
    let mut widths: Vec<f64> = if extra_total > 0.0 {
        let spare = available - min * count;
        natural
            .iter()
            .map(|width| min + spare * ((width - min).max(0.0) / extra_total))
            .collect()
    } else {
        vec![min; natural.len()]
    };
    let total: f64 = widths.iter().sum();
    if total > available {
        for width in &mut widths {
            *width *= available / total;
        }
    }
    widths
}

pub(crate) fn ellipsize(
    measure: &dyn TextMeasure,
    text: &str,
    size: f32,
    max_width: f64,
) -> String {
    if max_width <= 0.0 {
        return String::new();
    }
    if measure.measure_text(text, size, None).width <= max_width {
        return text.to_owned();
    }
    if measure.measure_text(ELLIPSIS, size, None).width > max_width {
        return String::new();
    }
    let mut kept = String::new();
    for ch in text.chars() {
        let mut candidate = kept.clone();
        candidate.push(ch);
        let mut probe = candidate.clone();
        probe.push_str(ELLIPSIS);
        if measure.measure_text(&probe, size, None).width > max_width {
            break;
        }
        kept = candidate;
    }
    kept.push_str(ELLIPSIS);
    kept
}

fn layout_rows(base: &Base, rows: &[&NoteEntry], columns: &[String]) -> Vec<LayoutRow> {
    let groups = base.group_indices(rows);
    let grouped = base.group_by.is_some();
    let mut layout = Vec::new();
    for (label, indices) in groups {
        if grouped {
            let label = match &base.group_by {
                Some(group_by) => group_heading(&group_by.property, &label, indices.len()),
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
                .map(|column| base.summary_cell(&group_rows, column).unwrap_or_default())
                .collect();
            layout.push(LayoutRow::Summary { cells });
        }
    }
    layout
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

pub(crate) fn push_clipped(
    scene: &mut Scene,
    measure: &dyn TextMeasure,
    text: &str,
    at: Point,
    size: f32,
    token: &str,
    room: f64,
) {
    let text = ellipsize(measure, text, size, room);
    if !text.is_empty() {
        push_table_text(scene, &text, at.x, at.y, size, token);
    }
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
    let measure = request.measure();
    let kinds = [("table", "Table"), ("list", "List")];
    let widths: Vec<f64> = kinds
        .iter()
        .map(|(_, label)| (measure.measure_text(label, size, None).width + SWITCH_PAD_X * 2.0).max(32.0))
        .collect();
    let text_heights: Vec<f64> = kinds
        .iter()
        .map(|(_, label)| measure.measure_text(label, size, None).height)
        .collect();
    let line_height = text_heights.iter().copied().fold(0.0, f64::max);
    let height = (line_height + SWITCH_PAD_Y * 2.0).clamp(20.0, 24.0);
    let mut x = 0.0;
    for (index, (kind, label)) in kinds.iter().enumerate() {
        let brush = if *kind == active {
            Brush::Token("accent".into())
        } else {
            Brush::Token("text-muted".into())
        };
        let width = widths[index];
        if *kind == active {
            scene.push(SceneItem::Rect {
                rect: Rect::new(x, y, width, height),
                radius: 6.0,
                fill: Some(Brush::Token("surface".into())),
                stroke: Some(Stroke::new(1.0, Brush::Token("border-subtle".into()))),
            });
        }
        let text_y = y + ((height - text_heights[index]) / 2.0).max(0.0);
        push_label(scene, label, x + SWITCH_PAD_X, text_y, size, brush);
        scene.hits.push(HitRegion {
            id: format!("base:view:{kind}"),
            rect: Rect::new(x, y, width, height),
        });
        x += width + SWITCH_GAP;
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
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, 64.0),
        radius: 8.0,
        fill: Some(Brush::Token("surface".into())),
        stroke: None,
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

/// Group headings show the property name for plain note fields, but a formula
/// name is an implementation detail; formula groups show only their value.
pub(crate) fn group_heading(property: &str, label: &str, count: usize) -> String {
    if property.to_ascii_lowercase().starts_with("formula.") {
        format!("{label} ({count})")
    } else {
        format!("{}: {label} ({count})", header(property))
    }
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
        request_width(body, notes, 500.0)
    }

    fn request_width<'a>(body: &'a str, notes: &'a [NoteEntry], width: f64) -> RenderRequest<'a> {
        RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width,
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
    fn formula_groups_show_their_value_without_the_formula_key() {
        let notes = vec![
            note("a", vec![("status", FieldValue::Text("done".into()))]),
            note("b", vec![("status", FieldValue::Text("active".into()))]),
        ];
        let body = "formulas:\n  bucket: 'if(status == \"done\", \"Готово\", \"В работе\")'\nviews:\n  - type: table\n    order: [file.name, formula.bucket]\n    groupBy: formula.bucket\n";
        let base = Base::parse(body).unwrap();
        let request = request(body, &notes);
        let scene = table(&base, &request);
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "Готово (1)"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "В работе (1)"), "{texts:?}");
        assert!(
            !texts.iter().any(|text| text.contains("bucket:")),
            "formula key must not leak into the group heading: {texts:?}"
        );
    }

    fn text_bounds(item: &SceneItem) -> Option<(Point, f64, f64)> {
        let SceneItem::Text { at, size, spans, .. } = item else {
            return None;
        };
        let text = spans
            .iter()
            .map(|span| span.text.as_str())
            .collect::<String>();
        let metrics = Approximate.measure_text(&text, *size, None);
        Some((*at, metrics.width, metrics.height))
    }

    #[test]
    fn long_cells_are_truncated_by_measured_width() {
        assert_eq!(ellipsize(&Approximate, "short", 14.0, 120.0), "short");
        let long = "Очень длинный заголовок книги, который не помещается в колонку".repeat(2);
        let cut = ellipsize(&Approximate, &long, 14.0, 120.0);
        assert!(cut.ends_with('…'), "{cut}");
        assert!(Approximate.measure_text(&cut, 14.0, None).width <= 120.001);
        assert_eq!(ellipsize(&Approximate, &long, 14.0, 2.0), "");
    }

    #[test]
    fn narrow_table_fits_width_and_text_stays_inside_columns() {
        let long_ru = "Очень длинное значение свойства для узкого экрана телефона";
        let long_en = "A very long english property value that would overflow a narrow column";
        let notes = vec![note(
            "Длинное название заметки",
            vec![
                ("first", FieldValue::Text(long_ru.into())),
                ("second", FieldValue::Text(long_en.into())),
                ("third", FieldValue::Text("третье значение".into())),
                ("fourth", FieldValue::Number(123456.0)),
            ],
        )];
        let body = "views:\n  - type: table\n    order: [file.name, first, second, third, fourth]\n";
        let base = Base::parse(body).unwrap();
        let width = 320.0;
        let request = request_width(body, &notes, width);
        let scene = table(&base, &request);
        for item in &scene.items {
            match item {
                SceneItem::Rect { rect, .. } => {
                    assert!(rect.x >= 0.0 && rect.x + rect.width <= width + 0.01, "{rect:?}");
                }
                SceneItem::Text { .. } => {
                    let (at, text_width, text_height) = text_bounds(item).unwrap();
                    assert!(at.x >= 0.0 && at.x + text_width <= width + 0.01, "{at:?} width={text_width}");
                    assert!(at.y + text_height <= 200.0, "text is vertically inside the rows");
                }
                _ => {}
            }
        }
        let texts = texts(&scene);
        assert!(
            texts.iter().any(|text| text.ends_with('…')),
            "long cells are ellipsized: {texts:?}"
        );
        let active_pill = scene
            .items
            .iter()
            .find_map(|item| match item {
                SceneItem::Rect {
                    rect,
                    radius,
                    fill: Some(Brush::Token(fill)),
                    stroke: Some(stroke),
                } if *radius == 6.0
                    && fill == "surface"
                    && matches!(&stroke.brush, Brush::Token(token) if token == "border-subtle") =>
                {
                    Some(*rect)
                }
                _ => None,
            })
            .expect("active view switch pill");
        let (label_at, _, label_height) = scene
            .items
            .iter()
            .find_map(|item| match item {
                SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "Table") => {
                    text_bounds(item)
                }
                _ => None,
            })
            .expect("Table label");
        assert!(label_at.x >= active_pill.x && label_at.y >= active_pill.y);
        assert!(label_at.y + label_height <= active_pill.y + active_pill.height + 0.01);
        let (pill_center, text_center) = (
            active_pill.y + active_pill.height / 2.0,
            label_at.y + label_height / 2.0,
        );
        assert!((pill_center - text_center).abs() <= 0.75, "label is vertically centered: {pill_center} vs {text_center}");
        let hit = scene
            .hits
            .iter()
            .find(|hit| hit.id == "base:view:table")
            .expect("table hit");
        assert_eq!(
            (hit.rect.x, hit.rect.y, hit.rect.width, hit.rect.height),
            (active_pill.x, active_pill.y, active_pill.width, active_pill.height)
        );
    }
}

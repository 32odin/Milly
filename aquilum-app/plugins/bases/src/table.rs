//! Base table -> Scene.

use milly_api::{
    Brush, Color, NoteEntry, PathSegment, Point, Rect, RenderRequest, Scene, SceneItem, Stroke,
    TextSpan,
};

use super::base::Base;
use super::filter::value_of;

const PAD: f64 = 8.0;
const MIN_WIDTH: f64 = 60.0;
const MAX_WIDTH: f64 = 260.0;
const MAX_CHARS: usize = 42;

pub(crate) fn table(base: &Base, request: &RenderRequest<'_>) -> Scene {
    let rows = base.rows(request.notes);
    let columns = base.column_names(&rows);
    let headers: Vec<String> = columns.iter().map(|column| header(column)).collect();
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|note| columns.iter().map(|column| cell(column, note)).collect())
        .collect();
    let size = request.font_size.max(12.0);
    let line = f64::from(size) * 1.8;
    let row = line.max(28.0);
    let widths: Vec<f64> = headers
        .iter()
        .enumerate()
        .map(|(index, header)| {
            let widest = cells
                .iter()
                .map(|row| request.measure.measure_text(&row[index], size, None).width)
                .fold(
                    request.measure.measure_text(header, size, None).width,
                    f64::max,
                );
            (widest + PAD * 2.0).clamp(MIN_WIDTH, MAX_WIDTH)
        })
        .collect();
    let width: f64 = widths.iter().sum();
    let height = row * (cells.len() + 1) as f64;
    let mut scene = Scene::new();
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, row),
        radius: 0.0,
        fill: Some(Brush::Color(Color::rgba(127, 127, 127, 28))),
        stroke: None,
    });
    let grid = Brush::Color(Color::rgba(127, 127, 127, 55));
    for (index, x) in widths
        .iter()
        .scan(0.0, |x, width| {
            let at = *x;
            *x += *width;
            Some(at)
        })
        .chain(std::iter::once(width))
        .enumerate()
    {
        if index == 0 {
            continue;
        }
        scene.push(SceneItem::Path {
            segments: vec![
                PathSegment::MoveTo(Point::new(x, 0.0)),
                PathSegment::LineTo(Point::new(x, height)),
            ],
            fill: None,
            stroke: Some(Stroke::new(1.0, grid.clone())),
        });
    }
    for index in 0..=cells.len() {
        let y = row * index as f64;
        scene.push(SceneItem::Path {
            segments: vec![
                PathSegment::MoveTo(Point::new(0.0, y)),
                PathSegment::LineTo(Point::new(width, y)),
            ],
            fill: None,
            stroke: Some(Stroke::new(1.0, grid.clone())),
        });
    }
    let mut x = 0.0;
    for (index, header) in headers.iter().enumerate() {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(header.clone())],
            at: Point::new(x + PAD, (row - f64::from(size)) / 2.0),
            size,
            brush: Brush::Token("text".into()),
        });
        x += widths[index];
    }
    for (row_index, cells) in cells.iter().enumerate() {
        let mut x = 0.0;
        let y = row * (row_index + 1) as f64 + (row - f64::from(size)) / 2.0;
        for (index, text) in cells.iter().enumerate() {
            scene.push(SceneItem::Text {
                spans: vec![TextSpan::new(text.clone())],
                at: Point::new(x + PAD, y),
                size,
                brush: Brush::Token("text-secondary".into()),
            });
            x += widths[index];
        }
    }
    if cells.is_empty() {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new("No notes matched")],
            at: Point::new(PAD, row + PAD),
            size,
            brush: Brush::Token("text-muted".into()),
        });
    }
    scene
}

fn header(column: &str) -> String {
    match column.to_ascii_lowercase().as_str() {
        "file.name" => "Name".into(),
        _ => column.strip_prefix("note.").unwrap_or(column).to_owned(),
    }
}

fn cell(column: &str, note: &NoteEntry) -> String {
    let text = match column.to_ascii_lowercase().as_str() {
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
    };
    truncate(&text)
}

fn truncate(text: &str) -> String {
    if text.chars().count() <= MAX_CHARS {
        return text.to_owned();
    }
    let mut short: String = text.chars().take(MAX_CHARS - 1).collect();
    short.push('…');
    short
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::{Approximate, FieldValue, NoteField};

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
            width: 400.0,
            font_size: 14.0,
            measure: &Approximate,
            notes: std::slice::from_ref(&note),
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
            width: 400.0,
            font_size: 14.0,
            measure: &Approximate,
            notes: &[],
        };
        let scene = table(&base, &request);
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "No notes matched")
        )));
    }
}

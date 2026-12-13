//! Neutral table scene shared by query plugins (Bases, Dataview).
//!
//! Widths are measured with the host font, so the same table looks native in
//! the editor and in exported drawings.

use crate::TextMeasure;
use crate::scene::{Brush, Color, PathSegment, Point, Rect, Scene, SceneItem, Stroke, TextSpan};

const PAD: f64 = 8.0;
const MIN_WIDTH: f64 = 60.0;
const MAX_WIDTH: f64 = 260.0;
const MAX_CHARS: usize = 42;
const EMPTY: &str = "No notes matched";

pub fn table_scene(
    columns: &[String],
    rows: &[Vec<String>],
    size: f32,
    measure: &dyn TextMeasure,
) -> Scene {
    let size = size.max(12.0);
    let line = f64::from(size) * 1.8;
    let row = line.max(28.0);
    let mut scene = Scene::new();
    if columns.is_empty() {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(EMPTY)],
            at: Point::new(PAD, PAD),
            size,
            brush: Brush::Token("text-muted".into()),
        });
        return scene;
    }
    let cells: Vec<Vec<String>> = rows
        .iter()
        .map(|row| row.iter().map(|cell| truncate(cell)).collect())
        .collect();
    let widths: Vec<f64> = columns
        .iter()
        .enumerate()
        .map(|(index, column)| {
            let widest = cells
                .iter()
                .map(|row| {
                    measure
                        .measure_text(row.get(index).map_or("", String::as_str), size, None)
                        .width
                })
                .fold(measure.measure_text(column, size, None).width, f64::max);
            (widest + PAD * 2.0).clamp(MIN_WIDTH, MAX_WIDTH)
        })
        .collect();
    let width: f64 = widths.iter().sum();
    let height = row * (cells.len() + 1) as f64;
    scene.push(SceneItem::Rect {
        rect: Rect::new(0.0, 0.0, width, row),
        radius: 0.0,
        fill: Some(Brush::Color(Color::rgba(127, 127, 127, 28))),
        stroke: None,
    });
    let grid = Brush::Color(Color::rgba(127, 127, 127, 55));
    let mut x = 0.0;
    for width in &widths {
        x += width;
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
    for (index, column) in columns.iter().enumerate() {
        scene.push(SceneItem::Text {
            spans: vec![TextSpan::new(column.clone())],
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
            spans: vec![TextSpan::new(EMPTY)],
            at: Point::new(PAD, row + PAD),
            size,
            brush: Brush::Token("text-muted".into()),
        });
    }
    scene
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
    use crate::Approximate;

    #[test]
    fn a_table_has_headers_cells_and_an_empty_state() {
        let scene = table_scene(
            &["Name".into(), "Rating".into()],
            &[vec!["a".into(), "5".into()]],
            14.0,
            &Approximate,
        );
        let texts_of = |scene: &Scene| {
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
                .collect::<Vec<_>>()
        };
        let texts = texts_of(&scene);
        assert!(texts.contains(&"Name".to_owned()));
        assert!(texts.contains(&"a".to_owned()));
        let empty = table_scene(&["Name".into()], &[], 14.0, &Approximate);
        assert!(texts_of(&empty).iter().any(|text| text == EMPTY));
    }

    #[test]
    fn an_empty_column_list_still_explains_itself() {
        let scene = table_scene(&[], &[], 14.0, &Approximate);
        assert!(matches!(&scene.items[0], SceneItem::Text { spans, .. } if spans[0].text == EMPTY));
    }
}

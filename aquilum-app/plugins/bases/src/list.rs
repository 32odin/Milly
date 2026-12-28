//! Base list view -> Scene (cards, groups and summaries).

use milly_api::{Brush, HitRegion, Point, Rect, RenderRequest, Scene, SceneItem, Stroke, TextSpan};

use super::base::Base;
use super::table::{cell, ellipsize, header};

pub(crate) fn list(base: &Base, request: &RenderRequest<'_>) -> Scene {
    let rows = base.rows(request.notes());
    let columns = base.column_names(&rows);
    let mut scene = Scene::new();
    if rows.is_empty() {
        return super::table::empty_notice(request);
    }
    let size = request.font_size().max(12.0);
    let title_size = size + 2.0;
    let pad = 12.0;
    let width = request.width().max(1.0).min(720.0);
    let content_width = (width - pad * 2.0).max(0.0);
    let row_gap = 8.0;
    let line_height = f64::from(size) * 1.55;
    let title_height = f64::from(title_size) * 1.5;
    let property_columns: Vec<&String> = columns
        .iter()
        .filter(|column| !column.eq_ignore_ascii_case("file.name"))
        .collect();
    let mut y = 0.0;
    let groups = base.group_indices(&rows);
    for (label, indices) in &groups {
        if let Some(group_by) = &base.group_by {
            let heading = format!(
                "{}: {} ({})",
                header(&group_by.property),
                label,
                indices.len()
            );
            let heading = ellipsize(request.measure(), &heading, title_size, width);
            if !heading.is_empty() {
                scene.push(SceneItem::Text {
                    spans: vec![TextSpan::new(heading)],
                    at: Point::new(0.0, y + f64::from(title_size)),
                    size: title_size,
                    brush: Brush::Token("accent".into()),
                });
            }
            y += title_height + 4.0;
        }
        for index in indices {
            let note = rows[*index];
            let properties_height = property_columns.len() as f64 * line_height;
            let height = pad + title_height + properties_height + pad;
            let rect = Rect::new(0.0, y, width, height);
            scene.push(SceneItem::Rect {
                rect,
                radius: 10.0,
                fill: Some(Brush::Token("surface".into())),
                stroke: Some(Stroke::new(1.0, Brush::Token("border-subtle".into()))),
            });
            let title_y = y + pad + f64::from(title_size);
            let title = ellipsize(request.measure(), &note.title, title_size, content_width);
            if !title.is_empty() {
                scene.push(SceneItem::Text {
                    spans: vec![TextSpan::new(title)],
                    at: Point::new(pad, title_y),
                    size: title_size,
                    brush: Brush::Token("text".into()),
                });
            }
            scene.hits.push(HitRegion {
                id: format!("open:{}", note.path),
                rect: Rect::new(0.0, y, width, pad + title_height),
            });
            let mut value_y = title_y + line_height;
            for column in &property_columns {
                let label = header(column);
                let text = cell(base, column, note);
                let line = if text.is_empty() {
                    format!("{label}: —")
                } else {
                    format!("{label}: {text}")
                };
                let line = ellipsize(request.measure(), &line, size, content_width);
                if !line.is_empty() {
                    scene.push(SceneItem::Text {
                        spans: vec![TextSpan::new(line)],
                        at: Point::new(pad, value_y),
                        size,
                        brush: Brush::Token("text-secondary".into()),
                    });
                }
                scene.hits.push(HitRegion {
                    id: format!("property:{}:{}", note.path, column),
                    rect: Rect::new(0.0, value_y - f64::from(size), width, line_height),
                });
                value_y += line_height;
            }
            y += height + row_gap;
        }
        if !base.summaries.is_empty() {
            let group_rows: Vec<&milly_api::NoteEntry> =
                indices.iter().map(|index| rows[*index]).collect();
            for column in &columns {
                let Some(summary) = base.summary_cell(&group_rows, column) else {
                    continue;
                };
                let line = format!("{}: {}", header(column), summary);
                let line = ellipsize(request.measure(), &line, size, content_width);
                if !line.is_empty() {
                    scene.push(SceneItem::Text {
                        spans: vec![TextSpan::new(line)],
                        at: Point::new(pad, y + f64::from(size)),
                        size,
                        brush: Brush::Token("text-muted".into()),
                    });
                }
                y += line_height;
            }
            y += 4.0;
        }
    }
    super::table::view_switch(&mut scene, base, request, y);
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::base::Base as BaseModel;
    use milly_api::{Approximate, FieldValue, NoteEntry, NoteField, RenderRequest, SceneItem, TextMeasure};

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
    fn list_view_shows_titles_values_and_edit_hits() {
        let note = NoteEntry {
            path: "Books/a.md".into(),
            title: "a".into(),
            fields: vec![NoteField {
                key: "rating".into(),
                value: FieldValue::Number(5.0),
            }],
            modified_ms: 0,
        };
        let body = "views:\n  - type: list\n    order: [file.name, rating]\n";
        let base = BaseModel::parse(body).unwrap();
        let request = RenderRequest {
            language: "base",
            body,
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
            base_views: &milly_api::NoBaseViews,
        };
        let scene = list(&base, &request);
        let texts = texts(&scene);
        assert!(texts.iter().any(|text| text == "a"));
        assert!(texts.iter().any(|text| text == "rating: 5"));
        assert!(scene.hits.iter().any(|hit| hit.id == "open:Books/a.md"));
        assert!(
            scene
                .hits
                .iter()
                .any(|hit| hit.id == "property:Books/a.md:rating")
        );
    }

    #[test]
    fn list_grouping_and_formulas_render_headers_summaries_and_values() {
        let notes = vec![
            NoteEntry {
                path: "Books/a.md".into(),
                title: "a".into(),
                fields: vec![
                    NoteField {
                        key: "status".into(),
                        value: FieldValue::Text("done".into()),
                    },
                    NoteField {
                        key: "price".into(),
                        value: FieldValue::Number(4.0),
                    },
                    NoteField {
                        key: "quantity".into(),
                        value: FieldValue::Number(3.0),
                    },
                ],
                modified_ms: 0,
            },
            NoteEntry {
                path: "Books/b.md".into(),
                title: "b".into(),
                fields: vec![
                    NoteField {
                        key: "status".into(),
                        value: FieldValue::Text("done".into()),
                    },
                    NoteField {
                        key: "price".into(),
                        value: FieldValue::Number(2.0),
                    },
                    NoteField {
                        key: "quantity".into(),
                        value: FieldValue::Number(1.0),
                    },
                ],
                modified_ms: 0,
            },
        ];
        let body = "formulas:\n  total: price * quantity\nviews:\n  - type: list\n    order: [file.name, formula.total]\n    groupBy: status\n    summaries:\n      formula.total: Sum\n";
        let base = BaseModel::parse(body).unwrap();
        let request = RenderRequest {
            language: "base",
            body,
            context: milly_api::RenderContext {
                width: 400.0,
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
            base_views: &milly_api::NoBaseViews,
        };
        let scene = list(&base, &request);
        let texts = texts(&scene);
        assert!(
            texts.iter().any(|text| text == "status: done (2)"),
            "{texts:?}"
        );
        assert!(texts.iter().any(|text| text == "total: 12"), "{texts:?}");
        assert!(texts.iter().any(|text| text == "total: 2"), "{texts:?}");
        assert!(
            texts.iter().any(|text| text == "total: Sum: 14"),
            "{texts:?}"
        );
    }

    #[test]
    fn narrow_list_fits_width_and_ellipsizes_long_lines() {
        let note = NoteEntry {
            path: "Books/a.md".into(),
            title: "Очень длинное название заметки, которое не должно вылезти за карточку".into(),
            fields: vec![NoteField {
                key: "summary".into(),
                value: FieldValue::Text(
                    "Очень длинное значение свойства, которое тоже не должно вылезти за границу карточки на узком экране".into(),
                ),
            }],
            modified_ms: 0,
        };
        let body = "views:\n  - type: list\n    order: [file.name, summary]\n";
        let base = BaseModel::parse(body).unwrap();
        for width in [320.0, 280.0] {
            let request = RenderRequest {
                language: "base",
                body,
                context: milly_api::RenderContext {
                    width,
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
                base_views: &milly_api::NoBaseViews,
            };
            let scene = list(&base, &request);
            let card = scene
                .items
                .iter()
                .find_map(|item| match item {
                    SceneItem::Rect { rect, radius, stroke: Some(_), .. } if *radius == 10.0 => Some(*rect),
                    _ => None,
                })
                .expect("list card");
            assert!(card.x >= 0.0 && card.x + card.width <= width + 0.01, "{card:?} at {width}");
            for item in &scene.items {
                if let SceneItem::Text { at, size, spans, .. } = item {
                    let text = spans.iter().map(|span| span.text.as_str()).collect::<String>();
                    let metrics = Approximate.measure_text(&text, *size, None);
                    assert!(at.x >= 0.0 && at.x + metrics.width <= width + 0.01, "{at:?} {text:?} at {width}");
                    if *size <= 16.0 && at.x >= 12.0 {
                        assert!(
                            at.x + metrics.width <= card.x + card.width - 12.0 + 0.01,
                            "text stays inside the card padding: {text:?}"
                        );
                    }
                }
            }
            let texts = texts(&scene);
            assert!(texts.iter().any(|text| text.ends_with('…')), "long lines are ellipsized: {texts:?}");
            assert!(!texts.iter().any(|text| text.ends_with(':')));
        }
    }
}

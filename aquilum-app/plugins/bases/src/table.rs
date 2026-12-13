//! Base table -> Scene.

use milly_api::{NoteEntry, RenderRequest, Scene};

use super::base::Base;
use super::filter::value_of;

pub(crate) fn table(base: &Base, request: &RenderRequest<'_>) -> Scene {
    let rows = base.rows(request.notes);
    let columns = base.column_names(&rows);
    let headers = columns
        .iter()
        .map(|column| header(column))
        .collect::<Vec<_>>();
    let cells = rows
        .iter()
        .map(|note| columns.iter().map(|column| cell(column, note)).collect())
        .collect::<Vec<Vec<_>>>();
    milly_api::table_scene(&headers, &cells, request.font_size, request.measure)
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
            width: 400.0,
            font_size: 14.0,
            measure: &Approximate,
            notes: std::slice::from_ref(&note),
            dataview: None,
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
            dataview: None,
        };
        let scene = table(&base, &request);
        assert!(scene.items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text == "No notes matched")
        )));
    }
}

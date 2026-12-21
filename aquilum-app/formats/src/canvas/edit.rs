//! JSON Canvas 1.0 editing helpers.
//!
//! Edits operate on `serde_json::Value` objects so unknown top-level, node and
//! edge fields survive a round-trip. Every result is validated with the parser.

use serde_json::{Map, Value, json};
use std::collections::HashSet;

fn parse_object(source: &str) -> Result<Map<String, Value>, String> {
    let value: Value = serde_json::from_str(source).map_err(|error| error.to_string())?;
    value
        .as_object()
        .cloned()
        .ok_or_else(|| "top-level value must be an object".to_owned())
}

fn serialize(object: &Map<String, Value>, trailing_newline: bool) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(&Value::Object(object.clone()))
        .map_err(|error| error.to_string())?;
    if trailing_newline {
        text.push('\n');
    }
    super::parse::parse(&text)?;
    Ok(text)
}

fn finish(object: Map<String, Value>, newline: bool) -> Result<String, String> {
    serialize(&object, newline)
}

fn existing_ids(object: &Map<String, Value>, key: &str) -> HashSet<String> {
    object
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| item.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

fn next_id(taken: &HashSet<String>, prefix: &str) -> String {
    let mut index = 1u64;
    loop {
        let candidate = format!("{prefix}{index}");
        if !taken.contains(&candidate) {
            return candidate;
        }
        index += 1;
    }
}

fn array_mut<'a>(object: &'a mut Map<String, Value>, key: &str) -> &'a mut Vec<Value> {
    let value = object
        .entry(key.to_owned())
        .or_insert_with(|| Value::Array(Vec::new()));
    if !value.is_array() {
        *value = Value::Array(Vec::new());
    }
    value.as_array_mut().expect("array")
}

pub fn add_text_node(
    source: &str,
    x: f64,
    y: f64,
    text: &str,
    width: f64,
    height: f64,
) -> Result<(String, String), String> {
    add_node(
        source,
        json!({
            "type": "text",
            "x": x,
            "y": y,
            "width": width,
            "height": height,
            "text": text,
        }),
    )
}

pub fn add_file_node(
    source: &str,
    x: f64,
    y: f64,
    file: &str,
    width: f64,
    height: f64,
) -> Result<(String, String), String> {
    add_node(
        source,
        json!({
            "type": "file",
            "x": x,
            "y": y,
            "width": width,
            "height": height,
            "file": file,
        }),
    )
}

pub fn add_link_node(
    source: &str,
    x: f64,
    y: f64,
    url: &str,
    width: f64,
    height: f64,
) -> Result<(String, String), String> {
    add_node(
        source,
        json!({
            "type": "link",
            "x": x,
            "y": y,
            "width": width,
            "height": height,
            "url": url,
        }),
    )
}

fn add_node(source: &str, mut node: Value) -> Result<(String, String), String> {
    let mut object = parse_object(source)?;
    let taken = existing_ids(&object, "nodes");
    let id = next_id(&taken, "n");
    node.as_object_mut()
        .ok_or_else(|| "new node must be an object".to_owned())?
        .insert("id".into(), Value::String(id.clone()));
    array_mut(&mut object, "nodes").push(node);
    let updated = finish(object, source.ends_with('\n'))?;
    Ok((updated, id))
}

pub fn move_node(source: &str, id: &str, dx: f64, dy: f64) -> Result<String, String> {
    if !dx.is_finite() || !dy.is_finite() {
        return Err("move delta must be finite".to_owned());
    }
    let mut object = parse_object(source)?;
    let node = object
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .and_then(|nodes| {
            nodes
                .iter_mut()
                .find(|node| node.get("id").and_then(Value::as_str) == Some(id))
        })
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("node `{id}` was not found"))?;
    let x = node.get("x").and_then(Value::as_f64).unwrap_or(0.0);
    let y = node.get("y").and_then(Value::as_f64).unwrap_or(0.0);
    node.insert("x".into(), json!(x + dx));
    node.insert("y".into(), json!(y + dy));
    finish(object, source.ends_with('\n'))
}

pub fn delete_node(source: &str, id: &str) -> Result<String, String> {
    let mut object = parse_object(source)?;
    let nodes = object
        .get_mut("nodes")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| format!("node `{id}` was not found"))?;
    let before = nodes.len();
    nodes.retain(|node| node.get("id").and_then(Value::as_str) != Some(id));
    if nodes.len() == before {
        return Err(format!("node `{id}` was not found"));
    }
    if let Some(edges) = object.get_mut("edges").and_then(Value::as_array_mut) {
        edges.retain(|edge| {
            let from = edge.get("fromNode").and_then(Value::as_str);
            let to = edge.get("toNode").and_then(Value::as_str);
            from != Some(id) && to != Some(id)
        });
    }
    finish(object, source.ends_with('\n'))
}

pub fn add_edge(
    source: &str,
    from: &str,
    to: &str,
    label: Option<&str>,
) -> Result<(String, String), String> {
    if from == to {
        return Err("an edge needs two different nodes".to_owned());
    }
    let mut object = parse_object(source)?;
    let nodes = object
        .get("nodes")
        .and_then(Value::as_array)
        .ok_or_else(|| "`nodes` must be an array".to_owned())?;
    for id in [from, to] {
        if !nodes
            .iter()
            .any(|node| node.get("id").and_then(Value::as_str) == Some(id))
        {
            return Err(format!("node `{id}` was not found"));
        }
    }
    let taken = existing_ids(&object, "edges");
    let id = next_id(&taken, "e");
    let mut edge = Map::new();
    edge.insert("id".into(), Value::String(id.clone()));
    edge.insert("fromNode".into(), Value::String(from.to_owned()));
    edge.insert("fromSide".into(), Value::String("right".into()));
    edge.insert("toNode".into(), Value::String(to.to_owned()));
    edge.insert("toSide".into(), Value::String("left".into()));
    edge.insert("toEnd".into(), Value::String("arrow".into()));
    if let Some(label) = label.filter(|label| !label.trim().is_empty()) {
        edge.insert("label".into(), Value::String(label.to_owned()));
    }
    array_mut(&mut object, "edges").push(Value::Object(edge));
    let updated = finish(object, source.ends_with('\n'))?;
    Ok((updated, id))
}

pub fn delete_edge(source: &str, id: &str) -> Result<String, String> {
    let mut object = parse_object(source)?;
    let edges = object
        .get_mut("edges")
        .and_then(Value::as_array_mut)
        .ok_or_else(|| format!("edge `{id}` was not found"))?;
    let before = edges.len();
    edges.retain(|edge| edge.get("id").and_then(Value::as_str) != Some(id));
    if edges.len() == before {
        return Err(format!("edge `{id}` was not found"));
    }
    finish(object, source.ends_with('\n'))
}

/// Update file nodes (and group backgrounds) when a note/file is renamed.
/// Returns `None` when nothing referenced the old path, keeping the file bytes
/// untouched in that case.
pub fn rename_file_links(
    source: &str,
    old_path: &str,
    new_path: &str,
) -> Result<Option<String>, String> {
    let old = normalize(old_path);
    let new = normalize(new_path);
    let mut object = parse_object(source)?;
    let mut changed = false;
    if let Some(nodes) = object.get_mut("nodes").and_then(Value::as_array_mut) {
        for node in nodes {
            let Some(map) = node.as_object_mut() else {
                continue;
            };
            if map.get("type").and_then(Value::as_str) == Some("file")
                && map
                    .get("file")
                    .and_then(Value::as_str)
                    .is_some_and(|file| normalize(file) == old)
            {
                map.insert("file".into(), Value::String(new.clone()));
                changed = true;
            }
            if map.get("type").and_then(Value::as_str) == Some("group")
                && map
                    .get("background")
                    .and_then(Value::as_str)
                    .is_some_and(|background| normalize(background) == old)
            {
                map.insert("background".into(), Value::String(new.clone()));
                changed = true;
            }
        }
    }
    if !changed {
        return Ok(None);
    }
    finish(object, source.ends_with('\n')).map(Some)
}

fn normalize(path: &str) -> String {
    path.trim()
        .replace('\\', "/")
        .trim_start_matches('/')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::canvas::parse::{NodeKind, parse};

    const SOURCE: &str = r#"{
      "meta": {"keep": true},
      "nodes": [
        {"id":"a","type":"text","x":10,"y":20,"width":100,"height":50,"text":"A","custom":42},
        {"id":"b","type":"file","x":200,"y":20,"width":120,"height":80,"file":"Notes/Plan.md","extra":"keep"}
      ],
      "edges": [
        {"id":"e1","fromNode":"a","toNode":"b","customEdge":true}
      ]
    }"#;

    #[test]
    fn move_preserves_unknown_top_level_node_and_edge_fields() {
        let moved = move_node(SOURCE, "a", 30.0, -5.0).unwrap();
        let value: Value = serde_json::from_str(&moved).unwrap();
        assert_eq!(value["meta"]["keep"], true);
        assert_eq!(value["nodes"][0]["x"], 40.0);
        assert_eq!(value["nodes"][0]["y"], 15.0);
        assert_eq!(value["nodes"][0]["custom"], 42);
        assert_eq!(value["nodes"][1]["extra"], "keep");
        assert_eq!(value["edges"][0]["customEdge"], true);
        let parsed = parse(&moved).unwrap();
        assert!((parsed.nodes[0].x - 40.0).abs() < 1e-9);
    }

    #[test]
    fn add_and_delete_nodes_and_edges_round_trip_through_the_parser() {
        let (with_text, text_id) = add_text_node(SOURCE, 50.0, 80.0, "New", 160.0, 70.0).unwrap();
        assert_eq!(text_id, "n1");
        let (with_link, link_id) =
            add_link_node(&with_text, 50.0, 180.0, "https://example.com", 180.0, 60.0).unwrap();
        assert_eq!(link_id, "n2");
        let (with_edge, edge_id) = add_edge(&with_link, "a", "n2", Some("next")).unwrap();
        assert_eq!(edge_id, "e2");
        let parsed = parse(&with_edge).unwrap();
        assert!(parsed.nodes.iter().any(|node| node.id == "n2"
            && matches!(node.kind, NodeKind::Link { ref url } if url == "https://example.com")));
        assert!(
            parsed
                .edges
                .iter()
                .any(|edge| edge.id == "e2" && edge.label.as_deref() == Some("next"))
        );

        let without_edge = delete_edge(&with_edge, "e2").unwrap();
        assert!(
            !parse(&without_edge)
                .unwrap()
                .edges
                .iter()
                .any(|edge| edge.id == "e2")
        );
        let without_link = delete_node(&without_edge, "n2").unwrap();
        let final_canvas = parse(&without_link).unwrap();
        assert!(!final_canvas.nodes.iter().any(|node| node.id == "n2"));
        assert_eq!(final_canvas.nodes.len(), 3);
        assert_eq!(final_canvas.edges.len(), 1);
    }

    #[test]
    fn deleting_a_node_removes_incident_edges_and_unknown_fields_survive() {
        let updated = delete_node(SOURCE, "a").unwrap();
        let parsed = parse(&updated).unwrap();
        assert_eq!(parsed.nodes.len(), 1);
        assert!(parsed.edges.is_empty());
        let value: Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(value["meta"]["keep"], true);
        assert_eq!(value["nodes"][0]["extra"], "keep");
    }

    #[test]
    fn missing_ids_and_invalid_edits_report_clear_errors() {
        assert!(
            move_node(SOURCE, "missing", 1.0, 1.0)
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            delete_node(SOURCE, "missing")
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            delete_edge(SOURCE, "missing")
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            add_edge(SOURCE, "a", "missing", None)
                .unwrap_err()
                .contains("not found")
        );
        assert!(
            add_edge(SOURCE, "a", "a", None)
                .unwrap_err()
                .contains("different")
        );
        assert!(move_node("{ broken", "a", 1.0, 1.0).is_err());
    }

    #[test]
    fn renaming_a_note_updates_file_nodes_and_group_backgrounds_preserving_unknowns() {
        let source = r##"{
          "nodes": [
            {"id":"f","type":"file","x":0,"y":0,"width":100,"height":80,"file":"Notes/Old.md","extra":1},
            {"id":"g","type":"group","x":0,"y":0,"width":200,"height":100,"background":"Notes/Old.md"},
            {"id":"other","type":"file","x":0,"y":0,"width":100,"height":80,"file":"Notes/Keep.md"}
          ],
          "edges": []
        }"##;
        let updated = rename_file_links(source, "Notes\\Old.md", "Archive/New.md")
            .unwrap()
            .expect("links changed");
        let value: Value = serde_json::from_str(&updated).unwrap();
        assert_eq!(value["nodes"][0]["file"], "Archive/New.md");
        assert_eq!(value["nodes"][0]["extra"], 1);
        assert_eq!(value["nodes"][1]["background"], "Archive/New.md");
        assert_eq!(value["nodes"][2]["file"], "Notes/Keep.md");
        assert!(
            rename_file_links(&updated, "Missing.md", "X.md")
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn adding_a_file_node_keeps_optional_trailing_newline_behavior() {
        let (updated, id) = add_file_node(
            "{\"nodes\":[],\"edges\":[]}\n",
            0.0,
            0.0,
            "A.md",
            100.0,
            80.0,
        )
        .unwrap();
        assert_eq!(id, "n1");
        assert!(updated.ends_with('\n'));
        assert!(
            parse(&updated)
                .unwrap()
                .nodes
                .iter()
                .any(|node| node.id == "n1")
        );
        let (updated, _) =
            add_text_node("{\"nodes\":[],\"edges\":[]}", 0.0, 0.0, "x", 10.0, 10.0).unwrap();
        assert!(!updated.ends_with('\n'));
    }
}

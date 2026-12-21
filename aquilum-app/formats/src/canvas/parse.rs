//! JSON Canvas 1.0 parser with explicit validation messages.

use serde_json::Value;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct Canvas {
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Node {
    pub id: String,
    pub kind: NodeKind,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeKind {
    Text {
        text: String,
    },
    File {
        file: String,
    },
    Link {
        url: String,
    },
    Group {
        label: Option<String>,
        background: Option<String>,
        background_style: Option<String>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub id: String,
    pub from_node: String,
    pub from_side: Side,
    pub from_end: End,
    pub to_node: String,
    pub to_side: Side,
    pub to_end: End,
    pub color: Option<String>,
    pub label: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    None,
    Arrow,
}

pub fn parse(input: &str) -> Result<Canvas, String> {
    let value: Value = serde_json::from_str(input).map_err(|error| error.to_string())?;
    let object = value
        .as_object()
        .ok_or_else(|| "top-level value must be an object".to_owned())?;
    let mut nodes = Vec::new();
    let mut ids = HashSet::new();
    if let Some(raw_nodes) = object.get("nodes") {
        let list = raw_nodes
            .as_array()
            .ok_or_else(|| "`nodes` must be an array".to_owned())?;
        for (index, raw) in list.iter().enumerate() {
            let node = parse_node(raw, index)?;
            if !ids.insert(node.id.clone()) {
                return Err(format!("duplicate node id `{}`", node.id));
            }
            nodes.push(node);
        }
    }
    let mut edges = Vec::new();
    if let Some(raw_edges) = object.get("edges") {
        let list = raw_edges
            .as_array()
            .ok_or_else(|| "`edges` must be an array".to_owned())?;
        for (index, raw) in list.iter().enumerate() {
            let edge = parse_edge(raw, index)?;
            for id in [&edge.from_node, &edge.to_node] {
                if !ids.contains(id) {
                    return Err(format!(
                        "edge {} `{}` references unknown node `{id}`",
                        index + 1,
                        edge.id
                    ));
                }
            }
            edges.push(edge);
        }
    }
    Ok(Canvas { nodes, edges })
}

fn parse_node(raw: &Value, index: usize) -> Result<Node, String> {
    let object = raw
        .as_object()
        .ok_or_else(|| format!("node {} must be an object", index + 1))?;
    let id = string(object, "id")
        .filter(|id| !id.trim().is_empty())
        .ok_or_else(|| format!("node {} has no id", index + 1))?;
    let kind_name = string(object, "type").ok_or_else(|| format!("node `{id}` has no type"))?;
    let x = number(object, "x").ok_or_else(|| format!("node `{id}` has no numeric x"))?;
    let y = number(object, "y").ok_or_else(|| format!("node `{id}` has no numeric y"))?;
    let width =
        number(object, "width").ok_or_else(|| format!("node `{id}` has no numeric width"))?;
    let height =
        number(object, "height").ok_or_else(|| format!("node `{id}` has no numeric height"))?;
    if width <= 0.0 || height <= 0.0 || !width.is_finite() || !height.is_finite() {
        return Err(format!("node `{id}` must have a positive width and height"));
    }
    let kind = match kind_name.as_str() {
        "text" => NodeKind::Text {
            text: string(object, "text").unwrap_or_default(),
        },
        "file" => NodeKind::File {
            file: string(object, "file")
                .filter(|file| !file.trim().is_empty())
                .ok_or_else(|| format!("file node `{id}` has no file path"))?,
        },
        "link" => NodeKind::Link {
            url: string(object, "url")
                .filter(|url| !url.trim().is_empty())
                .ok_or_else(|| format!("link node `{id}` has no url"))?,
        },
        "group" => NodeKind::Group {
            label: string(object, "label"),
            background: string(object, "background"),
            background_style: string(object, "backgroundStyle"),
        },
        other => return Err(format!("node `{id}` has unknown type `{other}`")),
    };
    Ok(Node {
        id,
        kind,
        x,
        y,
        width,
        height,
        color: string(object, "color"),
    })
}

fn parse_edge(raw: &Value, index: usize) -> Result<Edge, String> {
    let object = raw
        .as_object()
        .ok_or_else(|| format!("edge {} must be an object", index + 1))?;
    let id = string(object, "id").unwrap_or_else(|| format!("edge-{}", index + 1));
    let from_node =
        string(object, "fromNode").ok_or_else(|| format!("edge `{id}` has no fromNode"))?;
    let to_node = string(object, "toNode").ok_or_else(|| format!("edge `{id}` has no toNode"))?;
    Ok(Edge {
        id,
        from_node,
        from_side: side(string(object, "fromSide").as_deref(), Side::Right),
        from_end: end(string(object, "fromEnd").as_deref(), End::None, "fromEnd")?,
        to_node,
        to_side: side(string(object, "toSide").as_deref(), Side::Left),
        to_end: end(string(object, "toEnd").as_deref(), End::Arrow, "toEnd")?,
        color: string(object, "color"),
        label: string(object, "label"),
    })
}

fn side(value: Option<&str>, default: Side) -> Side {
    match value {
        Some("top") => Side::Top,
        Some("right") => Side::Right,
        Some("bottom") => Side::Bottom,
        Some("left") => Side::Left,
        _ => default,
    }
}

fn end(value: Option<&str>, default: End, field: &str) -> Result<End, String> {
    match value {
        None => Ok(default),
        Some("none") => Ok(End::None),
        Some("arrow") => Ok(End::Arrow),
        Some(other) => Err(format!("unsupported `{field}` value `{other}`")),
    }
}

fn string(object: &serde_json::Map<String, Value>, key: &str) -> Option<String> {
    object.get(key).and_then(Value::as_str).map(str::to_owned)
}

fn number(object: &serde_json::Map<String, Value>, key: &str) -> Option<f64> {
    object.get(key).and_then(Value::as_f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"{
      "nodes": [
        {"id":"g","type":"group","x":-50,"y":-40,"width":600,"height":420,"label":"Ideas","color":"4"},
        {"id":"t","type":"text","x":0,"y":0,"width":200,"height":100,"text":"Hello canvas","color":"#e05a2b"},
        {"id":"f","type":"file","x":240,"y":0,"width":160,"height":120,"file":"Notes/Plan.md"},
        {"id":"l","type":"link","x":0,"y":160,"width":220,"height":80,"url":"https://example.com"}
      ],
      "edges": [
        {"id":"e1","fromNode":"t","fromSide":"right","toNode":"f","toSide":"left","label":"next","toEnd":"arrow"}
      ]
    }"##;

    #[test]
    fn json_canvas_1_nodes_and_edges_are_parsed() {
        let canvas = parse(SAMPLE).unwrap();
        assert_eq!(canvas.nodes.len(), 4);
        assert_eq!(canvas.edges.len(), 1);
        assert_eq!(
            canvas.nodes[0].kind,
            NodeKind::Group {
                label: Some("Ideas".into()),
                background: None,
                background_style: None
            }
        );
        assert_eq!(
            canvas.nodes[1].kind,
            NodeKind::Text {
                text: "Hello canvas".into()
            }
        );
        assert_eq!(canvas.nodes[1].color.as_deref(), Some("#e05a2b"));
        assert_eq!(
            canvas.nodes[2].kind,
            NodeKind::File {
                file: "Notes/Plan.md".into()
            }
        );
        assert_eq!(
            canvas.nodes[3].kind,
            NodeKind::Link {
                url: "https://example.com".into()
            }
        );
        assert_eq!(canvas.edges[0].from_node, "t");
        assert_eq!(canvas.edges[0].to_node, "f");
        assert_eq!(canvas.edges[0].from_side, Side::Right);
        assert_eq!(canvas.edges[0].to_side, Side::Left);
        assert_eq!(canvas.edges[0].to_end, End::Arrow);
        assert_eq!(canvas.edges[0].label.as_deref(), Some("next"));
    }

    #[test]
    fn empty_arrays_are_a_valid_empty_canvas() {
        let canvas = parse(r#"{"nodes":[],"edges":[]}"#).unwrap();
        assert!(canvas.nodes.is_empty() && canvas.edges.is_empty());
        let canvas = parse("{}").unwrap();
        assert!(canvas.nodes.is_empty());
    }

    #[test]
    fn broken_json_and_invalid_nodes_report_clear_errors() {
        assert!(parse("{ broken").unwrap_err().contains("line"));
        assert!(parse("[]").unwrap_err().contains("object"));
        assert!(
            parse(r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":0,"height":10}]}"#)
                .unwrap_err()
                .contains("positive width")
        );
        assert!(
            parse(r#"{"nodes":[{"id":"a","type":"file","x":0,"y":0,"width":10,"height":10}]}"#)
                .unwrap_err()
                .contains("file path")
        );
        assert!(
            parse(r#"{"nodes":[{"id":"a","type":"link","x":0,"y":0,"width":10,"height":10}]}"#)
                .unwrap_err()
                .contains("url")
        );
        assert!(
            parse(r#"{"nodes":[{"id":"a","type":"mystery","x":0,"y":0,"width":10,"height":10}]}"#)
                .unwrap_err()
                .contains("unknown type")
        );
        assert!(parse(r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10}],"edges":[{"id":"e","fromNode":"a","toNode":"missing"}]}"#)
            .unwrap_err()
            .contains("unknown node"));
        assert!(parse(r#"{"nodes":[{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10},{"id":"a","type":"text","x":0,"y":0,"width":10,"height":10}]}"#)
            .unwrap_err()
            .contains("duplicate"));
    }
}

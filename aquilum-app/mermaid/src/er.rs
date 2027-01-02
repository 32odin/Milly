//! Entity Relationship diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, Edge, EdgeStyle, End, Node, Scene, Shape, SourceMap};

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].to_owned()
    } else {
        text.to_owned()
    }
}

fn split_quoted(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        match ch {
            '\'' | '"' if quote == Some(ch) => {
                quote = None;
                current.push(ch);
            }
            '\'' | '"' if quote.is_none() => {
                quote = Some(ch);
                current.push(ch);
            }
            ch if ch.is_whitespace() && quote.is_none() => {
                if !current.is_empty() {
                    tokens.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(ch),
        }
    }
    if !current.is_empty() {
        tokens.push(current);
    }
    tokens
}

fn entity_token(text: &str) -> (String, String) {
    let text = text.trim();
    if let Some(open) = text.find('[')
        && let Some(close) = text.rfind(']')
        && close > open
    {
        let id = unquote(text[..open].trim());
        let label = unquote(&text[open + 1..close]);
        return (id.clone(), if label.is_empty() { id } else { label });
    }
    let id = unquote(text);
    (id.clone(), id)
}

fn ensure_entity(
    nodes: &mut Vec<Node>,
    ids: &mut BTreeMap<String, usize>,
    raw: &str,
    line: usize,
    explicit: bool,
    map: &mut SourceMap,
) -> String {
    let (id, label) = entity_token(raw);
    if id.is_empty() {
        return id;
    }
    if !ids.contains_key(&id) {
        let mut metadata = BTreeMap::new();
        metadata.insert("er_kind".to_owned(), "entity".to_owned());
        metadata.insert("er_name".to_owned(), label);
        metadata.insert("er_rows".to_owned(), String::new());
        let index = nodes.len();
        nodes.push(Node {
            id: id.clone(),
            label: id.clone(),
            shape: Shape::Rectangle,
            classes: Vec::new(),
            metadata,
        });
        ids.insert(id.clone(), index);
        map.nodes.entry(id.clone()).or_insert(line);
    } else if explicit {
        map.nodes.insert(id.clone(), line);
    } else {
        map.nodes.entry(id.clone()).or_insert(line);
    }
    id
}

fn append_attribute(node: &mut Node, line: &str) {
    let tokens = split_quoted(line.trim());
    if tokens.is_empty() {
        return;
    }
    let mut comment = None;
    let mut tokens = tokens;
    if tokens.len() > 2
        && let Some(last) = tokens.last()
        && last.len() >= 2
        && ((last.starts_with('"') && last.ends_with('"'))
            || (last.starts_with('\'') && last.ends_with('\'')))
    {
        let last = tokens.pop().unwrap_or_default();
        comment = Some(unquote(&last));
    }
    let (kind, attr) = if tokens.len() >= 2 {
        let kind = unquote(&tokens[0]);
        let mut attr = unquote(&tokens[1]);
        if tokens.len() > 2 {
            let keys: Vec<String> = tokens[2..].iter().map(|key| unquote(key)).collect();
            if !keys.is_empty() {
                attr.push(' ');
                attr.push_str(&keys.join(" "));
            }
        }
        (kind, attr)
    } else {
        (String::new(), unquote(&tokens[0]))
    };
    let mut display = attr;
    if let Some(comment) = comment {
        if !display.is_empty() {
            display.push(' ');
        }
        display.push_str(&comment);
    }
    let current = node.metadata.get("er_rows").cloned().unwrap_or_default();
    let row = format!("{kind}\t{display}");
    let next = if current.is_empty() {
        row
    } else {
        format!("{current}\n{row}")
    };
    node.metadata.insert("er_rows".to_owned(), next);
}

fn split_cardinality_left(text: &str) -> (String, String) {
    let text = text.trim_end();
    let cut = text
        .char_indices()
        .rev()
        .take_while(|(_, ch)| matches!(ch, '|' | 'o' | '}' | '{'))
        .map(|(index, _)| index)
        .last()
        .unwrap_or(text.len());
    (text[..cut].trim().to_owned(), text[cut..].trim().to_owned())
}

fn split_cardinality_right(text: &str) -> (String, String) {
    let text = text.trim_start();
    let cut = text
        .char_indices()
        .take_while(|(_, ch)| matches!(ch, '|' | 'o' | '}' | '{'))
        .map(|(index, ch)| index + ch.len_utf8())
        .last()
        .unwrap_or(0);
    (text[..cut].trim().to_owned(), text[cut..].trim().to_owned())
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0usize;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &lines[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                let key = key.trim();
                let value = unquote(value.trim());
                if !key.is_empty() && !value.is_empty() && key != "config" {
                    metadata.insert(key.to_owned(), value);
                }
            }
        }
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let keyword = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(keyword.as_str(), "erdiagram" | "erdiagram-v2") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut direction = Direction::TopDown;
    let mut directives = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut current_entity: Option<usize> = None;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            if trimmed.starts_with("%%{") {
                directives.push(trimmed.to_owned());
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("title ")
            .or_else(|| trimmed.strip_prefix("title\t"))
        {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("direction ")
            .or_else(|| trimmed.strip_prefix("direction\t"))
        {
            direction = match rest.trim().to_ascii_uppercase().as_str() {
                "LR" => Direction::LeftRight,
                "RL" => Direction::RightLeft,
                "BT" => Direction::BottomTop,
                _ => Direction::TopDown,
            };
            continue;
        }
        if let Some(index) = current_entity {
            if trimmed.starts_with('}') {
                current_entity = None;
            } else {
                append_attribute(&mut nodes[index], trimmed);
                map.extra_nodes
                    .entry(nodes[index].id.clone())
                    .or_default()
                    .push(line_no);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_suffix('{') {
            let id = ensure_entity(&mut nodes, &mut ids, rest.trim(), line_no, true, map);
            if let Some(&index) = ids.get(&id) {
                current_entity = Some(index);
            }
            continue;
        }
        let (core_at, style) = match (trimmed.find("--"), trimmed.find("..")) {
            (Some(a), Some(b)) if a <= b => (a, EdgeStyle::Solid),
            (Some(_), Some(b)) => (b, EdgeStyle::Dotted),
            (Some(a), None) => (a, EdgeStyle::Solid),
            (None, Some(b)) => (b, EdgeStyle::Dotted),
            (None, None) => continue,
        };
        let (body_part, label) =
            trimmed
                .split_once(':')
                .map_or((trimmed, None), |(body, label)| {
                    (
                        body,
                        Some(unquote(label.trim())).filter(|label| !label.is_empty()),
                    )
                });
        let body_part = body_part.trim();
        let Some(core_in_body) = body_part
            .get(core_at..core_at + 2)
            .filter(|token| *token == "--" || *token == "..")
            .map(|_| core_at)
        else {
            continue;
        };
        let _ = core_in_body;
        let left = &body_part[..core_at];
        let right = &body_part[core_at + 2..];
        let (left_entity, from_card) = split_cardinality_left(left);
        if left_entity.is_empty() {
            continue;
        }
        let (to_card, right_entity) = split_cardinality_right(right);
        if right_entity.is_empty() {
            continue;
        }
        let from = ensure_entity(&mut nodes, &mut ids, &left_entity, line_no, false, map);
        let to = ensure_entity(&mut nodes, &mut ids, &right_entity, line_no, false, map);
        if from.is_empty() || to.is_empty() {
            continue;
        }
        let mut edge_metadata = BTreeMap::new();
        edge_metadata.insert("er_from".to_owned(), from_card);
        edge_metadata.insert("er_to".to_owned(), to_card);
        edges.push(Edge {
            from,
            to,
            label,
            style,
            start: End::None,
            end: End::None,
            metadata: edge_metadata,
        });
        map.edges.push(line_no);
    }
    for (index, node) in nodes.iter_mut().enumerate() {
        node.metadata
            .insert("er_hue".to_owned(), (index % 6).to_string());
    }
    Some(Scene {
        family: "er".to_owned(),
        direction,
        title,
        metadata,
        directives,
        nodes,
        edges,
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    })
}

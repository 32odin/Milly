//! State diagram parser for the neutral Next scene (shared graph layout).

use std::collections::{BTreeMap, HashSet};

use crate::{Direction, Edge, EdgeStyle, End, Group, Node, Scene, Shape, SourceMap, color_hue};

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

fn composite_id(line: &str) -> Option<String> {
    let rest = line.strip_prefix("state ")?.trim();
    let rest = rest.strip_suffix('{')?.trim();
    let id = rest.rsplit_once(" as ").map_or(rest, |(_, id)| id.trim());
    let id = unquote(id);
    (!id.is_empty()).then_some(id)
}

fn ensure_state(
    nodes: &mut Vec<Node>,
    ids: &mut BTreeMap<String, usize>,
    id: &str,
    groups: &mut [Group],
    stack: &[usize],
) -> usize {
    let index = if let Some(&index) = ids.get(id) {
        index
    } else {
        let mut metadata = BTreeMap::new();
        metadata.insert("st_kind".to_owned(), "state".to_owned());
        let index = nodes.len();
        nodes.push(Node {
            id: id.to_owned(),
            label: id.to_owned(),
            shape: Shape::RoundRect,
            classes: Vec::new(),
            metadata,
        });
        ids.insert(id.to_owned(), index);
        index
    };
    for &group in stack {
        if !groups[group].members.iter().any(|member| member == id) {
            groups[group].members.push(id.to_owned());
        }
    }
    index
}

fn style_decl(body: &str) -> (Option<usize>, Option<usize>) {
    let (mut fill, mut stroke) = (None, None);
    for part in body.split([',', ';']) {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "color" if fill.is_none() => fill = color_hue(value),
            "stroke" => stroke = color_hue(value),
            _ => {}
        }
    }
    (fill, stroke)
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
    if !matches!(keyword.as_str(), "statediagram" | "statediagram-v2") {
        return None;
    }
    let composite_ids: HashSet<String> = body[header_index + 1..]
        .iter()
        .filter_map(|line| composite_id(line.trim()))
        .collect();
    let mut title = metadata.get("title").cloned();
    let mut direction = Direction::TopDown;
    let mut directives = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut groups: Vec<Group> = Vec::new();
    let mut stack: Vec<usize> = Vec::new();
    let mut class_defs: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut direct_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    let mut note_count = 0usize;
    let ensure = |id: &str,
                  nodes: &mut Vec<Node>,
                  ids: &mut BTreeMap<String, usize>,
                  groups: &mut [Group],
                  stack: &[usize]|
     -> usize {
        if composite_ids.contains(id) || groups.iter().any(|group| group.id == id) {
            return usize::MAX;
        }
        ensure_state(nodes, ids, id, groups, stack)
    };
    let mut index = header_index + 1;
    while index < body.len() {
        let line_no = start + index;
        let trimmed = body[index].trim();
        index += 1;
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
        if trimmed == "}" {
            if let Some(group) = stack.pop() {
                map.groups
                    .entry(groups[group].id.clone())
                    .or_default()
                    .push(line_no);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default();
            if !name.is_empty() {
                class_defs.insert(name.to_owned(), style_decl(body));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("class ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let id = unquote(parts.next().unwrap_or_default().trim());
            let classes: Vec<String> = parts
                .next()
                .unwrap_or_default()
                .split(|ch: char| ch == ',' || ch.is_whitespace())
                .filter(|class| !class.is_empty())
                .map(str::to_owned)
                .collect();
            if !id.is_empty() && !classes.is_empty() {
                class_assignments.push((vec![id], classes));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("style ") {
            let rest = rest.trim();
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let id = unquote(&rest[..end]);
            if !id.is_empty() {
                direct_styles.insert(id, style_decl(rest[end..].trim()));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("state ") {
            let rest = rest.trim();
            if let Some(id) = composite_id(trimmed) {
                let raw = rest.strip_suffix('{').unwrap_or(rest).trim();
                let label = raw
                    .rsplit_once(" as ")
                    .map_or_else(|| unquote(raw), |(desc, _)| unquote(desc.trim()));
                groups.push(Group {
                    id: id.clone(),
                    label,
                    parent: stack.last().map(|&group| groups[group].id.clone()),
                    members: Vec::new(),
                    metadata: BTreeMap::new(),
                });
                map.groups.entry(id).or_default().push(line_no);
                stack.push(groups.len() - 1);
                continue;
            }
            if let Some(open) = rest.find("<<") {
                let id = unquote(rest[..open].trim());
                let kind = rest[open + 2..]
                    .trim_end_matches(">>")
                    .trim_end_matches('>')
                    .trim()
                    .to_ascii_lowercase();
                if !id.is_empty() {
                    let index = ensure(&id, &mut nodes, &mut ids, &mut groups, &stack);
                    if index != usize::MAX {
                        nodes[index].metadata.insert("st_kind".to_owned(), kind);
                        map.nodes.insert(id, line_no);
                    }
                }
                continue;
            }
            if let Some((desc, id)) = rest.rsplit_once(" as ") {
                let id = unquote(id.trim());
                if !id.is_empty() {
                    let index = ensure(&id, &mut nodes, &mut ids, &mut groups, &stack);
                    if index != usize::MAX {
                        nodes[index].label = unquote(desc.trim());
                        map.nodes.insert(id, line_no);
                    }
                }
                continue;
            }
            if let Some((id, desc)) = rest.split_once(':') {
                let id = unquote(id.trim());
                if !id.is_empty() {
                    let index = ensure(&id, &mut nodes, &mut ids, &mut groups, &stack);
                    if index != usize::MAX {
                        nodes[index].label = unquote(desc.trim());
                        map.nodes.insert(id, line_no);
                    }
                }
                continue;
            }
            let id = unquote(rest);
            let index = ensure(&id, &mut nodes, &mut ids, &mut groups, &stack);
            if index != usize::MAX {
                map.nodes.insert(id, line_no);
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("note ")
            .or_else(|| trimmed.strip_prefix("note\t"))
        {
            let rest = rest.trim();
            let (side, rest) = if let Some(rest) = rest.strip_prefix("right of ") {
                ("right", rest)
            } else if let Some(rest) = rest.strip_prefix("left of ") {
                ("left", rest)
            } else if let Some(rest) = rest.strip_prefix("over ") {
                ("right", rest)
            } else {
                continue;
            };
            let (anchor, text) = if let Some((anchor, text)) = rest.split_once(':') {
                (unquote(anchor.trim()), unquote(text.trim()))
            } else {
                let anchor = unquote(rest);
                let mut collected = Vec::new();
                while index < body.len() {
                    let line = body[index].trim();
                    index += 1;
                    if line == "end note" {
                        break;
                    }
                    if !line.is_empty() {
                        collected.push(line.to_owned());
                    }
                }
                (anchor, collected.join(" "))
            };
            if text.is_empty() {
                continue;
            }
            let anchor_index = ensure(&anchor, &mut nodes, &mut ids, &mut groups, &stack);
            if anchor_index != usize::MAX {
                map.nodes
                    .entry(nodes[anchor_index].id.clone())
                    .or_insert(line_no);
            }
            let note_id = format!("__note_{note_count}");
            note_count += 1;
            let mut note_metadata = BTreeMap::new();
            note_metadata.insert("st_kind".to_owned(), "note".to_owned());
            let note_index = nodes.len();
            nodes.push(Node {
                id: note_id.clone(),
                label: text,
                shape: Shape::Rectangle,
                classes: Vec::new(),
                metadata: note_metadata,
            });
            ids.insert(note_id.clone(), note_index);
            map.nodes.insert(note_id.clone(), line_no);
            for &group in &stack {
                if !groups[group]
                    .members
                    .iter()
                    .any(|member| member == &note_id)
                {
                    groups[group].members.push(note_id.clone());
                }
            }
            let anchor_id = if anchor_index == usize::MAX {
                anchor
            } else {
                nodes[anchor_index].id.clone()
            };
            edges.push(if side == "left" {
                Edge {
                    from: note_id,
                    to: anchor_id,
                    label: None,
                    style: EdgeStyle::Invisible,
                    start: End::None,
                    end: End::None,
                    metadata: BTreeMap::new(),
                }
            } else {
                Edge {
                    from: anchor_id,
                    to: note_id,
                    label: None,
                    style: EdgeStyle::Invisible,
                    start: End::None,
                    end: End::None,
                    metadata: BTreeMap::new(),
                }
            });
            map.edges.push(line_no);
            continue;
        }
        let Some((left, right)) = trimmed.split_once("-->") else {
            continue;
        };
        let left = left.trim();
        let (right, label) =
            right
                .split_once(':')
                .map_or((right.trim(), None), |(target, label)| {
                    (
                        target.trim(),
                        Some(unquote(label.trim())).filter(|label| !label.is_empty()),
                    )
                });
        let scope = stack.last().copied();
        let mut endpoint = |raw: &str, is_source: bool| -> Option<String> {
            if raw.trim() == "[*]" {
                let scope_key = scope.map_or_else(|| "root".to_owned(), |group| group.to_string());
                let id = format!(
                    "{}_{scope_key}",
                    if is_source { "__start" } else { "__end" }
                );
                if let Some(&index) = ids.get(&id) {
                    for &group in &stack {
                        if !groups[group].members.iter().any(|member| member == &id) {
                            groups[group].members.push(id.clone());
                        }
                    }
                    let _ = index;
                } else {
                    let kind = if is_source { "start" } else { "end" };
                    let mut node_metadata = BTreeMap::new();
                    node_metadata.insert("st_kind".to_owned(), kind.to_owned());
                    let index = nodes.len();
                    nodes.push(Node {
                        id: id.clone(),
                        label: String::new(),
                        shape: Shape::Circle,
                        classes: Vec::new(),
                        metadata: node_metadata,
                    });
                    ids.insert(id.clone(), index);
                    for &group in &stack {
                        if !groups[group].members.iter().any(|member| member == &id) {
                            groups[group].members.push(id.clone());
                        }
                    }
                }
                return Some(id);
            }
            let id = unquote(raw.trim());
            if id.is_empty() {
                return None;
            }
            ensure(&id, &mut nodes, &mut ids, &mut groups, &stack);
            Some(id)
        };
        let Some(from) = endpoint(left, true) else {
            continue;
        };
        let Some(to) = endpoint(right, false) else {
            continue;
        };
        map.nodes.entry(from.clone()).or_insert(line_no);
        map.nodes.entry(to.clone()).or_insert(line_no);
        edges.push(Edge {
            from,
            to,
            label,
            style: EdgeStyle::Solid,
            start: End::None,
            end: End::Arrow,
            metadata: BTreeMap::new(),
        });
        map.edges.push(line_no);
    }
    let mut styles: BTreeMap<String, (Option<usize>, Option<usize>)> = direct_styles;
    for (ids_list, classes) in &class_assignments {
        for id in ids_list {
            for class in classes {
                if let Some(&(fill, stroke)) = class_defs.get(class) {
                    let entry = styles.entry(id.clone()).or_default();
                    if fill.is_some() {
                        entry.0 = fill;
                    }
                    if stroke.is_some() {
                        entry.1 = stroke;
                    }
                }
            }
        }
    }
    for (index, node) in nodes.iter_mut().enumerate() {
        let kind = node
            .metadata
            .get("st_kind")
            .map(String::as_str)
            .unwrap_or("state");
        let hue = styles
            .get(&node.id)
            .and_then(|style| style.0)
            .or_else(|| class_defs.get("default").and_then(|style| style.0))
            .unwrap_or(if matches!(kind, "start" | "end") {
                0
            } else {
                index % 6
            });
        node.metadata.insert("st_hue".to_owned(), hue.to_string());
        if let Some(stroke) = styles.get(&node.id).and_then(|style| style.1) {
            node.metadata
                .insert("st_stroke_hue".to_owned(), stroke.to_string());
        }
    }
    Some(Scene {
        family: "state".to_owned(),
        direction,
        title,
        metadata,
        directives,
        nodes,
        edges,
        groups,
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    })
}

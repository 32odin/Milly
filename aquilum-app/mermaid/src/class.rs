//! Class diagram parser for the neutral Next scene (shared graph layout).

use std::collections::BTreeMap;

use crate::{Direction, Edge, EdgeStyle, End, Node, Scene, Shape, SourceMap, color_hue};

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

fn display_name(raw: &str) -> String {
    let raw = raw.trim();
    let mut out = String::new();
    let mut open = true;
    for ch in raw.chars() {
        if ch == '~' {
            out.push(if open { '<' } else { '>' });
            open = !open;
        } else {
            out.push(ch);
        }
    }
    out
}

fn base_id(name: &str) -> String {
    unquote(name.trim().split('~').next().unwrap_or(name))
}

fn ensure_node(
    nodes: &mut Vec<Node>,
    ids: &mut BTreeMap<String, usize>,
    raw: &str,
    line: usize,
    explicit: bool,
    map: &mut SourceMap,
) -> usize {
    let id = base_id(raw);
    if let Some(&index) = ids.get(&id) {
        if explicit {
            map.nodes.insert(id, line);
        } else {
            map.nodes.entry(id).or_insert(line);
        }
        return index;
    }
    let label = display_name(raw.trim());
    let mut metadata = BTreeMap::new();
    metadata.insert("cls_kind".to_owned(), "class".to_owned());
    metadata.insert("cls_name".to_owned(), label);
    let index = nodes.len();
    nodes.push(Node {
        id: id.clone(),
        label: id.clone(),
        shape: Shape::Rectangle,
        classes: Vec::new(),
        metadata,
    });
    ids.insert(id.clone(), index);
    map.nodes.entry(id).or_insert(line);
    index
}

fn push_member(node: &mut Node, line: &str) {
    let line = line.trim();
    if line.is_empty() || line == "---" {
        return;
    }
    if line.starts_with("<<") && line.ends_with(">>") {
        let stereo = line.trim_matches(['<', '>']).trim().to_owned();
        node.metadata.insert("cls_stereotype".to_owned(), stereo);
        return;
    }
    let key = if line.contains('(') {
        "cls_methods"
    } else {
        "cls_attrs"
    };
    let current = node.metadata.remove(key).unwrap_or_default();
    let next = if current.is_empty() {
        line.to_owned()
    } else {
        format!("{current}\n{line}")
    };
    node.metadata.insert(key.to_owned(), next);
}

fn style_hue(body: &str) -> (Option<usize>, Option<usize>) {
    let mut fill = None;
    let mut stroke = None;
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

fn strip_trailing_multiplicity(text: &str) -> (String, Option<String>) {
    let text = text.trim();
    if text.ends_with('"')
        && let Some(at) = text[..text.len() - 1].rfind('"')
    {
        return (
            text[..at].trim().to_owned(),
            Some(text[at + 1..text.len() - 1].trim().to_owned()),
        );
    }
    (text.to_owned(), None)
}

fn strip_leading_multiplicity(text: &str) -> (Option<String>, String) {
    let text = text.trim();
    if let Some(rest) = text.strip_prefix('"')
        && let Some(at) = rest.find('"')
    {
        return (
            Some(rest[..at].trim().to_owned()),
            rest[at + 1..].trim().to_owned(),
        );
    }
    (None, text.to_owned())
}

fn left_marker(left: &str) -> (String, End) {
    let text = left.trim_end();
    if let Some(rest) = text.strip_suffix("<|") {
        return (rest.trim_end().to_owned(), End::Triangle);
    }
    if let Some(rest) = text.strip_suffix('*') {
        return (rest.trim_end().to_owned(), End::Diamond);
    }
    if let Some(rest) = text.strip_suffix('o')
        && (rest.ends_with(char::is_whitespace) || rest.is_empty())
    {
        return (rest.trim_end().to_owned(), End::Circle);
    }
    if let Some(rest) = text.strip_suffix('<') {
        return (rest.trim_end().to_owned(), End::Arrow);
    }
    (text.to_owned(), End::None)
}

fn right_marker(right: &str) -> (End, String) {
    let text = right.trim_start();
    if let Some(rest) = text.strip_prefix("|>") {
        return (End::Triangle, rest.trim_start().to_owned());
    }
    if let Some(rest) = text.strip_prefix('*') {
        return (End::Diamond, rest.trim_start().to_owned());
    }
    if let Some(rest) = text.strip_prefix('o')
        && (rest.starts_with(char::is_whitespace) || rest.starts_with('"') || rest.is_empty())
    {
        return (End::Circle, rest.trim_start().to_owned());
    }
    if let Some(rest) = text.strip_prefix('>') {
        return (End::Arrow, rest.trim_start().to_owned());
    }
    (End::None, text.to_owned())
}

struct ParsedRelation {
    from: String,
    to: String,
    label: Option<String>,
    start: End,
    end: End,
    style: EdgeStyle,
}

fn parse_relation(line: &str) -> Option<ParsedRelation> {
    let (body, label) = line.split_once(':').map_or((line, None), |(body, label)| {
        (
            body,
            Some(unquote(label.trim())).filter(|label| !label.is_empty()),
        )
    });
    let body = body.trim();
    let solid = body.find("--");
    let dotted = body.find("..");
    let (at, style) = match (solid, dotted) {
        (Some(a), Some(b)) if a <= b => (a, EdgeStyle::Solid),
        (Some(_), Some(b)) => (b, EdgeStyle::Dotted),
        (Some(a), None) => (a, EdgeStyle::Solid),
        (None, Some(b)) => (b, EdgeStyle::Dotted),
        (None, None) => return None,
    };
    let left = body[..at].trim_end();
    let right = body[at + 2..].trim_start();
    let (left, start) = left_marker(left);
    let (end, right) = right_marker(right);
    let (left, from_mult) = strip_trailing_multiplicity(&left);
    let (to_mult, right) = strip_leading_multiplicity(&right);
    let from = base_id(&left);
    let to = base_id(&right);
    if from.is_empty() || to.is_empty() {
        return None;
    }
    let label = match (label, from_mult, to_mult) {
        (label, None, None) => label,
        (label, from_mult, to_mult) => {
            let multiplicity = format!(
                "{}..{}",
                from_mult.unwrap_or_default(),
                to_mult.unwrap_or_default()
            );
            Some(match label {
                Some(label) if !label.is_empty() => format!("{multiplicity} {label}"),
                _ => multiplicity,
            })
        }
    };
    Some(ParsedRelation {
        from,
        to,
        label,
        start,
        end,
        style,
    })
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
    if !matches!(keyword.as_str(), "classdiagram" | "classdiagram-v2") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut direction = Direction::TopDown;
    let mut nodes: Vec<Node> = Vec::new();
    let mut ids: BTreeMap<String, usize> = BTreeMap::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut class_defs: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    let mut direct_styles: BTreeMap<String, (Option<usize>, Option<usize>)> = BTreeMap::new();
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut current_class: Option<usize> = None;
    let mut directives = Vec::new();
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
        if let Some(index) = current_class {
            if trimmed.starts_with('}') {
                current_class = None;
            } else {
                push_member(&mut nodes[index], trimmed);
                map.extra_nodes
                    .entry(nodes[index].id.clone())
                    .or_default()
                    .push(line_no);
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
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default();
            if !name.is_empty() {
                class_defs.insert(name.to_owned(), style_hue(body));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("cssClass ") {
            let rest = rest.trim();
            if let Some((names, class)) = rest.rsplit_once(char::is_whitespace) {
                let names: Vec<String> = names
                    .split(',')
                    .map(|name| unquote(name.trim()))
                    .filter(|name| !name.is_empty())
                    .collect();
                let classes: Vec<String> = class
                    .split_whitespace()
                    .filter(|name| !name.is_empty())
                    .map(str::to_owned)
                    .collect();
                if !names.is_empty() && !classes.is_empty() {
                    class_assignments.push((names, classes));
                }
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("style ") {
            let rest = rest.trim();
            let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let id = base_id(&rest[..end]);
            if !id.is_empty() {
                direct_styles.insert(id, style_hue(rest[end..].trim()));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("class ") {
            let rest = rest.trim();
            let open = rest.ends_with('{');
            let name_part = rest
                .trim_end_matches('{')
                .trim()
                .split("::: ")
                .next()
                .unwrap_or(rest)
                .trim();
            let index = ensure_node(&mut nodes, &mut ids, name_part, line_no, true, map);
            if open {
                current_class = Some(index);
            }
            continue;
        }
        if trimmed.starts_with("<<") {
            if let Some((stereo, class_name)) = trimmed.split_once(">>") {
                let class_name = class_name.trim();
                if !class_name.is_empty() {
                    let index = ensure_node(&mut nodes, &mut ids, class_name, line_no, false, map);
                    nodes[index].metadata.insert(
                        "cls_stereotype".to_owned(),
                        stereo.trim_start_matches('<').trim().to_owned(),
                    );
                }
            }
            continue;
        }
        if let Some((class_name, member)) = trimmed.split_once(':')
            && !class_name.contains('-')
            && !class_name.contains('.')
            && !class_name.contains('>')
            && !class_name.contains('<')
        {
            let index = ensure_node(&mut nodes, &mut ids, class_name.trim(), line_no, false, map);
            push_member(&mut nodes[index], member.trim());
            map.extra_nodes
                .entry(nodes[index].id.clone())
                .or_default()
                .push(line_no);
            continue;
        }
        if let Some(relation) = parse_relation(trimmed) {
            let from = ensure_node(&mut nodes, &mut ids, &relation.from, line_no, false, map);
            let to = ensure_node(&mut nodes, &mut ids, &relation.to, line_no, false, map);
            let _ = (from, to);
            edges.push(Edge {
                from: relation.from,
                to: relation.to,
                label: relation.label,
                style: relation.style,
                start: relation.start,
                end: relation.end,
                metadata: std::collections::BTreeMap::new(),
            });
            map.edges.push(line_no);
        }
    }
    for (names, classes) in &class_assignments {
        for name in names {
            let id = base_id(name);
            for class in classes {
                if let Some(&(fill, stroke)) = class_defs.get(class) {
                    let entry = direct_styles.entry(id.clone()).or_default();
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
        let fill = direct_styles
            .get(&node.id)
            .and_then(|style| style.0)
            .unwrap_or(index % 6);
        node.metadata.insert("cls_hue".to_owned(), fill.to_string());
        if let Some(stroke) = direct_styles.get(&node.id).and_then(|style| style.1) {
            node.metadata
                .insert("cls_stroke_hue".to_owned(), stroke.to_string());
        }
    }
    Some(Scene {
        family: "class".to_owned(),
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

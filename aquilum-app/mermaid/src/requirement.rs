//! Requirement diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, Edge, EdgeStyle, End, Node, Scene, Shape, SourceMap, color_hue};

const KINDS: [&str; 7] = [
    "requirement",
    "functionalRequirement",
    "interfaceRequirement",
    "performanceRequirement",
    "physicalRequirement",
    "designConstraint",
    "element",
];

#[derive(Default, Clone, Copy)]
struct RequirementStyle {
    hue: Option<usize>,
    stroke_hue: Option<usize>,
}

struct Block {
    kind: String,
    name: String,
    classes: Vec<String>,
    fields: BTreeMap<String, String>,
    line: usize,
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
    let mut start = 0;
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
    let header = body[header_index].trim();
    let keyword = header.split_whitespace().next()?.to_ascii_lowercase();
    if keyword != "requirementdiagram" {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut direction = Direction::TopDown;
    let mut directives = Vec::new();
    let mut nodes: Vec<Node> = Vec::new();
    let mut edges: Vec<Edge> = Vec::new();
    let mut class_defs: BTreeMap<String, RequirementStyle> = BTreeMap::new();
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
    let mut direct_styles: BTreeMap<String, RequirementStyle> = BTreeMap::new();
    let mut block: Option<Block> = None;
    let mut in_accessibility_block = false;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if trimmed.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if trimmed.starts_with("%%{") {
            directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if let Some(active) = block.as_mut() {
            let owner = active.name.clone();
            if let Some(rest) = trimmed.strip_prefix('}') {
                let finished = block.take().unwrap();
                finish_block(&finished, &mut nodes, map);
                let rest = rest.trim();
                if !rest.is_empty() {
                    apply_inline_classes(rest, &mut nodes);
                }
                continue;
            }
            if let Some((key, value)) = trimmed.split_once(':') {
                active
                    .fields
                    .insert(key.trim().to_ascii_lowercase(), unquote(value.trim()));
            } else if trimmed.ends_with('}') {
                if let Some((key, value)) = trimmed.trim_end_matches('}').split_once(':') {
                    active
                        .fields
                        .insert(key.trim().to_ascii_lowercase(), unquote(value.trim()));
                }
                let finished = block.take().unwrap();
                finish_block(&finished, &mut nodes, map);
            }
            if trimmed.contains(':') {
                map.extra_nodes.entry(owner).or_default().push(line_no);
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
        if trimmed == "accDescr"
            || trimmed.starts_with("accDescr ")
            || trimmed.starts_with("accDescr{")
        {
            if trimmed.contains('{') && !trimmed.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("title ") {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("direction ") {
            if let Some(parsed) = parse_direction(rest.trim()) {
                direction = parsed;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default().trim_end_matches(';');
            if !name.is_empty() {
                class_defs.insert(name.to_owned(), parse_style_declarations(body));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("class ") {
            let rest = rest.trim();
            let Some((names, classes)) = rest.rsplit_once(char::is_whitespace) else {
                continue;
            };
            let ids: Vec<String> = names
                .split(',')
                .map(|id| unquote(id.trim()))
                .filter(|id| !id.is_empty())
                .collect();
            let classes: Vec<String> = classes
                .split(|ch: char| ch == ',' || ch.is_whitespace())
                .map(str::trim)
                .filter(|class| !class.is_empty())
                .map(str::to_owned)
                .collect();
            if !ids.is_empty() && !classes.is_empty() {
                class_assignments.push((ids, classes));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("style ") {
            let rest = rest.trim();
            let name_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
            let name = unquote(&rest[..name_end]);
            if !name.is_empty() {
                direct_styles.insert(name, parse_style_declarations(rest[name_end..].trim()));
            }
            continue;
        }
        if !trimmed.contains(char::is_whitespace) && trimmed.contains(":::") {
            apply_inline_classes(trimmed, &mut nodes);
            continue;
        }
        let first_word = trimmed.split_whitespace().next().unwrap_or_default();
        if KINDS.contains(&first_word) {
            let rest = trimmed[first_word.len()..].trim();
            if let Some(open) = rest.find('{') {
                let header = rest[..open].trim();
                let (name, classes) = split_inline(header);
                if !name.is_empty() {
                    block = Some(Block {
                        kind: first_word.to_owned(),
                        name,
                        classes,
                        fields: BTreeMap::new(),
                        line: line_no,
                    });
                }
                continue;
            }
        }
        if let Some((from, kind, to)) = parse_relation(trimmed) {
            ensure_named(&mut nodes, &from, line_no, map);
            ensure_named(&mut nodes, &to, line_no, map);
            edges.push(Edge {
                from,
                to,
                label: Some(format!("<{kind}>")),
                style: EdgeStyle::Solid,
                start: End::None,
                end: End::Arrow,
                metadata: std::collections::BTreeMap::new(),
            });
            map.edges.push(line_no);
        }
    }
    if let Some(active) = block.take() {
        finish_block(&active, &mut nodes, map);
    }
    for (ids, classes) in class_assignments {
        for node in nodes.iter_mut().filter(|node| ids.contains(&node.id)) {
            for class in &classes {
                if !node.classes.contains(class) {
                    node.classes.push(class.clone());
                }
            }
        }
    }
    for node in &mut nodes {
        let mut style = class_defs.get("default").copied().unwrap_or_default();
        for class in &node.classes {
            if let Some(defined) = class_defs.get(class) {
                if defined.hue.is_some() {
                    style.hue = defined.hue;
                }
                if defined.stroke_hue.is_some() {
                    style.stroke_hue = defined.stroke_hue;
                }
            }
        }
        if let Some(direct) = direct_styles.get(&node.id) {
            if direct.hue.is_some() {
                style.hue = direct.hue;
            }
            if direct.stroke_hue.is_some() {
                style.stroke_hue = direct.stroke_hue;
            }
        }
        if let Some(hue) = style.hue {
            node.metadata.insert("req_hue".to_owned(), hue.to_string());
        }
        if let Some(hue) = style.stroke_hue {
            node.metadata
                .insert("req_stroke_hue".to_owned(), hue.to_string());
        }
    }
    Some(Scene {
        family: "requirement".to_owned(),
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

fn parse_direction(word: &str) -> Option<Direction> {
    Some(match word.trim().to_ascii_uppercase().as_str() {
        "TD" | "TB" => Direction::TopDown,
        "BT" => Direction::BottomTop,
        "LR" => Direction::LeftRight,
        "RL" => Direction::RightLeft,
        _ => return None,
    })
}

fn finish_block(block: &Block, nodes: &mut Vec<Node>, map: &mut SourceMap) {
    map.nodes.insert(block.name.clone(), block.line);
    let metadata = requirement_metadata(&block.kind, &block.fields);
    if let Some(existing) = nodes.iter_mut().find(|node| node.id == block.name) {
        existing.label = block.name.clone();
        existing.metadata.extend(metadata);
        for class in &block.classes {
            if !existing.classes.contains(class) {
                existing.classes.push(class.clone());
            }
        }
    } else {
        nodes.push(Node {
            id: block.name.clone(),
            label: block.name.clone(),
            shape: Shape::Rectangle,
            classes: block.classes.clone(),
            metadata,
        });
    }
}

fn requirement_metadata(kind: &str, fields: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    let mut metadata = BTreeMap::new();
    metadata.insert("req_kind".to_owned(), kind.to_owned());
    let mut lines = Vec::new();
    for (key, display) in [
        ("id", "id"),
        ("text", "text"),
        ("risk", "risk"),
        ("verifymethod", "verifymethod"),
        ("type", "type"),
        ("docref", "docRef"),
    ] {
        if let Some(value) = fields.get(key)
            && !value.is_empty()
        {
            metadata.insert(format!("req_{key}"), value.clone());
            lines.push(format!("{display}\t{value}"));
        }
    }
    metadata.insert("req_lines".to_owned(), lines.join("\n"));
    metadata
}

fn ensure_named(nodes: &mut Vec<Node>, name: &str, line: usize, map: &mut SourceMap) {
    map.nodes.entry(name.to_owned()).or_insert(line);
    if nodes.iter().any(|node| node.id == name) {
        return;
    }
    nodes.push(Node {
        id: name.to_owned(),
        label: name.to_owned(),
        shape: Shape::Rectangle,
        classes: Vec::new(),
        metadata: requirement_metadata("element", &BTreeMap::new()),
    });
}

fn split_inline(header: &str) -> (String, Vec<String>) {
    let (name, classes) = header
        .split_once(":::")
        .map_or((header, ""), |(name, classes)| (name, classes));
    let classes = classes
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .map(str::trim)
        .filter(|class| !class.is_empty())
        .map(str::to_owned)
        .collect();
    (unquote(name.trim()), classes)
}

fn apply_inline_classes(text: &str, nodes: &mut [Node]) {
    let (name, classes) = split_inline(text.trim());
    if name.is_empty() {
        return;
    }
    if let Some(node) = nodes.iter_mut().find(|node| node.id == name) {
        for class in classes {
            if !node.classes.contains(&class) {
                node.classes.push(class);
            }
        }
    }
}

fn parse_relation(line: &str) -> Option<(String, String, String)> {
    if let Some((left, target)) = line.split_once("->") {
        let (source, kind) = left.rsplit_once(" - ")?;
        let source = unquote(source.trim());
        let target = unquote(target.trim());
        let kind = kind.trim();
        if source.is_empty() || target.is_empty() || kind.is_empty() {
            return None;
        }
        return Some((source, kind.to_owned(), target));
    }
    if let Some((target, right)) = line.split_once("<-") {
        let (kind, source) = right.split_once(" - ")?;
        let source = unquote(source.trim());
        let target = unquote(target.trim());
        let kind = kind.trim();
        if source.is_empty() || target.is_empty() || kind.is_empty() {
            return None;
        }
        return Some((source, kind.to_owned(), target));
    }
    None
}

fn parse_style_declarations(body: &str) -> RequirementStyle {
    let mut style = RequirementStyle::default();
    for part in body.split([',', ';']) {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "color" => {
                if style.hue.is_none() {
                    style.hue = color_hue(value);
                }
            }
            "stroke" => style.stroke_hue = color_hue(value),
            _ => {}
        }
    }
    style
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].replace("\\\"", "\"")
    } else {
        text.to_owned()
    }
}

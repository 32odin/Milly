//! Mindmap parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Mindmap, MindmapNode, MindmapShape, Scene, SourceMap, color_hue,
};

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

fn clean_label(inner: &str) -> String {
    let inner = inner.trim();
    let inner = unquote(inner);
    let inner = inner.strip_prefix('`').unwrap_or(&inner);
    let inner = inner.strip_suffix('`').unwrap_or(inner);
    inner
        .replace("**", "")
        .replace('*', "")
        .replace("<br/>", "\n")
        .replace("<br>", "\n")
        .replace("\\n", "\n")
        .trim()
        .to_owned()
}

fn parse_node(text: &str) -> (Option<String>, String, MindmapShape) {
    let line = text.trim();
    if let Some(at) = line.find("))")
        && line.ends_with("((")
    {
        let id = line[..at].trim();
        let inner = &line[at + 2..line.len() - 2];
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(inner),
            MindmapShape::Bang,
        );
    }
    if let Some(at) = line.find("((")
        && line.ends_with("))")
    {
        let id = line[..at].trim();
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(&line[at + 2..line.len() - 2]),
            MindmapShape::Circle,
        );
    }
    if let Some(at) = line.find("{{")
        && line.ends_with("}}")
    {
        let id = line[..at].trim();
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(&line[at + 2..line.len() - 2]),
            MindmapShape::Hexagon,
        );
    }
    if let Some(at) = line.find('[')
        && let Some(end) = line.rfind(']')
        && end > at
    {
        let id = line[..at].trim();
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(&line[at + 1..end]),
            MindmapShape::Square,
        );
    }
    if let Some(at) = line.find('(')
        && let Some(end) = line.rfind(')')
        && end > at
    {
        let id = line[..at].trim();
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(&line[at + 1..end]),
            MindmapShape::Rounded,
        );
    }
    if let Some(at) = line.find(')')
        && line.ends_with('(')
        && at > 0
    {
        let id = line[..at].trim();
        return (
            (!id.is_empty()).then(|| unquote(id)),
            clean_label(&line[at + 1..line.len() - 1]),
            MindmapShape::Cloud,
        );
    }
    (None, clean_label(line), MindmapShape::Default)
}

fn style_hue(body: &str) -> Option<usize> {
    for part in body.split([',', ';']) {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "color" => {
                if let Some(hue) = color_hue(value) {
                    return Some(hue);
                }
            }
            _ => {}
        }
    }
    None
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
    let mut config = BTreeMap::new();
    let mut start = 0usize;
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        let mut stack: Vec<(usize, String)> = Vec::new();
        for line in &lines[1..end] {
            let text = line.trim();
            if text.is_empty() || text.starts_with('#') {
                continue;
            }
            let Some((key, raw)) = text.split_once(':') else {
                continue;
            };
            let indent = line.len() - line.trim_start().len();
            let key = key.trim();
            let value = unquote(raw.trim());
            while stack.last().is_some_and(|(level, _)| *level >= indent) {
                stack.pop();
            }
            if key.is_empty() {
                continue;
            }
            if value.is_empty() {
                stack.push((indent, key.to_owned()));
                continue;
            }
            let mut path: Vec<&str> = stack.iter().map(|(_, part)| part.as_str()).collect();
            path.push(key);
            let joined = path.join(".");
            if let Some(name) = joined.strip_prefix("config.mindmap.") {
                config.insert(name.to_owned(), value);
            } else if joined == "title" {
                metadata.insert("title".to_owned(), value);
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
    if !matches!(keyword.as_str(), "mindmap" | "mindmap-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut nodes: Vec<MindmapNode> = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut last_node: Option<usize> = None;
    let mut class_defs: BTreeMap<String, usize> = BTreeMap::new();
    let mut class_assignments: Vec<(Vec<String>, Vec<String>)> = Vec::new();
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
        if let Some(rest) = trimmed.strip_prefix("::icon(") {
            if let Some(index) = last_node
                && let Some(icon) = rest.strip_suffix(')')
            {
                nodes[index].icon = Some(icon.trim().to_owned());
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix(":::") {
            if let Some(index) = last_node {
                for class in rest.split_whitespace() {
                    if !nodes[index].classes.iter().any(|known| known == class) {
                        nodes[index].classes.push(class.to_owned());
                    }
                }
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default();
            if let Some(hue) = style_hue(body) {
                class_defs.insert(name.to_owned(), hue);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("class ") {
            if let Some((ids, classes)) = rest.trim().rsplit_once(char::is_whitespace) {
                class_assignments.push((
                    ids.split(',').map(|id| unquote(id.trim())).collect(),
                    classes.split_whitespace().map(str::to_owned).collect(),
                ));
            }
            continue;
        }
        let indent = line.len() - line.trim_start().len();
        let (node_text, inline_classes) = trimmed.find(":::").map_or((trimmed, None), |at| {
            (trimmed[..at].trim(), Some(trimmed[at + 3..].trim()))
        });
        let (id, label, shape) = parse_node(node_text);
        while stack.last().is_some_and(|(level, _)| *level >= indent) {
            stack.pop();
        }
        let root = if nodes.is_empty() { Some(0) } else { None };
        let parent = match stack.last() {
            Some(&(_, parent)) => Some(parent),
            None => root.map(|_| 0).filter(|&index| index < nodes.len()),
        };
        let index = nodes.len();
        let depth = parent.map_or(0, |parent| nodes[parent].depth + 1);
        let classes: Vec<String> = inline_classes
            .into_iter()
            .flat_map(str::split_whitespace)
            .map(str::to_owned)
            .collect();
        nodes.push(MindmapNode {
            id,
            label,
            shape,
            icon: None,
            classes,
            depth,
            parent,
            children: Vec::new(),
        });
        map.mindmap.push(line_no);
        if let Some(parent) = parent {
            nodes[parent].children.push(index);
        }
        stack.push((indent, index));
        last_node = Some(index);
    }
    if nodes.is_empty() {
        return None;
    }
    let node_lines = map.mindmap.clone();
    map.edges = nodes
        .iter()
        .enumerate()
        .filter(|(_, node)| node.parent.is_some())
        .map(|(index, _)| node_lines.get(index).copied().unwrap_or_default())
        .collect();
    let mut hues = BTreeMap::new();
    for node in &nodes {
        for class in &node.classes {
            if let Some(&hue) = class_defs.get(class) {
                if let Some(id) = &node.id {
                    hues.insert(id.clone(), hue);
                }
                hues.insert(node.label.clone(), hue);
            }
        }
    }
    let mut class_hues = BTreeMap::new();
    for (ids, classes) in &class_assignments {
        for id in ids {
            for class in classes {
                if let Some(&hue) = class_defs.get(class) {
                    class_hues.insert(id.clone(), hue);
                }
            }
        }
    }
    hues.extend(class_hues);
    let color_by_depth = config
        .get("colorBy")
        .map(|value| value.trim().eq_ignore_ascii_case("depth"))
        .unwrap_or(false);
    let number = |key: &str| {
        config
            .get(key)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite() && *value > 0.0)
    };
    Some(Scene {
        family: "mindmap".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Mindmap(Mindmap {
            nodes,
            root: 0,
            color_by_depth,
            padding: number("padding"),
            max_node_width: number("maxNodeWidth"),
            hues,
        })),
    })
}

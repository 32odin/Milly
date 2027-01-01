//! Architecture diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    ArchSide, Architecture, ArchitectureEdge, ArchitectureGroup, ArchitectureNode, Direction,
    FamilyModel, Scene, SourceMap,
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

fn item(rest: &str) -> (String, Option<String>, String, Option<String>) {
    let mut depth = 0i32;
    let mut cut = None;
    for (index, ch) in rest.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && rest[index..].starts_with(" in ") {
            cut = Some(index);
            break;
        }
    }
    let (head, parent) = cut.map_or((rest, None), |at| {
        (rest[..at].trim(), Some(unquote(rest[at + 4..].trim())))
    });
    let head = head.trim();
    let id_end = head.find(['(', '[']).unwrap_or(head.len());
    let id = unquote(head[..id_end].trim());
    let between = |open: char, close: char| {
        head.find(open)
            .zip(head.rfind(close))
            .filter(|(start, end)| end > start)
            .map(|(start, end)| unquote(&head[start + 1..end]))
    };
    let icon = between('(', ')').filter(|icon| !icon.is_empty());
    let label = between('[', ']')
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| id.clone());
    (id, icon, label, parent)
}

fn parse_end(part: &str) -> Option<(String, ArchSide, bool)> {
    let part = part.trim().trim_matches(['<', '>']).trim();
    let (first, second) = part.split_once(':').unwrap_or((part, ""));
    let (id_part, side_part) = if first.len() == 1 && !second.is_empty() {
        (second, first)
    } else {
        (first, second)
    };
    let id_part = id_part.trim();
    let group = id_part.contains('{');
    let id = id_part.split('{').next().unwrap_or(id_part).trim();
    if id.is_empty() {
        return None;
    }
    let side = match side_part.trim().to_ascii_uppercase().as_str() {
        "L" => ArchSide::Left,
        "T" => ArchSide::Top,
        "B" => ArchSide::Bottom,
        _ => ArchSide::Right,
    };
    Some((unquote(id), side, group))
}

fn parse_edge(line: &str) -> Option<ArchitectureEdge> {
    let at = line.find("--")?;
    let mut left = line[..at].trim_end();
    let mut right = line[at + 2..].trim_start();
    let mut arrow_start = false;
    if let Some(rest) = left.strip_suffix('<') {
        arrow_start = true;
        left = rest.trim_end();
    }
    let mut arrow_end = false;
    if let Some(rest) = right.strip_prefix('>') {
        arrow_end = true;
        right = rest.trim_start();
    }
    let (from, from_side, from_group) = parse_end(left)?;
    let (to, to_side, to_group) = parse_end(right)?;
    if from.is_empty() || to.is_empty() {
        return None;
    }
    Some(ArchitectureEdge {
        from,
        to,
        from_side,
        to_side,
        arrow_start,
        arrow_end,
        from_group,
        to_group,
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
    if !matches!(keyword.as_str(), "architecture" | "architecture-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut groups = Vec::new();
    let mut nodes = Vec::new();
    let mut edges = Vec::new();
    let mut align_rows = Vec::new();
    let mut align_columns = Vec::new();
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
        let (word, rest) = trimmed
            .split_once(char::is_whitespace)
            .unwrap_or((trimmed, ""));
        let rest = rest.trim();
        match word {
            "group" => {
                let (id, icon, label, parent) = item(rest);
                if !id.is_empty() {
                    map.groups.entry(id.clone()).or_default().push(line_no);
                    groups.push(ArchitectureGroup {
                        id,
                        label,
                        icon,
                        parent,
                    });
                }
            }
            "service" => {
                let (id, icon, label, parent) = item(rest);
                if !id.is_empty() {
                    map.nodes.insert(id.clone(), line_no);
                    nodes.push(ArchitectureNode {
                        id,
                        label,
                        icon,
                        parent,
                        junction: false,
                    });
                }
            }
            "junction" => {
                let (id, icon, label, parent) = item(rest);
                if !id.is_empty() {
                    map.nodes.insert(id.clone(), line_no);
                    nodes.push(ArchitectureNode {
                        id,
                        label,
                        icon,
                        parent,
                        junction: true,
                    });
                }
            }
            "align" => {
                let mut parts = rest.split_whitespace();
                let axis = parts.next().unwrap_or_default().to_ascii_lowercase();
                let ids: Vec<String> = parts.map(unquote).filter(|id| !id.is_empty()).collect();
                if ids.len() >= 2 {
                    match axis.as_str() {
                        "row" => align_rows.push(ids),
                        "column" => align_columns.push(ids),
                        _ => {}
                    }
                }
            }
            _ if trimmed.contains("--") => {
                if let Some(edge) = parse_edge(trimmed) {
                    edges.push(edge);
                    map.edges.push(line_no);
                }
            }
            _ => {}
        }
    }
    Some(Scene {
        family: "architecture".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Architecture(Architecture {
            groups,
            nodes,
            edges,
            align_rows,
            align_columns,
        })),
    })
}

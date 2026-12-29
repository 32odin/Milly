//! Ishikawa (fishbone) parser for the neutral Next scene.
//! The first body line is the event, the rest form an indented cause tree.

use std::collections::BTreeMap;

use crate::{Direction, Fishbone, FishboneNode, Scene};

pub(crate) fn parse(source: &str) -> Option<Scene> {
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
                metadata.insert(key.trim().to_owned(), unquote(value));
            }
        }
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let key = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(key.as_str(), "ishikawa" | "ishikawa-beta") {
        return None;
    }
    let mut directives = Vec::new();
    let mut rows: Vec<(usize, String)> = Vec::new();
    let mut event: Option<String> = None;
    let mut in_accessibility_block = false;
    for line in &body[header_index + 1..] {
        let expanded = line.replace('\t', "    ");
        let trimmed = expanded.trim();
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
            metadata.insert("accTitle".to_owned(), unquote(rest));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest));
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
        let indent = expanded.chars().take_while(|ch| *ch == ' ').count();
        let label = unquote(trimmed);
        if label.is_empty() {
            continue;
        }
        if event.is_none() {
            event = Some(label);
        } else {
            rows.push((indent, label));
        }
    }
    let event = event?;
    let base = rows.iter().map(|(indent, _)| *indent).min().unwrap_or(0);
    let unit = rows
        .iter()
        .map(|(indent, _)| indent.saturating_sub(base))
        .filter(|&diff| diff > 0)
        .fold(0usize, gcd)
        .max(1);
    let mut depths: Vec<(usize, String)> = Vec::new();
    let mut last = 0usize;
    for (indent, label) in rows {
        let mut depth = (indent.saturating_sub(base) + unit / 2) / unit;
        if depth > last + 1 {
            depth = last + 1;
        }
        last = depth;
        depths.push((depth, label));
    }
    let mut index = 0;
    let branches = build_nodes(&depths, &mut index, 0);
    Some(Scene {
        family: "ishikawa".to_owned(),
        direction: Direction::LeftRight,
        title: metadata.get("title").cloned(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        tree: None,
        fishbone: Some(Fishbone { event, branches }),
        venn: None,
        wardley: None,
        cynefin: None,
        railroad: None,
        data: None,
        event_modeling: None,
    })
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        text[1..text.len() - 1].replace("\\\"", "\"")
    } else {
        text.to_owned()
    }
}

fn gcd(mut a: usize, mut b: usize) -> usize {
    while b != 0 {
        let next = a % b;
        a = b;
        b = next;
    }
    a
}

fn build_nodes(rows: &[(usize, String)], index: &mut usize, depth: usize) -> Vec<FishboneNode> {
    let mut out = Vec::new();
    while *index < rows.len() {
        let (row_depth, label) = &rows[*index];
        if *row_depth < depth {
            break;
        }
        if *row_depth > depth {
            break;
        }
        let label = label.clone();
        *index += 1;
        let children = if *index < rows.len() && rows[*index].0 > depth {
            build_nodes(rows, index, depth + 1)
        } else {
            Vec::new()
        };
        out.push(FishboneNode { label, children });
    }
    out
}

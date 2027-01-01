//! Packet diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Packet, PacketField, Scene, SourceMap};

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
                if !key.is_empty() && !value.is_empty() && !matches!(key, "config" | "packet") {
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
    let key = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(key.as_str(), "packet" | "packet-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut fields = Vec::new();
    let mut next = 0usize;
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
        if let Some(rest) = trimmed.strip_prefix("title ") {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        let Some((range, name)) = trimmed.split_once(':') else {
            continue;
        };
        let Some((field_start, field_end)) = parse_range(range, next) else {
            continue;
        };
        fields.push(PacketField {
            start: field_start,
            end: field_end,
            name: unquote(name),
        });
        map.items.push(line_no);
        next = field_end.saturating_add(1);
    }
    let bits_per_row = metadata
        .get("bitsPerRow")
        .and_then(|value| value.trim().parse::<usize>().ok())
        .filter(|&bits| bits > 0)
        .unwrap_or(32);
    let show_bits = metadata
        .get("showBits")
        .is_none_or(|value| !value.eq_ignore_ascii_case("false"));
    let descending = metadata
        .get("bitOrder")
        .is_some_and(|value| value.eq_ignore_ascii_case("descending"));
    Some(Scene {
        family: "packet".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Packet(Packet {
            fields,
            bits_per_row,
            show_bits,
            descending,
        })),
    })
}

fn parse_range(range: &str, next: usize) -> Option<(usize, usize)> {
    let range = range.trim();
    if let Some(count) = range.strip_prefix('+') {
        let count: usize = count.trim().parse().ok()?;
        if count == 0 {
            return None;
        }
        let end = next.checked_add(count - 1)?;
        return Some((next, end));
    }
    let (start, end) = range.split_once('-').unwrap_or((range, range));
    let start: usize = start.trim().parse().ok()?;
    let end: usize = end.trim().parse().ok()?;
    (end >= start).then_some((start, end))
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

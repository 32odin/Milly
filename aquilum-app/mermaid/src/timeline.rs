//! Timeline parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Scene, SourceMap, Timeline, TimelinePeriod};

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
                metadata.insert(key.trim().to_owned(), unquote(value.trim()));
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
    let words: Vec<&str> = header.split_whitespace().collect();
    let keyword = words.first()?.to_ascii_lowercase();
    if keyword != "timeline" {
        return None;
    }
    let direction = match words
        .get(1)
        .map(|word| word.to_ascii_uppercase())
        .as_deref()
    {
        Some("TD") | Some("TB") => Direction::TopDown,
        _ => Direction::LeftRight,
    };
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut sections: Vec<String> = Vec::new();
    let mut periods: Vec<TimelinePeriod> = Vec::new();
    let mut current_section: Option<usize> = None;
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
            let value = expand_breaks(rest.trim()).replace('\n', " ");
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("section ")
            .or_else(|| trimmed.strip_prefix("section:"))
        {
            let value = expand_breaks(rest.trim());
            if !value.is_empty() {
                sections.push(value);
                map.sections.push(line_no);
                current_section = Some(sections.len() - 1);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix(':') {
            let Some(period) = periods.last_mut() else {
                continue;
            };
            let events = split_events(rest);
            if !events.is_empty() {
                period.events.extend(events);
            } else {
                let value = expand_breaks(rest.trim());
                if !value.is_empty() {
                    period.events.push(value);
                }
            }
            continue;
        }
        let mut parts = trimmed.split(':');
        let label = expand_breaks(parts.next().unwrap_or_default().trim());
        if label.is_empty() {
            continue;
        }
        let events = parts
            .map(|part| expand_breaks(part.trim()))
            .filter(|event| !event.is_empty())
            .collect();
        periods.push(TimelinePeriod {
            label,
            events,
            section: current_section,
        });
        map.items.push(line_no);
    }
    let disable_multicolor = metadata
        .get("disableMulticolor")
        .is_some_and(|value| value.eq_ignore_ascii_case("true"));
    Some(Scene {
        family: "timeline".to_owned(),
        direction,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Timeline(Timeline {
            sections,
            periods,
            disable_multicolor,
        })),
    })
}

fn split_events(text: &str) -> Vec<String> {
    text.split(':')
        .map(|part| expand_breaks(part.trim()))
        .filter(|event| !event.is_empty())
        .collect()
}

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

fn expand_breaks(text: &str) -> String {
    let lower = text.to_ascii_lowercase();
    let mut out = String::with_capacity(text.len());
    let mut index = 0usize;
    while index < text.len() {
        if lower[index..].starts_with("<br")
            && let Some(end) = lower[index..].find('>')
        {
            let inside = lower[index + 3..index + end].trim();
            if inside.is_empty() || inside == "/" {
                out.push('\n');
                index += end + 1;
                continue;
            }
        }
        let ch = text[index..].chars().next().unwrap();
        out.push(ch);
        index += ch.len_utf8();
    }
    out
}

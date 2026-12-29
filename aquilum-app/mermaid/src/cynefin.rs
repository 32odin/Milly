//! Cynefin framework parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Cynefin, CynefinDomain, CynefinTransition, Direction, Scene};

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
    if !matches!(key.as_str(), "cynefin" | "cynefin-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut items: BTreeMap<CynefinDomain, Vec<String>> = BTreeMap::new();
    let mut transitions = Vec::new();
    let mut current_domain: Option<CynefinDomain> = None;
    let mut directives = Vec::new();
    let mut in_accessibility_block = false;
    for line in &body[header_index + 1..] {
        let line = strip_comment(line).trim();
        if line.is_empty() {
            continue;
        }
        if in_accessibility_block {
            if line.ends_with('}') {
                in_accessibility_block = false;
            }
            continue;
        }
        if line.starts_with("%%{") {
            directives.push(line.to_owned());
            continue;
        }
        if let Some(rest) = line.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unquote(rest));
            continue;
        }
        if let Some(rest) = line.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unquote(rest));
            continue;
        }
        if line == "accDescr" || line.starts_with("accDescr ") || line.starts_with("accDescr{") {
            if line.contains('{') && !line.contains('}') {
                in_accessibility_block = true;
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("title ") {
            let value = unquote(rest);
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(transition) = parse_transition(line) {
            transitions.push(transition);
            continue;
        }
        if let Some(word) = line.split_whitespace().next()
            && line.split_whitespace().count() == 1
            && let Some(domain) = parse_domain(word)
        {
            items.entry(domain).or_default();
            current_domain = Some(domain);
            continue;
        }
        if let Some(domain) = current_domain
            && let Some((label, _)) = parse_quoted(line)
            && !label.is_empty()
        {
            items.entry(domain).or_default().push(label);
        }
    }
    let show_descriptions = metadata
        .get("showDomainDescriptions")
        .is_none_or(|value| !matches!(value.to_ascii_lowercase().as_str(), "false" | "no" | "0"));
    let width = metadata.get("width").and_then(|value| value.parse().ok());
    let height = metadata.get("height").and_then(|value| value.parse().ok());
    let padding = metadata.get("padding").and_then(|value| value.parse().ok());
    let boundary_amplitude = metadata
        .get("boundaryAmplitude")
        .and_then(|value| value.parse().ok())
        .unwrap_or(8.0);
    Some(Scene {
        family: "cynefin".to_owned(),
        direction: Direction::TopDown,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        tree: None,
        fishbone: None,
        venn: None,
        wardley: None,
        cynefin: Some(Cynefin {
            items,
            transitions,
            show_descriptions,
            width,
            height,
            padding,
            boundary_amplitude,
        }),
        railroad: None,
        data: None,
        event_modeling: None,
    })
}

fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    let mut escaped = false;
    for (at, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if quoted && ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && line[at..].starts_with("%%") {
            return &line[..at];
        }
    }
    line
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        text[1..text.len() - 1].replace("\\\"", "\"")
    } else {
        text.to_owned()
    }
}

fn parse_quoted(text: &str) -> Option<(String, &str)> {
    let text = text.trim_start();
    if !text.starts_with('"') {
        return None;
    }
    let mut escaped = false;
    for (offset, ch) in text[1..].char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' {
            escaped = true;
            continue;
        }
        if ch == '"' {
            let end = offset + 1;
            return Some((text[1..end].replace("\\\"", "\""), &text[end + 1..]));
        }
    }
    None
}

fn parse_domain(word: &str) -> Option<CynefinDomain> {
    match word.to_ascii_lowercase().as_str() {
        "complex" => Some(CynefinDomain::Complex),
        "complicated" => Some(CynefinDomain::Complicated),
        "clear" => Some(CynefinDomain::Clear),
        "chaotic" => Some(CynefinDomain::Chaotic),
        "confusion" => Some(CynefinDomain::Confusion),
        _ => None,
    }
}

fn parse_transition(line: &str) -> Option<CynefinTransition> {
    let mut quoted = false;
    let mut arrow = None;
    for (at, ch) in line.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && line[at..].starts_with("-->") {
            arrow = Some(at);
            break;
        }
    }
    let arrow = arrow?;
    let from = parse_domain(line[..arrow].trim())?;
    let right = line[arrow + 3..].trim();
    let mut quoted = false;
    let mut colon = None;
    for (at, ch) in right.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && ch == ':' {
            colon = Some(at);
            break;
        }
    }
    let (target, label) = match colon {
        Some(at) => {
            let label = unquote(right[at + 1..].trim());
            (right[..at].trim(), (!label.is_empty()).then_some(label))
        }
        None => (right.trim(), None),
    };
    let to = parse_domain(target)?;
    (from != to).then_some(CynefinTransition { from, to, label })
}

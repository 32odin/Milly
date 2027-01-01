//! Venn diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Scene, SourceMap, Style, Venn, VennSet, VennText, VennUnion};

enum Container {
    Set(usize),
    Union(usize),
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
    if !matches!(key.as_str(), "venn" | "venn-beta") {
        return None;
    }
    let mut scene = Scene {
        family: "venn".to_owned(),
        direction: Direction::TopDown,
        title: metadata.get("title").cloned(),
        metadata,
        directives: Vec::new(),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    };
    let mut venn = Venn {
        sets: Vec::new(),
        unions: Vec::new(),
    };
    let mut current: Option<Container> = None;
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
            scene.directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.starts_with("%%") {
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            scene.metadata.insert("accTitle".to_owned(), unquote(rest));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            scene.metadata.insert("accDescr".to_owned(), unquote(rest));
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
            let title = unquote(rest);
            if !title.is_empty() {
                scene.title = Some(title);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("style ") {
            parse_style(rest, &mut scene.styles);
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("set ") {
            let (id, label, size) = parse_item(rest);
            if id.is_empty() {
                continue;
            }
            let index = venn.sets.len();
            map.nodes.insert(id.clone(), line_no);
            map.items.push(line_no);
            venn.sets.push(VennSet {
                id,
                label,
                size,
                texts: Vec::new(),
            });
            current = Some(Container::Set(index));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("union ") {
            let (members, label, size) = parse_union(rest);
            if members.len() < 2 {
                continue;
            }
            let known: Vec<String> = members
                .into_iter()
                .filter(|member| venn.sets.iter().any(|set| &set.id == member))
                .collect();
            if known.len() < 2 {
                continue;
            }
            let index = venn.unions.len();
            let id = format!("union_{index}");
            map.items.push(line_no);
            venn.unions.push(VennUnion {
                id,
                members: known,
                label,
                size,
                texts: Vec::new(),
            });
            current = Some(Container::Union(index));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("text ") {
            let (id, label, _) = parse_item(rest);
            if id.is_empty() {
                continue;
            }
            match current {
                Some(Container::Set(index)) => {
                    if let Some(set) = venn.sets.get_mut(index) {
                        set.texts.push(VennText { id, label });
                        map.items.push(line_no);
                    }
                }
                Some(Container::Union(index)) => {
                    if let Some(union) = venn.unions.get_mut(index) {
                        union.texts.push(VennText { id, label });
                        map.items.push(line_no);
                    }
                }
                None => {}
            }
        }
    }
    scene.model = Some(FamilyModel::Venn(venn));
    Some(scene)
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    let inner = if text.len() >= 2 && text.starts_with('"') && text.ends_with('"') {
        &text[1..text.len() - 1]
    } else {
        text
    };
    inner.replace("\\\"", "\"")
}

fn top_level_char(text: &str, target: char) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut quoted, mut depth) = (false, 0i32);
    for (at, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        match ch {
            '[' => depth += 1,
            ']' => depth -= 1,
            ch if ch == target && depth == 0 => out.push(at),
            _ => {}
        }
    }
    out
}

fn split_size(text: &str) -> (&str, Option<f64>) {
    for at in top_level_char(text, ':').into_iter().rev() {
        if let Ok(size) = text[at + 1..].trim().parse::<f64>() {
            return (text[..at].trim_end(), Some(size));
        }
    }
    (text.trim_end(), None)
}

fn bracket_label(text: &str) -> Option<(String, String)> {
    let mut quoted = false;
    for (at, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if quoted {
            continue;
        }
        if ch == '[' {
            let close = text.rfind(']')?;
            if close > at {
                let id = unquote(&text[..at]);
                let label = unquote(&text[at + 1..close]);
                return Some((id, label));
            }
        }
    }
    None
}

fn parse_item(rest: &str) -> (String, String, Option<f64>) {
    let (base, size) = split_size(rest.trim());
    if let Some((id, label)) = bracket_label(base) {
        let label = if label.is_empty() { id.clone() } else { label };
        return (id, label, size);
    }
    let id = unquote(base);
    (id.clone(), id, size)
}

fn parse_union(rest: &str) -> (Vec<String>, String, Option<f64>) {
    let (base, size) = split_size(rest.trim());
    let (members_part, label) = if let Some((members, label)) = bracket_label(base) {
        (members, Some(label))
    } else {
        (base.to_owned(), None)
    };
    let members: Vec<String> = members_part
        .split(',')
        .map(|member| unquote(member.trim()))
        .filter(|member| !member.is_empty())
        .collect();
    let label = label
        .filter(|label| !label.is_empty())
        .unwrap_or_else(|| members.join(" ∩ "));
    (members, label, size)
}

fn parse_style(rest: &str, styles: &mut Vec<Style>) {
    let rest = rest.trim();
    let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let selector = rest[..end].to_owned();
    let declarations = rest[end..]
        .trim()
        .split(',')
        .filter_map(|part| {
            part.split_once(':')
                .map(|(key, value)| (key.trim().to_owned(), value.trim().to_owned()))
        })
        .collect();
    if !selector.is_empty() {
        styles.push(Style {
            selector,
            declarations,
        });
    }
}

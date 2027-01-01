//! Kanban board parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Kanban, KanbanCard, KanbanColumn, Scene, SourceMap};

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
                let value = value.trim().trim_matches(['"', '\'']);
                if !key.is_empty() && !value.is_empty() && key != "config" {
                    metadata.insert(key.to_owned(), value.to_owned());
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
    if !header
        .split_whitespace()
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("kanban"))
    {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut raw_lines: Vec<(usize, usize, String)> = Vec::new();
    let mut in_accessibility_block = false;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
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
        let indent = expanded.len() - expanded.trim_start().len();
        raw_lines.push((line_no, indent, trimmed.to_owned()));
    }
    let base = raw_lines
        .iter()
        .map(|(_, indent, _)| *indent)
        .min()
        .unwrap_or(0);
    let mut columns: Vec<KanbanColumn> = Vec::new();
    for (line_no, indent, line) in &raw_lines {
        let (line_no, indent) = (*line_no, *indent);
        let line = line.as_str();
        if indent <= base {
            let (id, title) = split_item(line, &format!("column-{}", columns.len()));
            columns.push(KanbanColumn {
                id,
                title,
                cards: Vec::new(),
            });
            map.columns.push(line_no);
            map.cards.push(Vec::new());
            continue;
        }
        let Some(column) = columns.last_mut() else {
            continue;
        };
        if let Some(cards) = map.cards.last_mut() {
            cards.push(line_no);
        }
        let card_number = column.cards.len();
        let (id, title) = split_item(line, &format!("{}-task-{card_number}", column.id));
        let meta = parse_metadata(line);
        let get = |key: &str| {
            meta.iter()
                .find(|(name, _)| name.eq_ignore_ascii_case(key))
                .map(|(_, value)| value.clone())
                .filter(|value| !value.is_empty())
        };
        column.cards.push(KanbanCard {
            id,
            text: title,
            assigned: get("assigned"),
            ticket: get("ticket"),
            priority: get("priority"),
            metadata: meta.into_iter().collect(),
        });
    }
    let ticket_base_url = metadata
        .get("ticketBaseUrl")
        .cloned()
        .filter(|value| !value.is_empty());
    Some(Scene {
        family: "kanban".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Kanban(Kanban {
            columns,
            ticket_base_url,
        })),
    })
}

fn split_item(line: &str, fallback_id: &str) -> (String, String) {
    let body = line.split("@{").next().unwrap_or(line).trim();
    let (id_part, title) = match (body.find('['), body.rfind(']')) {
        (Some(open), Some(close)) if close > open => {
            (body[..open].trim(), unquote(body[open + 1..close].trim()))
        }
        _ => ("", unquote(body)),
    };
    let id = unquote(id_part.trim());
    let id = if id.is_empty() {
        fallback_id.to_owned()
    } else {
        id
    };
    (id, title)
}

fn split_pairs(inner: &str) -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    let flush = |current: &mut String, pairs: &mut Vec<(String, String)>| {
        if let Some((key, value)) = current.split_once(':') {
            let key = unquote(key.trim());
            let value = unquote(value.trim());
            if !key.is_empty() {
                pairs.push((key, value));
            }
        }
        current.clear();
    };
    for ch in inner.chars() {
        match ch {
            '\'' | '"' if quote == Some(ch) => {
                quote = None;
                current.push(ch);
            }
            '\'' | '"' if quote.is_none() => {
                quote = Some(ch);
                current.push(ch);
            }
            '{' | '[' | '(' if quote.is_none() => {
                depth += 1;
                current.push(ch);
            }
            '}' | ']' | ')' if quote.is_none() => {
                depth -= 1;
                current.push(ch);
            }
            ',' if quote.is_none() && depth == 0 => {
                flush(&mut current, &mut pairs);
            }
            _ => current.push(ch),
        }
    }
    flush(&mut current, &mut pairs);
    pairs
}

fn parse_metadata(line: &str) -> Vec<(String, String)> {
    let Some(at) = line.find("@{") else {
        return Vec::new();
    };
    let rest = line[at + 2..].trim();
    let rest = rest.find('}').map_or(rest, |close| &rest[..close]);
    split_pairs(rest)
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\'", "'")
    } else {
        text.to_owned()
    }
}

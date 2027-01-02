//! Agentflow parser for the neutral Next scene.
//!
//! Agentflow shares flowchart nodes/edges, but adds `flow`/`global` scopes,
//! domain shape aliases, semantic edge operators and YAML-ish `@{...}` metadata
//! blocks (including multi-line blocks).

use std::collections::{BTreeMap, BTreeSet};

use crate::{Direction, Edge, EdgeStyle, End, Group, Node, Scene, Shape, SourceMap};

#[derive(Clone)]
enum Scope {
    Group(String),
    Global,
}

struct ParsedNode {
    id: String,
    label: String,
    shape: Shape,
    explicit: bool,
    metadata: BTreeMap<String, String>,
}

struct AgentLink {
    start: usize,
    end: usize,
    style: EdgeStyle,
    end_marker: End,
    label: Option<String>,
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, None)
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, Some(map))
}

fn parse_map(source: &str, mut map: Option<&mut SourceMap>) -> Option<Scene> {
    let (metadata, directives, lines) = split_frontmatter(source);
    let statements = split_statements(&lines);
    let header = statements.first()?.1.as_str();
    let words: Vec<&str> = header.split_whitespace().collect();
    let head = words.first()?.to_ascii_lowercase();
    if !matches!(head.as_str(), "agentflow" | "agentflow-beta") {
        return None;
    }
    let direction = parse_direction(words.get(1).copied());
    let mut scene = Scene {
        family: "agentflow".to_owned(),
        direction,
        title: metadata.get("title").cloned(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: None,
    };
    let mut scopes = Vec::new();
    for (line_no, statement) in statements.iter().skip(1) {
        process_statement(
            statement,
            *line_no,
            &mut scene,
            &mut scopes,
            map.as_deref_mut(),
        )?;
    }
    finalize(&mut scene, map);
    Some(scene)
}

fn parse_direction(word: Option<&str>) -> Direction {
    match word.map(str::to_ascii_uppercase).as_deref() {
        Some("BT") => Direction::BottomTop,
        Some("LR") => Direction::LeftRight,
        Some("RL") => Direction::RightLeft,
        _ => Direction::TopDown,
    }
}

type SourceLine = (usize, String);

fn split_frontmatter(source: &str) -> (BTreeMap<String, String>, Vec<String>, Vec<SourceLine>) {
    let all: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0;
    if all.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = all
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        for line in &all[1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                let key = key.trim();
                let value = unquote(value);
                if !key.is_empty() && !value.is_empty() && !matches!(key, "config" | "agentflow") {
                    metadata.insert(key.to_owned(), value);
                }
            }
        }
        start = end + 1;
    }
    let mut directives = Vec::new();
    let mut lines = Vec::new();
    for (offset, line) in all[start..].iter().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("%%{") {
            directives.push(trimmed.to_owned());
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        lines.push((start + offset, (*line).to_owned()));
    }
    (metadata, directives, lines)
}

fn split_statements(lines: &[SourceLine]) -> Vec<SourceLine> {
    let mut out = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let first_line = lines[index].0;
        let mut statement = String::new();
        let mut depth = 0i32;
        let mut quote: Option<char> = None;
        loop {
            if !statement.is_empty() {
                statement.push('\n');
            }
            let line = lines[index].1.trim();
            statement.push_str(line);
            for ch in line.chars() {
                if let Some(open) = quote {
                    if ch == open {
                        quote = None;
                    }
                    continue;
                }
                match ch {
                    '"' | '\'' => quote = Some(ch),
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            index += 1;
            if depth <= 0 || index >= lines.len() {
                break;
            }
        }
        let trimmed = statement.trim();
        if !trimmed.is_empty() {
            out.push((first_line, trimmed.to_owned()));
        }
    }
    out
}

fn process_statement(
    statement: &str,
    line_no: usize,
    scene: &mut Scene,
    scopes: &mut Vec<Scope>,
    mut map: Option<&mut SourceMap>,
) -> Option<()> {
    let statement = statement.trim();
    if statement.is_empty() {
        return Some(());
    }
    if let Some(rest) = statement.strip_prefix("accTitle:") {
        scene.metadata.insert("accTitle".to_owned(), unquote(rest));
        return Some(());
    }
    if let Some(rest) = statement.strip_prefix("accDescr:") {
        scene.metadata.insert("accDescr".to_owned(), unquote(rest));
        return Some(());
    }
    if statement == "accDescr"
        || statement.starts_with("accDescr ")
        || statement.starts_with("accDescr{")
    {
        if let (Some(open), Some(close)) = (statement.find('{'), statement.rfind('}'))
            && close > open
        {
            scene.metadata.insert(
                "accDescr".to_owned(),
                statement[open + 1..close].trim().to_owned(),
            );
        }
        return Some(());
    }
    if let Some(rest) = strip_keyword(statement, "title")
        && find_agent_link(statement, 0).is_none()
    {
        let title = unquote(rest);
        if !title.is_empty() {
            scene.title = Some(title);
        }
        return Some(());
    }
    if let Some(rest) = statement.strip_prefix("direction ") {
        scene.direction = parse_direction(rest.split_whitespace().next());
        return Some(());
    }
    if statement == "end" {
        scopes.pop();
        return Some(());
    }
    if statement == "global" || statement.starts_with("global ") && !statement.contains('=') {
        scopes.push(Scope::Global);
        return Some(());
    }
    if let Some(rest) = strip_keyword(statement, "flow") {
        let (head, metadata) = split_metadata(rest);
        let (id, label, _) = parse_node_part(head.trim())?;
        let label = match metadata.get("label") {
            Some(value) if !unquote(value).is_empty() => {
                agent_label(unquote(value), &metadata, true)
            }
            _ => label,
        };
        let parent = scopes.iter().rev().find_map(|scope| match scope {
            Scope::Group(id) => Some(id.clone()),
            Scope::Global => None,
        });
        if let Some(map) = map.as_deref_mut() {
            map.groups.entry(id.clone()).or_default().push(line_no);
            map.nodes.entry(id.clone()).or_insert(line_no);
        }
        scene.groups.push(Group {
            id: id.clone(),
            label,
            parent,
            members: Vec::new(),
            metadata,
        });
        scopes.push(Scope::Group(id));
        return Some(());
    }
    if let Some(rest) = strip_keyword(statement, "connector") {
        let (head, metadata) = split_metadata(rest);
        let (id, label, _) = parse_node_part(head.trim())?;
        let label = match metadata.get("label") {
            Some(value) if !unquote(value).is_empty() => {
                agent_label(unquote(value), &metadata, true)
            }
            _ => label,
        };
        let shape = metadata
            .get("shape")
            .map(|shape| shape_from_name(shape).0)
            .unwrap_or(Shape::Cylinder);
        let mut parsed = ParsedNode {
            id,
            label,
            shape,
            explicit: true,
            metadata,
        };
        parsed
            .metadata
            .entry("af_kind".to_owned())
            .or_insert_with(|| "connector".to_owned());
        upsert_node(scene, parsed, scopes, line_no, map.as_deref_mut());
        return Some(());
    }
    if statement.starts_with("classDef ")
        || statement.starts_with("class ")
        || statement.starts_with("style ")
        || statement.starts_with("linkStyle ")
        || statement.starts_with("click ")
    {
        scene.directives.push(statement.to_owned());
        return Some(());
    }
    if find_agent_link(statement, 0).is_some() {
        parse_chain(statement, line_no, scene, scopes, map)?;
        return Some(());
    }
    let (head, metadata) = split_metadata(statement);
    let head = head.trim();
    if metadata.is_empty() {
        let parsed = parse_node_declaration(statement)?;
        upsert_node(scene, parsed, scopes, line_no, map.as_deref_mut());
        return Some(());
    }
    if is_simple_id(head) {
        if let Some(group) = scene.groups.iter_mut().find(|group| group.id == head) {
            group.metadata.extend(metadata);
            if let Some(map) = map.as_deref_mut() {
                map.groups
                    .entry(group.id.clone())
                    .or_default()
                    .push(line_no);
            }
            return Some(());
        }
        if let Some(node) = scene.nodes.iter_mut().find(|node| node.id == head) {
            let label_override = metadata
                .get("label")
                .filter(|value| !unquote(value).is_empty())
                .map(|value| agent_label(unquote(value), &metadata, true));
            let label_type = metadata.get("labelType").cloned();
            node.metadata.extend(metadata);
            if let Some(label) = label_override {
                node.label = label;
            } else if let Some(kind) = label_type {
                let mut hint = BTreeMap::new();
                hint.insert("labelType".to_owned(), kind);
                node.label = agent_label(node.label.clone(), &hint, false);
            }
            if let Some(shape) = node.metadata.get("shape") {
                let (shape, kind) = shape_from_name(shape);
                node.shape = shape;
                node.metadata.insert("af_kind".to_owned(), kind.to_owned());
            }
            if let Some(map) = map.as_deref_mut() {
                map.extra_nodes
                    .entry(node.id.clone())
                    .or_default()
                    .push(line_no);
            }
            return Some(());
        }
    }
    let parsed = parse_node_declaration(statement)?;
    upsert_node(scene, parsed, scopes, line_no, map);
    Some(())
}

fn strip_keyword<'a>(statement: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = statement.strip_prefix(keyword)?;
    (rest.is_empty() || rest.starts_with(char::is_whitespace)).then_some(rest.trim_start())
}

fn parse_node_declaration(raw: &str) -> Option<ParsedNode> {
    let (head, metadata) = split_metadata(raw);
    let head = head.trim();
    let (id, label, parsed_shape) = parse_node_part(head)?;
    let explicit = head_follows_shape(head)
        || metadata.contains_key("shape")
        || metadata.contains_key("label");
    let (shape, kind) = match metadata.get("shape") {
        Some(name) => {
            let (shape, kind) = shape_from_name(name);
            (shape, kind.to_owned())
        }
        None => {
            let shape =
                if parsed_shape == Shape::Rectangle && head.find(['[', '(', '{', '>']).is_none() {
                    Shape::RoundRect
                } else {
                    parsed_shape
                };
            let kind = infer_kind(shape).to_owned();
            (shape, kind)
        }
    };
    let has_metadata_label = metadata
        .get("label")
        .is_some_and(|value| !unquote(value).is_empty());
    let label = if has_metadata_label {
        agent_label(unquote(metadata.get("label").unwrap()), &metadata, true)
    } else {
        agent_label(label, &metadata, false)
    };
    let mut metadata = metadata;
    if explicit || !metadata.is_empty() {
        metadata.insert("af_kind".to_owned(), kind.clone());
        if !head_follows_shape(head) {
            metadata
                .entry("shape".to_owned())
                .or_insert_with(|| kind.clone());
        }
    }
    Some(ParsedNode {
        id,
        label,
        shape,
        explicit,
        metadata,
    })
}

fn head_follows_shape(head: &str) -> bool {
    head.find(['[', '(', '{', '>']).is_some()
}

fn parse_node_part(raw: &str) -> Option<(String, String, Shape)> {
    let (raw, _) = raw
        .split_once(":::")
        .map_or((raw, ""), |(node, classes)| (node, classes));
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let cut = raw.find(['[', '(', '{', '>', '<']).unwrap_or(raw.len());
    let id = raw[..cut].trim();
    if id.is_empty() {
        return None;
    }
    if cut == raw.len() {
        return Some((id.to_owned(), id.to_owned(), Shape::RoundRect));
    }
    let suffix = &raw[cut..];
    let (shape, inner) = super::node_suffix(suffix);
    let label = unquote(inner.trim());
    Some((
        id.to_owned(),
        if label.is_empty() {
            id.to_owned()
        } else {
            label
        },
        shape,
    ))
}

fn shape_from_name(name: &str) -> (Shape, &'static str) {
    let lower = name.trim().to_ascii_lowercase();
    match lower.as_str() {
        "task" | "roundedrect" => (Shape::RoundRect, "task"),
        "tool" | "subroutine" => (Shape::Subroutine, "tool"),
        "input" | "lean-right" | "lean-r" | "parallelogram" => (Shape::Parallelogram, "input"),
        "decision" | "diamond" => (Shape::Diamond, "decision"),
        "refdoc" | "lin-doc" => (Shape::Rectangle, "refdoc"),
        "action" | "hexagon" => (Shape::Hexagon, "action"),
        "connector" => (Shape::Cylinder, "connector"),
        _ => {
            let shape = super::node_shape(&lower);
            (shape, infer_kind(shape))
        }
    }
}

fn infer_kind(shape: Shape) -> &'static str {
    match shape {
        Shape::Subroutine => "tool",
        Shape::Diamond => "decision",
        Shape::Hexagon => "action",
        Shape::Parallelogram | Shape::ParallelogramAlt => "input",
        Shape::Cylinder => "connector",
        _ => "task",
    }
}

fn split_metadata(raw: &str) -> (String, BTreeMap<String, String>) {
    let chars: Vec<char> = raw.chars().collect();
    let mut quote: Option<char> = None;
    let mut at = None;
    let mut index = 0;
    while index + 1 < chars.len() {
        let ch = chars[index];
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            index += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            index += 1;
            continue;
        }
        if ch == '@' && chars[index + 1] == '{' {
            at = Some(index);
            break;
        }
        index += 1;
    }
    let Some(at) = at else {
        return (raw.trim().to_owned(), BTreeMap::new());
    };
    let head: String = chars[..at].iter().collect();
    let rest: String = chars[at + 2..].iter().collect();
    let body = rest.trim();
    let body = body.strip_suffix('}').unwrap_or(body);
    (head.trim().to_owned(), parse_metadata_body(body))
}

fn parse_metadata_body(body: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for part in split_meta_parts(body) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let Some(colon) = find_top_char(part, ':') else {
            continue;
        };
        let key = clean_metadata_key(&part[..colon]);
        if key.is_empty() {
            continue;
        }
        let value = unquote(part[colon + 1..].trim());
        if value.is_empty() {
            continue;
        }
        out.insert(key, value);
    }
    out
}

fn split_meta_parts(text: &str) -> Vec<&str> {
    let mut parts = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (index, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' | '\n' if depth <= 0 => {
                parts.push(&text[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    parts.push(&text[start..]);
    parts
}

fn find_top_char(text: &str, wanted: char) -> Option<usize> {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (index, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            c if c == wanted && depth <= 0 => return Some(index),
            _ => {}
        }
    }
    None
}

fn clean_metadata_key(raw: &str) -> String {
    let raw = raw.trim().trim_matches(['"', '\'']);
    raw.split('.')
        .map(str::trim)
        .filter(|part| {
            !part.is_empty() && !matches!(*part, "__proto__" | "constructor" | "prototype")
        })
        .collect::<Vec<_>>()
        .join(".")
}

fn is_simple_id(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-'))
}

fn agent_label(text: String, metadata: &BTreeMap<String, String>, from_metadata: bool) -> String {
    let kind = metadata
        .get("labelType")
        .map(|value| value.trim().to_ascii_lowercase());
    match kind.as_deref() {
        Some("string" | "text") => text,
        Some("markdown") => clean_markdown_label(&text),
        _ if from_metadata => clean_markdown_label(&text),
        _ => text,
    }
}

fn clean_markdown_label(text: &str) -> String {
    text.replace("**", "")
        .replace('*', "")
        .replace("<br/>", "\n")
        .replace("<br>", "\n")
}

fn unquote(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1]
            .replace("\\\"", "\"")
            .replace("\\'", "'")
    } else {
        trimmed.to_owned()
    }
}

fn upsert_node(
    scene: &mut Scene,
    parsed: ParsedNode,
    scopes: &[Scope],
    line_no: usize,
    map: Option<&mut SourceMap>,
) {
    let id = parsed.id.clone();
    if let Some(map) = map {
        map.nodes.entry(id.clone()).or_insert(line_no);
    }
    let global_scope = scopes.iter().any(|scope| matches!(scope, Scope::Global));
    let existing = scene.nodes.iter_mut().find(|node| node.id == id);
    let mut is_global = global_scope;
    match existing {
        Some(node) => {
            if parsed.explicit {
                node.label = parsed.label;
                node.shape = parsed.shape;
            }
            node.metadata.extend(parsed.metadata);
            if global_scope {
                node.metadata
                    .insert("af_global".to_owned(), "true".to_owned());
            }
            is_global = is_global
                || node
                    .metadata
                    .get("af_global")
                    .is_some_and(|value| value == "true");
        }
        None => {
            let mut metadata = parsed.metadata;
            if !metadata.contains_key("af_kind") {
                metadata.insert("af_kind".to_owned(), infer_kind(parsed.shape).to_owned());
            }
            if global_scope {
                metadata.insert("af_global".to_owned(), "true".to_owned());
            }
            is_global = is_global
                || metadata
                    .get("af_global")
                    .is_some_and(|value| value == "true");
            scene.nodes.push(Node {
                id: id.clone(),
                label: parsed.label,
                shape: parsed.shape,
                classes: Vec::new(),
                metadata,
            });
        }
    }
    if is_global {
        for group in &mut scene.groups {
            group.members.retain(|member| member != &id);
        }
        return;
    }
    let group_ids: Vec<String> = scopes
        .iter()
        .filter_map(|scope| match scope {
            Scope::Group(id) => Some(id.clone()),
            Scope::Global => None,
        })
        .collect();
    for group_id in group_ids {
        if let Some(group) = scene.groups.iter_mut().find(|group| group.id == group_id)
            && !group.members.contains(&id)
        {
            group.members.push(id.clone());
        }
    }
}

fn find_agent_link(text: &str, from: usize) -> Option<AgentLink> {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (at, ch) in text.char_indices().skip_while(|&(at, _)| at < from) {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => {
                quote = Some(ch);
                continue;
            }
            '[' | '(' | '{' => {
                depth += 1;
                continue;
            }
            ']' | ')' | '}' => {
                depth -= 1;
                continue;
            }
            _ => {}
        }
        if depth > 0 {
            continue;
        }
        let rest = &text[at..];
        if rest.starts_with("-->") {
            return Some(AgentLink {
                start: at,
                end: at + 3,
                style: EdgeStyle::Solid,
                end_marker: End::Arrow,
                label: None,
            });
        }
        if rest.starts_with("--x") {
            return Some(AgentLink {
                start: at,
                end: at + 3,
                style: EdgeStyle::Solid,
                end_marker: End::Cross,
                label: None,
            });
        }
        if rest.starts_with("-.-") {
            return Some(AgentLink {
                start: at,
                end: at + 3,
                style: EdgeStyle::Dotted,
                end_marker: End::None,
                label: None,
            });
        }
        if rest.starts_with("--") {
            let after = &text[at + 2..];
            let candidates = [
                after.find("-->").map(|pos| (pos, "-->", End::Arrow)),
                after.find("--x").map(|pos| (pos, "--x", End::Cross)),
            ];
            let best = candidates
                .into_iter()
                .flatten()
                .min_by_key(|&(pos, ..)| pos);
            if let Some((pos, token, end_marker)) = best {
                let label = unquote(after[..pos].trim());
                return Some(AgentLink {
                    start: at,
                    end: at + 2 + pos + token.len(),
                    style: EdgeStyle::Solid,
                    end_marker,
                    label: (!label.is_empty()).then_some(label),
                });
            }
        }
    }
    None
}

fn parse_chain(
    statement: &str,
    line_no: usize,
    scene: &mut Scene,
    scopes: &[Scope],
    mut map: Option<&mut SourceMap>,
) -> Option<()> {
    let mut cursor = 0;
    let mut previous: Vec<String> = Vec::new();
    let mut pending: Option<AgentLink> = None;
    loop {
        let link = find_agent_link(statement, cursor);
        let end = link.as_ref().map_or(statement.len(), |link| link.start);
        let segment = statement[cursor..end].trim();
        let current = parse_node_group(segment, line_no, scene, scopes, map.as_deref_mut())?;
        if let Some(link) = pending.take() {
            for from in &previous {
                for to in &current {
                    scene.edges.push(Edge {
                        from: from.clone(),
                        to: to.clone(),
                        label: link.label.clone(),
                        style: link.style,
                        start: End::None,
                        end: link.end_marker,
                        metadata: std::collections::BTreeMap::new(),
                    });
                    if let Some(map) = map.as_deref_mut() {
                        map.edges.push(line_no);
                    }
                }
            }
        }
        previous = current;
        let Some(link) = link else {
            break;
        };
        cursor = link.end;
        pending = Some(link);
    }
    Some(())
}

fn parse_node_group(
    segment: &str,
    line_no: usize,
    scene: &mut Scene,
    scopes: &[Scope],
    mut map: Option<&mut SourceMap>,
) -> Option<Vec<String>> {
    let mut ids = Vec::new();
    for part in split_top_amp(segment) {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (head, metadata) = split_metadata(part);
        let head = head.trim();
        if metadata.is_empty()
            && is_simple_id(head)
            && scene.groups.iter().any(|group| group.id == head)
        {
            if let Some(map) = map.as_deref_mut() {
                map.nodes.entry(head.to_owned()).or_insert(line_no);
            }
            if !ids.iter().any(|id| id == head) {
                ids.push(head.to_owned());
            }
            continue;
        }
        let parsed = parse_node_declaration(part)?;
        let id = parsed.id.clone();
        upsert_node(scene, parsed, scopes, line_no, map.as_deref_mut());
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    (!ids.is_empty()).then_some(ids)
}

fn split_top_amp(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (index, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '(' | '{' => depth += 1,
            ']' | ')' | '}' => depth -= 1,
            '&' if depth <= 0 => {
                out.push(&text[start..index]);
                start = index + 1;
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

fn finalize(scene: &mut Scene, map: Option<&mut SourceMap>) {
    let mut edge_lines = map.as_ref().map(|map| map.edges.clone());
    let global_ids: BTreeSet<String> = scene
        .nodes
        .iter()
        .filter(|node| {
            node.metadata
                .get("af_global")
                .is_some_and(|value| value == "true")
        })
        .map(|node| node.id.clone())
        .collect();
    for group in &mut scene.groups {
        group.members.retain(|member| !global_ids.contains(member));
    }
    while let Some(index) = scene.groups.iter().position(|group| {
        group
            .metadata
            .get("view")
            .is_some_and(|value| value.eq_ignore_ascii_case("collapsed"))
    }) {
        let collapsed = scene.groups.remove(index);
        let group_id = collapsed.id.clone();
        let parent = collapsed.parent.clone();
        let mut group_ids = vec![group_id.clone()];
        loop {
            let mut added = false;
            for group in &scene.groups {
                if let Some(parent_id) = &group.parent
                    && group_ids.contains(parent_id)
                    && !group_ids.contains(&group.id)
                {
                    group_ids.push(group.id.clone());
                    added = true;
                }
            }
            if !added {
                break;
            }
        }
        let mut members = BTreeSet::new();
        for group in &scene.groups {
            if group_ids.contains(&group.id) {
                members.extend(group.members.iter().cloned());
            }
        }
        members.extend(collapsed.members.iter().cloned());
        let count = members
            .iter()
            .filter(|member| scene.nodes.iter().any(|node| &node.id == *member))
            .count();
        let mut metadata = collapsed.metadata;
        metadata.retain(|key, _| key != "view");
        metadata.insert("af_kind".to_owned(), "collapsed".to_owned());
        metadata.insert("af_count".to_owned(), count.to_string());
        let map = |id: &str| -> String {
            if members.contains(id) || group_ids.iter().any(|group| group == id) {
                group_id.clone()
            } else {
                id.to_owned()
            }
        };
        let mut edges = Vec::new();
        let mut kept_lines = Vec::new();
        for (edge_index, edge) in scene.edges.iter().enumerate() {
            let from = map(&edge.from);
            let to = map(&edge.to);
            if from == to {
                continue;
            }
            let mut next = edge.clone();
            next.from = from;
            next.to = to;
            if !edges.iter().any(|existing: &Edge| {
                existing.from == next.from
                    && existing.to == next.to
                    && existing.label == next.label
                    && existing.style == next.style
                    && existing.end == next.end
            }) {
                edges.push(next);
                if let Some(lines) = &edge_lines {
                    kept_lines.push(lines.get(edge_index).copied().unwrap_or(0));
                }
            }
        }
        scene.edges = edges;
        if let Some(lines) = &mut edge_lines {
            *lines = kept_lines;
        }
        scene.nodes.retain(|node| !members.contains(&node.id));
        scene.groups.retain(|group| !group_ids.contains(&group.id));
        if let Some(parent_id) = &parent
            && let Some(parent_group) = scene.groups.iter_mut().find(|group| &group.id == parent_id)
            && !parent_group.members.contains(&group_id)
        {
            parent_group.members.push(group_id.clone());
        }
        scene.nodes.push(Node {
            id: group_id,
            label: collapsed.label,
            shape: Shape::RoundRect,
            classes: Vec::new(),
            metadata,
        });
    }
    let node_ids: BTreeSet<String> = scene.nodes.iter().map(|node| node.id.clone()).collect();
    for group in &mut scene.groups {
        group.members.retain(|member| node_ids.contains(member));
    }
    if let Some(map) = map
        && let Some(lines) = edge_lines
    {
        map.edges = lines;
    }
}

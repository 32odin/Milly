//! Wardley map parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Scene, SourceMap, Wardley, WardleyAnnotation, WardleyForce,
    WardleyLink, WardleyLinkKind, WardleyNode, WardleyNodeKind, WardleyNote, WardleyPipelineItem,
    WardleyStage,
};

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, source_map: &mut SourceMap) -> Option<Scene> {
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
    if !matches!(key.as_str(), "wardley" | "wardley-beta") {
        return None;
    }
    let mut map = Wardley {
        size: None,
        nodes: Vec::new(),
        links: Vec::new(),
        notes: Vec::new(),
        annotation_box: None,
        annotations: Vec::new(),
        forces: Vec::new(),
        stages: Vec::new(),
    };
    let mut title = metadata.get("title").cloned();
    let mut pending_evolves: Vec<(String, f64)> = Vec::new();
    let mut pending_trends: Vec<(String, f64, f64)> = Vec::new();
    let lines: Vec<(usize, String)> = body[header_index + 1..]
        .iter()
        .enumerate()
        .map(|(offset, line)| {
            (
                start + header_index + 1 + offset,
                strip_comment(line).to_owned(),
            )
        })
        .filter(|(_, line)| !line.trim().is_empty())
        .collect();
    let mut index = 0;
    while index < lines.len() {
        let (line_no, text) = &lines[index];
        let line_no = *line_no;
        let line = text.trim();
        index += 1;
        if let Some(rest) = line.strip_prefix("title ") {
            title = Some(unquote(rest));
            continue;
        }
        if let Some(rest) = line.strip_prefix("size ") {
            if let Some(pair) = bracket_pair(rest) {
                map.size = Some(pair);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("evolution ") {
            for stage in rest.split("->") {
                let stage = stage.trim();
                if stage.is_empty() {
                    continue;
                }
                let (stage, boundary) = if let Some((name, value)) = stage.rsplit_once('@')
                    && let Ok(boundary) = value.trim().parse::<f64>()
                {
                    (name.trim(), Some(boundary))
                } else {
                    (stage, None)
                };
                let (label, dual) = stage
                    .split_once(" / ")
                    .map_or((stage.trim(), None), |(primary, secondary)| {
                        (primary.trim(), Some(secondary.trim().to_owned()))
                    });
                map.stages.push(WardleyStage {
                    label: label.to_owned(),
                    dual,
                    boundary,
                });
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("anchor ") {
            if let Some(node) = parse_node(rest, WardleyNodeKind::Anchor) {
                source_map.nodes.insert(node.name.clone(), line_no);
                map.nodes.push(node);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("component ") {
            if let Some(node) = parse_node(rest, WardleyNodeKind::Component) {
                source_map.nodes.insert(node.name.clone(), line_no);
                map.nodes.push(node);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("pipeline ") {
            let parent = rest.trim_end().trim_end_matches('{').trim();
            let parent = unquote(parent);
            let mut pipeline = Vec::new();
            while index < lines.len() {
                let child_line = lines[index].1.trim();
                index += 1;
                if child_line == "}" {
                    break;
                }
                if let Some(rest) = child_line.strip_prefix("component ")
                    && let Some(item) = parse_pipeline_item(rest)
                {
                    pipeline.push(item);
                }
            }
            if let Some(node) = map.nodes.iter_mut().find(|node| node.name == parent) {
                node.pipeline.extend(pipeline);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("evolve ") {
            if let Some((name, target)) = parse_evolve(rest) {
                if let Some(node) = map.nodes.iter_mut().find(|node| node.name == name) {
                    node.evolved_to = Some(target);
                } else {
                    pending_evolves.push((name, target));
                }
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("note ") {
            if let Some(note) = parse_note(rest) {
                map.notes.push(note);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("annotations ") {
            if let Some(pair) = bracket_pair(rest) {
                map.annotation_box = Some(pair);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("annotation ") {
            if let Some(annotation) = parse_annotation(rest) {
                map.annotations.push(annotation);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("accelerator ") {
            if let Some(force) = parse_force(rest, true) {
                map.forces.push(force);
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("deaccelerator ") {
            if let Some(force) = parse_force(rest, false) {
                map.forces.push(force);
            }
            continue;
        }
        if let Some((name, x, y)) = parse_trend(line) {
            if let Some(node) = map.nodes.iter_mut().find(|node| node.name == name) {
                node.trend = Some((x, y));
            } else {
                pending_trends.push((name, x, y));
            }
            continue;
        }
        if let Some(link) = parse_link(line) {
            map.links.push(link);
            source_map.edges.push(line_no);
        }
    }
    for (name, target) in pending_evolves {
        if let Some(node) = map.nodes.iter_mut().find(|node| node.name == name) {
            node.evolved_to = Some(target);
        }
    }
    for (name, x, y) in pending_trends {
        if let Some(node) = map.nodes.iter_mut().find(|node| node.name == name) {
            node.trend = Some((x, y));
        }
    }
    Some(Scene {
        family: "wardley".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives: Vec::new(),
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Wardley(map)),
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
            return line[..at].trim_end();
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

fn bracket_pair(text: &str) -> Option<(f64, f64)> {
    let open = text.find('[')?;
    let close = text[open + 1..].find(']')? + open + 1;
    let inner = &text[open + 1..close];
    let (a, b) = inner.split_once(',')?;
    Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
}

fn find_bracket(text: &str) -> Option<(usize, usize)> {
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
            let close = text[at + 1..].find(']')? + at + 1;
            return Some((at, close));
        }
    }
    None
}

fn parse_node(rest: &str, kind: WardleyNodeKind) -> Option<WardleyNode> {
    let (open, close) = find_bracket(rest)?;
    let name = unquote(&rest[..open]);
    let inner = &rest[open + 1..close];
    let (visibility, evolution) = inner.split_once(',')?;
    let visibility = visibility.trim().parse().ok()?;
    let evolution = evolution.trim().parse().ok()?;
    let tail = &rest[close + 1..];
    let mut label_offset = None;
    let mut decorators = Vec::new();
    let mut cursor = 0usize;
    let tail_quoted = |text: &str, at: usize| {
        let mut quoted = false;
        for (index, ch) in text[..at].char_indices() {
            if ch == '"' {
                quoted = !quoted;
            }
            let _ = index;
        }
        quoted
    };
    while cursor < tail.len() {
        let rest_tail = tail[cursor..].trim_start();
        if rest_tail.is_empty() {
            break;
        }
        let skipped = tail[cursor..].len() - rest_tail.len();
        let at = cursor + skipped;
        if rest_tail.starts_with("label") && !tail_quoted(tail, at) {
            let after = rest_tail[5..].trim_start();
            if let Some((dx, dy)) = bracket_pair(after) {
                label_offset = Some((dx, dy));
                if let Some(close) = after.find(']') {
                    cursor = at + 5 + (rest_tail[5..].len() - after.len()) + close + 1;
                    continue;
                }
            }
        }
        if let Some(after_open) = rest_tail.strip_prefix('(')
            && let Some(close) = after_open.find(')')
        {
            decorators.push(after_open[..close].trim().to_ascii_lowercase());
            cursor = at + 1 + close + 1;
            continue;
        }
        break;
    }
    Some(WardleyNode {
        name,
        kind,
        visibility,
        evolution,
        label_offset,
        decorators,
        evolved_to: None,
        trend: None,
        pipeline: Vec::new(),
    })
}

fn parse_trend(line: &str) -> Option<(String, f64, f64)> {
    let at = line.find("-.-")?;
    if line[at + 3..].trim_start().starts_with('>') {
        return None;
    }
    let name = unquote(line[..at].trim());
    if name.is_empty() {
        return None;
    }
    let rest = line[at + 3..].trim();
    let close = rest.find(')')?;
    let open = rest.find('(')?;
    if close <= open {
        return None;
    }
    let (x, y) = rest[open + 1..close].split_once(',')?;
    let x = x.trim().parse::<f64>().ok()?;
    let y = y.trim().parse::<f64>().ok()?;
    (x.is_finite() && y.is_finite()).then_some((name, x, y))
}

fn parse_pipeline_item(rest: &str) -> Option<WardleyPipelineItem> {
    let (open, close) = find_bracket(rest)?;
    let name = unquote(&rest[..open]);
    let evolution = rest[open + 1..close].trim().parse().ok()?;
    Some(WardleyPipelineItem { name, evolution })
}

fn parse_evolve(rest: &str) -> Option<(String, f64)> {
    let rest = rest.trim();
    let split = rest.rfind(char::is_whitespace)?;
    let name = unquote(&rest[..split]);
    let target = rest[split..].trim().parse().ok()?;
    Some((name, target))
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
            let value = text[1..end].replace("\\\"", "\"");
            return Some((value, &text[end + 1..]));
        }
    }
    None
}

fn parse_note(rest: &str) -> Option<WardleyNote> {
    let (text, after) = parse_quoted(rest)?;
    let (visibility, evolution) = bracket_pair(after)?;
    Some(WardleyNote {
        text,
        visibility,
        evolution,
    })
}

fn parse_annotation(rest: &str) -> Option<WardleyAnnotation> {
    let comma = rest.find(',')?;
    let number = rest[..comma].trim().parse().ok()?;
    let after = &rest[comma + 1..];
    let (open, close) = find_bracket(after)?;
    if open != 0 {
        return None;
    }
    let (visibility, evolution) = bracket_pair(&after[..=close])?;
    let (text, _) = parse_quoted(&after[close + 1..])?;
    Some(WardleyAnnotation {
        number,
        visibility,
        evolution,
        text,
    })
}

fn parse_force(rest: &str, accelerator: bool) -> Option<WardleyForce> {
    let (label, after) = parse_quoted(rest)?;
    let (visibility, evolution) = bracket_pair(after)?;
    Some(WardleyForce {
        label,
        visibility,
        evolution,
        accelerator,
    })
}

fn parse_link(line: &str) -> Option<WardleyLink> {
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
        if quoted {
            continue;
        }
        let rest = &line[at..];
        if rest.starts_with("-.->") {
            return build_link(line, at, 4, WardleyLinkKind::Dashed, None);
        }
        if rest.starts_with("-->") {
            return build_link(line, at, 3, WardleyLinkKind::Dependency, None);
        }
        if rest.starts_with("+<>") {
            return build_link(line, at, 3, WardleyLinkKind::FlowBoth, None);
        }
        if let Some(after) = rest.strip_prefix("+'") {
            let close = after.find('\'')?;
            let label = after[..close].trim().to_owned();
            let consumed = 2 + close + 1;
            if rest[consumed..].starts_with('>') {
                return build_link(
                    line,
                    at,
                    consumed + 1,
                    WardleyLinkKind::Flow,
                    (!label.is_empty()).then_some(label),
                );
            }
            continue;
        }
        if rest.starts_with("+>") {
            return build_link(line, at, 2, WardleyLinkKind::Flow, None);
        }
        if rest.starts_with("+<") {
            return build_link(line, at, 2, WardleyLinkKind::FlowReverse, None);
        }
        if rest.starts_with("->") {
            return build_link(line, at, 2, WardleyLinkKind::Dependency, None);
        }
    }
    None
}

fn build_link(
    line: &str,
    at: usize,
    consumed: usize,
    kind: WardleyLinkKind,
    label: Option<String>,
) -> Option<WardleyLink> {
    let from = unquote(line[..at].trim());
    let mut right = line[at + consumed..].trim();
    let mut label = label;
    if let Some((target, annotation)) = right.split_once(';') {
        right = target.trim();
        let annotation = unquote(annotation.trim());
        if !annotation.is_empty() {
            label = Some(annotation);
        }
    }
    let to = unquote(right);
    if from.is_empty() || to.is_empty() {
        return None;
    }
    Some(WardleyLink {
        from,
        to,
        kind,
        label,
    })
}

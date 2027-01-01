//! Event Modeling DSL parser (timeline frames, data blocks, inferred/explicit links).

use std::collections::{BTreeMap, BTreeSet};

use crate::{Direction, EventFrame, EventFrameKind, EventModel, FamilyModel, Scene, SourceMap};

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
    let front_start = lines
        .iter()
        .position(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("%%")
        })
        .unwrap_or(lines.len());
    if lines.get(front_start).map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(front_start + 1)
            .position(|line| line.trim() == "---")
            .map(|at| at + front_start + 1)
    {
        for line in &lines[front_start + 1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                metadata.insert(key.trim().to_owned(), unquote(value.trim()));
            }
        }
        start = end + 1;
    }
    let header_index = lines[start..]
        .iter()
        .position(|line| {
            let trimmed = line.trim();
            !trimmed.is_empty() && !trimmed.starts_with("%%")
        })
        .map(|at| at + start)?;
    let header = lines[header_index].trim();
    let keyword = header.split_whitespace().next()?.to_ascii_lowercase();
    if !matches!(keyword.as_str(), "eventmodeling" | "eventmodeling-beta") {
        return None;
    }
    let mut directives = Vec::new();
    let mut frames: Vec<EventFrame> = Vec::new();
    let mut frame_data_refs: Vec<Option<String>> = Vec::new();
    let mut data_blocks: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut seen_numbers = BTreeSet::new();
    let mut index = header_index + 1;
    while index < lines.len() {
        let line_no = index;
        let trimmed = lines[index].trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            if trimmed.starts_with("%%{") {
                directives.push(trimmed.to_owned());
            }
            index += 1;
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("data ") {
            let rest = rest.trim();
            let name_end = rest
                .find(|ch: char| ch.is_whitespace() || ch == '{')
                .unwrap_or(rest.len());
            let name = rest[..name_end].trim().to_owned();
            if name.is_empty() {
                return None;
            }
            let mut body = rest[name_end..].trim().to_owned();
            while !body.contains('}') && index + 1 < lines.len() {
                index += 1;
                body.push('\n');
                body.push_str(lines[index]);
            }
            let open = body.find('{')?;
            let close = body.rfind('}')?;
            if close <= open {
                return None;
            }
            let fields = parse_data_fields(&body[open + 1..close]);
            data_blocks.insert(name, fields);
            index += 1;
            continue;
        }
        let words: Vec<&str> = trimmed.split_whitespace().collect();
        if words.len() < 4 {
            return None;
        }
        let head = words[0].to_ascii_lowercase();
        let reset = match head.as_str() {
            "tf" | "timeframe" => false,
            "rf" | "resetframe" => true,
            _ => return None,
        };
        let number = normalize_number(words[1])?;
        if !seen_numbers.insert(number.clone()) {
            return None;
        }
        let kind = match words[2].to_ascii_lowercase().as_str() {
            "ui" => EventFrameKind::Ui,
            "pcr" | "processor" => EventFrameKind::Processor,
            "cmd" | "command" => EventFrameKind::Command,
            "rmo" | "readmodel" => EventFrameKind::ReadModel,
            "evt" | "event" => EventFrameKind::Event,
            _ => return None,
        };
        let name_token = words[3];
        let (namespace, name) = if let Some((namespace, name)) = name_token.split_once('.') {
            if namespace.is_empty() || name.is_empty() {
                return None;
            }
            (Some(namespace.to_owned()), format!("{namespace}.{name}"))
        } else {
            (None, name_token.to_owned())
        };
        let (_, data_part, rest) = extract_inline_data(trimmed)?;
        let refs = parse_refs(&rest);
        let data_ref = parse_data_ref(&rest);
        let data = if let Some(fields) = data_part {
            fields
        } else if let Some(block) = &data_ref {
            data_blocks.get(block).cloned().unwrap_or_default()
        } else {
            Vec::new()
        };
        frame_data_refs.push(data_ref);
        frames.push(EventFrame {
            number,
            kind,
            name,
            namespace,
            reset,
            data,
            refs,
        });
        map.items.push(line_no);
        index += 1;
    }
    for (frame, data_ref) in frames.iter_mut().zip(&frame_data_refs) {
        if frame.data.is_empty()
            && let Some(block) = data_ref
            && let Some(fields) = data_blocks.get(block)
        {
            frame.data = fields.clone();
        }
    }
    let swimlane_layout = metadata
        .get("layout")
        .is_some_and(|value| value.eq_ignore_ascii_case("swimlane"));
    Some(Scene {
        family: "eventmodeling".to_owned(),
        direction: Direction::LeftRight,
        title: metadata.get("title").cloned(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::EventModeling(EventModel {
            frames,
            data_blocks,
            swimlane_layout,
        })),
    })
}

fn normalize_number(word: &str) -> Option<String> {
    if word.is_empty() || !word.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let trimmed = word.trim_start_matches('0');
    Some(if trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    })
}

fn unquote(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.len() >= 2
        && ((trimmed.starts_with('"') && trimmed.ends_with('"'))
            || (trimmed.starts_with('\'') && trimmed.ends_with('\'')))
    {
        trimmed[1..trimmed.len() - 1].to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn parse_data_fields(body: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut start = 0usize;
    let mut quote: Option<char> = None;
    let mut escaped = false;
    let mut depth = 0i32;
    let push = |part: &str, fields: &mut Vec<String>| {
        let part = part.trim();
        if !part.is_empty() {
            fields.push(part.to_owned());
        }
    };
    for (at, ch) in body.char_indices() {
        if let Some(open) = quote {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '{' | '[' | '(' => depth += 1,
            '}' | ']' | ')' => depth -= 1,
            ',' if depth <= 0 => {
                push(&body[start..at], &mut fields);
                start = at + 1;
            }
            '\n' if depth <= 0 => {
                push(&body[start..at], &mut fields);
                start = at + 1;
            }
            _ => {}
        }
    }
    push(&body[start..], &mut fields);
    fields
}

fn extract_inline_data(line: &str) -> Option<(String, Option<Vec<String>>, String)> {
    let bytes = line.as_bytes();
    let mut quote: Option<u8> = None;
    let mut open = None;
    for (at, ch) in bytes.iter().enumerate() {
        if let Some(open_quote) = quote {
            if *ch == open_quote {
                quote = None;
            }
            continue;
        }
        if *ch == b'"' || *ch == b'\'' {
            quote = Some(*ch);
            continue;
        }
        if *ch == b'{' {
            open = Some(at);
            break;
        }
    }
    let Some(open) = open else {
        return Some((line.to_owned(), None, line.to_owned()));
    };
    let mut depth = 0i32;
    let mut quote: Option<u8> = None;
    let mut close = None;
    for (at, ch) in bytes.iter().enumerate().skip(open) {
        if let Some(open_quote) = quote {
            if *ch == open_quote {
                quote = None;
            }
            continue;
        }
        match *ch {
            b'"' | b'\'' => quote = Some(*ch),
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    close = Some(at);
                    break;
                }
            }
            _ => {}
        }
    }
    let close = close?;
    let before = line[..open].trim_end().to_owned();
    let fields = parse_data_fields(&line[open + 1..close]);
    let after = line[close + 1..].trim().to_owned();
    let rest = if after.is_empty() {
        before.clone()
    } else {
        format!("{before} {after}")
    };
    Some((line[..close + 1].to_owned(), Some(fields), rest))
}

fn parse_refs(rest: &str) -> Vec<String> {
    let mut refs = Vec::new();
    let mut cursor = 0;
    while let Some(at) = rest[cursor..].find("->>") {
        let start = cursor + at + 3;
        let tail = rest[start..].trim_start();
        let end = tail.find(char::is_whitespace).unwrap_or(tail.len());
        let raw = tail[..end].trim_matches(|ch: char| !ch.is_ascii_digit());
        if let Some(number) = normalize_number(raw) {
            refs.push(number);
        }
        cursor = start + (tail.len() - tail.trim_start().len()) + end;
        if cursor <= start || cursor >= rest.len() {
            break;
        }
    }
    refs
}

fn parse_data_ref(rest: &str) -> Option<String> {
    let open = rest.find("[[")?;
    let close = rest[open + 2..].find("]]")? + open + 2;
    Some(rest[open + 2..close].trim().to_owned())
}

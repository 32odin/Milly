//! JSON and YAML structural diagram parser (nested key-value cards).

use std::collections::{BTreeMap, BTreeSet};

use crate::layout::{data_child_path, data_index_path};
use crate::{DataDiagram, DataValue, Direction, FamilyModel, Scene, SourceMap};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Notation {
    Json,
    Yaml,
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_with_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_with_map(source, map)
}

fn parse_with_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let scene = parse_scene(source, map)?;
    if let Some(FamilyModel::Data(data)) = &scene.model {
        fill_missing_paths(&data.root, "$", None, &mut map.nodes);
    }
    Some(scene)
}

fn fill_missing_paths(
    value: &DataValue,
    path: &str,
    parent: Option<usize>,
    map: &mut BTreeMap<String, usize>,
) {
    let Some(line) = map.get(path).copied().or(parent) else {
        return;
    };
    map.entry(path.to_owned()).or_insert(line);
    match value {
        DataValue::Object(entries) => {
            for (key, child) in entries {
                let child_path = data_child_path(path, key);
                fill_missing_paths(child, &child_path, Some(line), map);
            }
        }
        DataValue::Array(items) => {
            for (index, child) in items.iter().enumerate() {
                let child_path = data_index_path(path, index);
                fill_missing_paths(child, &child_path, Some(line), map);
            }
        }
        DataValue::Scalar(_) => {}
    }
}

fn parse_scene(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut metadata = BTreeMap::new();
    let mut start = 0;
    let first = lines
        .iter()
        .position(|line| !line.trim().starts_with("%%"))
        .unwrap_or(lines.len());
    if lines.get(first).map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(first + 1)
            .position(|line| line.trim() == "---")
            .map(|at| at + first + 1)
    {
        for line in &lines[first + 1..end] {
            if let Some((key, value)) = line.trim().split_once(':') {
                let key = key.trim();
                let value = unquote(value.trim());
                if !key.is_empty()
                    && !value.is_empty()
                    && !matches!(key, "config" | "json" | "yaml")
                {
                    metadata.insert(key.to_owned(), value);
                }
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
    let notation = match keyword.as_str() {
        "json" | "json-beta" => Notation::Json,
        "yaml" | "yaml-beta" => Notation::Yaml,
        _ => return None,
    };
    let body: Vec<&str> = lines[header_index + 1..].to_vec();
    let mut direction = Direction::LeftRight;
    let mut directives = Vec::new();
    let mut class_defs: BTreeMap<String, usize> = BTreeMap::new();
    let mut hues: BTreeMap<String, usize> = BTreeMap::new();
    let mut collapsed = BTreeSet::new();
    let mut next_hue = 0usize;
    let apply_statement = |statement: &str,
                           direction: &mut Direction,
                           hues: &mut BTreeMap<String, usize>,
                           collapsed: &mut BTreeSet<String>,
                           class_defs: &mut BTreeMap<String, usize>,
                           next_hue: &mut usize|
     -> bool {
        let statement = statement.trim();
        if statement.is_empty() {
            return true;
        }
        if let Some(rest) = statement.strip_prefix("direction ") {
            *direction = parse_direction(rest.split_whitespace().next());
            return true;
        }
        if let Some(rest) = statement.strip_prefix("classDef ") {
            let mut parts = rest.split_whitespace();
            if let Some(name) = parts.next() {
                let hue = semantic_hue(name).unwrap_or(*next_hue);
                class_defs.entry(name.to_owned()).or_insert(hue);
                *next_hue += 1;
            }
            return true;
        }
        if let Some(rest) = statement.strip_prefix("class ") {
            let Some((names, class)) = split_last_top_word(rest) else {
                return true;
            };
            let hue = class_defs
                .get(class)
                .copied()
                .or_else(|| semantic_hue(class))
                .unwrap_or(*next_hue);
            for path in split_top(names) {
                let path = path.trim();
                if !path.is_empty() {
                    hues.insert(path.to_owned(), hue);
                }
            }
            return true;
        }
        if let Some(rest) = statement.strip_prefix("style ") {
            let (path, _) = split_first_top_word(rest);
            if !path.is_empty() {
                let hue = semantic_hue(path).unwrap_or(*next_hue);
                hues.entry(path.to_owned()).or_insert(hue);
                *next_hue += 1;
            }
            return true;
        }
        if let Some(at) = statement.find("@{") {
            let path = statement[..at].trim();
            let body = statement[at + 2..].trim_end_matches('}');
            for part in body.split([',', '\n']) {
                if let Some((key, value)) = part.split_once(':')
                    && key.trim() == "view"
                {
                    let value = unquote(value.trim());
                    if value.eq_ignore_ascii_case("collapsed") {
                        collapsed.insert(path.to_owned());
                    } else if value.eq_ignore_ascii_case("expanded") {
                        collapsed.remove(path);
                    }
                }
            }
            return true;
        }
        false
    };
    match notation {
        Notation::Json => {
            let mut json_start = None;
            for (index, line) in body.iter().enumerate() {
                let trimmed = strip_comment(line).trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed.starts_with("%%{") {
                    directives.push(trimmed.to_owned());
                    continue;
                }
                if apply_statement(
                    trimmed,
                    &mut direction,
                    &mut hues,
                    &mut collapsed,
                    &mut class_defs,
                    &mut next_hue,
                ) {
                    continue;
                }
                if trimmed.starts_with('{') || trimmed.starts_with('[') {
                    json_start = Some(index);
                    break;
                }
            }
            let json_start = json_start?;
            let mut depth = 0i32;
            let mut quote: Option<char> = None;
            let mut escaped = false;
            let mut json_end = body.len();
            for (index, line) in body.iter().enumerate().skip(json_start) {
                for ch in line.chars() {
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
                        '"' => quote = Some('"'),
                        '{' | '[' => depth += 1,
                        '}' | ']' => depth -= 1,
                        _ => {}
                    }
                }
                if depth <= 0 {
                    json_end = index + 1;
                    break;
                }
            }
            for line in body.iter().skip(json_end) {
                let trimmed = strip_comment(line).trim();
                if trimmed.starts_with("%%{") {
                    directives.push(trimmed.to_owned());
                    continue;
                }
                apply_statement(
                    trimmed,
                    &mut direction,
                    &mut hues,
                    &mut collapsed,
                    &mut class_defs,
                    &mut next_hue,
                );
            }
            let text = body[json_start..json_end].join("\n");
            let root = parse_json(&text, header_index + 1 + json_start, &mut map.nodes)?;
            let collapse_depth = metadata
                .get("collapseDepth")
                .and_then(|value| value.parse().ok());
            Some(Scene {
                family: "json".to_owned(),
                direction,
                title: metadata.get("title").cloned(),
                metadata,
                directives,
                nodes: Vec::new(),
                edges: Vec::new(),
                groups: Vec::new(),
                styles: Vec::new(),
                class_defs: BTreeMap::new(),
                model: Some(FamilyModel::Data(DataDiagram {
                    root,
                    collapsed,
                    hues,
                    collapse_depth,
                })),
            })
        }
        Notation::Yaml => {
            let mut yaml_lines = Vec::new();
            for (body_index, line) in body.iter().enumerate() {
                let trimmed = strip_comment(line).trim();
                if trimmed.starts_with("%%{") {
                    directives.push(trimmed.to_owned());
                    continue;
                }
                let is_statement = !line.trim_start().starts_with(' ')
                    && apply_statement(
                        trimmed,
                        &mut direction,
                        &mut hues,
                        &mut collapsed,
                        &mut class_defs,
                        &mut next_hue,
                    );
                if is_statement {
                    continue;
                }
                if trimmed.is_empty() || trimmed == "---" || trimmed == "..." {
                    continue;
                }
                let expanded = line.replace('\t', "  ");
                let indent = expanded.chars().take_while(|ch| *ch == ' ').count();
                yaml_lines.push((
                    header_index + 1 + body_index,
                    indent,
                    expanded[indent..].trim_end().to_owned(),
                ));
            }
            let mut index = 0;
            let base = yaml_lines.first()?.1;
            let root_line = yaml_lines.first()?.0;
            map.nodes.entry("$".to_owned()).or_insert(root_line);
            let mut anchors = BTreeMap::new();
            let root = parse_yaml_block(
                &yaml_lines,
                &mut index,
                base,
                &mut anchors,
                "$",
                &mut map.nodes,
            )?;
            let collapse_depth = metadata
                .get("collapseDepth")
                .and_then(|value| value.parse().ok());
            Some(Scene {
                family: "yaml".to_owned(),
                direction,
                title: metadata.get("title").cloned(),
                metadata,
                directives,
                nodes: Vec::new(),
                edges: Vec::new(),
                groups: Vec::new(),
                styles: Vec::new(),
                class_defs: BTreeMap::new(),
                model: Some(FamilyModel::Data(DataDiagram {
                    root,
                    collapsed,
                    hues,
                    collapse_depth,
                })),
            })
        }
    }
}

fn semantic_hue(name: &str) -> Option<usize> {
    match name.to_ascii_lowercase().as_str() {
        "accent" | "blue" | "focus" => Some(0),
        "info" | "teal" => Some(1),
        "warning" | "amber" | "warn" => Some(2),
        "success" | "green" => Some(3),
        "idea" | "purple" => Some(4),
        "danger" | "red" | "error" => Some(5),
        _ => None,
    }
}

fn parse_direction(word: Option<&str>) -> Direction {
    match word.map(str::to_ascii_uppercase).as_deref() {
        Some("TB") | Some("TD") => Direction::TopDown,
        Some("BT") => Direction::BottomTop,
        Some("RL") => Direction::RightLeft,
        _ => Direction::LeftRight,
    }
}

fn strip_comment(line: &str) -> &str {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (at, ch) in line.char_indices() {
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
        if ch == '"' || ch == '\'' {
            quote = Some(ch);
            continue;
        }
        if ch == '#' && (at == 0 || line[..at].chars().last().is_some_and(char::is_whitespace)) {
            return &line[..at];
        }
        if ch == '#' && line[..at].trim().is_empty() {
            return &line[..at];
        }
    }
    line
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

struct JsonParser {
    chars: Vec<char>,
    pos: usize,
    line: usize,
    nodes: BTreeMap<String, usize>,
}

impl JsonParser {
    fn skip_ws(&mut self) {
        while let Some(ch) = self.chars.get(self.pos).copied() {
            if !ch.is_whitespace() {
                break;
            }
            if ch == '\n' {
                self.line += 1;
            }
            self.pos += 1;
        }
    }

    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<char> {
        let ch = self.peek()?;
        self.pos += 1;
        if ch == '\n' {
            self.line += 1;
        }
        Some(ch)
    }

    fn parse_hex4(&mut self) -> Option<u16> {
        let hex: String = (0..4).filter_map(|_| self.next()).collect();
        u16::from_str_radix(&hex, 16).ok()
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.next()? != '"' {
            return None;
        }
        let mut out = String::new();
        loop {
            let ch = self.next()?;
            match ch {
                '"' => return Some(out),
                '\\' => {
                    let escaped = self.next()?;
                    match escaped {
                        '"' | '\\' | '/' => out.push(escaped),
                        'n' => out.push('\n'),
                        'r' => out.push('\r'),
                        't' => out.push('\t'),
                        'b' => out.push('\u{0008}'),
                        'f' => out.push('\u{000c}'),
                        'u' => {
                            let high = self.parse_hex4()?;
                            let code = if (0xd800..=0xdbff).contains(&high) {
                                if self.next()? != '\\' || self.next()? != 'u' {
                                    return None;
                                }
                                let low = self.parse_hex4()?;
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return None;
                                }
                                0x10000
                                    + ((u32::from(high) - 0xd800) << 10)
                                    + (u32::from(low) - 0xdc00)
                            } else {
                                u32::from(high)
                            };
                            out.push(char::from_u32(code)?);
                        }
                        other => out.push(other),
                    }
                }
                other => out.push(other),
            }
        }
    }

    fn parse_value(&mut self, path: &str) -> Option<DataValue> {
        self.skip_ws();
        let line = self.line;
        self.nodes.entry(path.to_owned()).or_insert(line);
        match self.peek()? {
            '{' => {
                self.pos += 1;
                let mut entries = Vec::new();
                self.skip_ws();
                if self.peek() == Some('}') {
                    self.pos += 1;
                    return Some(DataValue::Object(entries));
                }
                loop {
                    self.skip_ws();
                    let key = self.parse_string()?;
                    let child_path = data_child_path(path, &key);
                    self.nodes.entry(child_path.clone()).or_insert(self.line);
                    self.skip_ws();
                    if self.next()? != ':' {
                        return None;
                    }
                    let value = self.parse_value(&child_path)?;
                    if let Some(existing) = entries.iter_mut().find(|(name, _)| *name == key) {
                        existing.1 = value;
                    } else {
                        entries.push((key, value));
                    }
                    self.skip_ws();
                    match self.next()? {
                        ',' => continue,
                        '}' => break,
                        _ => return None,
                    }
                }
                Some(DataValue::Object(entries))
            }
            '[' => {
                self.pos += 1;
                let mut items = Vec::new();
                self.skip_ws();
                if self.peek() == Some(']') {
                    self.pos += 1;
                    return Some(DataValue::Array(items));
                }
                loop {
                    let item_path = data_index_path(path, items.len());
                    items.push(self.parse_value(&item_path)?);
                    self.skip_ws();
                    match self.next()? {
                        ',' => continue,
                        ']' => break,
                        _ => return None,
                    }
                }
                Some(DataValue::Array(items))
            }
            '"' => Some(DataValue::Scalar(self.parse_string()?)),
            _ => {
                let start = self.pos;
                while self
                    .peek()
                    .is_some_and(|ch| !ch.is_whitespace() && !matches!(ch, ',' | '}' | ']'))
                {
                    self.pos += 1;
                }
                if start == self.pos {
                    return None;
                }
                let raw: String = self.chars[start..self.pos].iter().collect();
                let valid =
                    matches!(raw.as_str(), "true" | "false" | "null") || raw.parse::<f64>().is_ok();
                valid.then_some(DataValue::Scalar(raw))
            }
        }
    }
}

fn parse_json(
    text: &str,
    start_line: usize,
    map: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let mut parser = JsonParser {
        chars: text.chars().collect(),
        pos: 0,
        line: start_line,
        nodes: BTreeMap::new(),
    };
    let value = parser.parse_value("$")?;
    parser.skip_ws();
    if parser.pos != parser.chars.len() {
        return None;
    }
    map.extend(parser.nodes);
    Some(value)
}

type YamlLine = (usize, usize, String);

fn parse_yaml_block(
    lines: &[YamlLine],
    index: &mut usize,
    indent: usize,
    anchors: &mut BTreeMap<String, DataValue>,
    path: &str,
    nodes: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let (_, _, first) = lines.get(*index)?;
    if is_yaml_complex_key(first) || first.trim_start().starts_with('!') {
        return None;
    }
    if first == "-" || first.starts_with("- ") {
        parse_yaml_sequence(lines, index, indent, anchors, path, nodes)
    } else {
        parse_yaml_mapping(lines, index, indent, anchors, path, nodes)
    }
}

fn parse_yaml_sequence(
    lines: &[YamlLine],
    index: &mut usize,
    indent: usize,
    anchors: &mut BTreeMap<String, DataValue>,
    path: &str,
    nodes: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let mut items = Vec::new();
    while let Some((line_no, line_indent, content)) = lines.get(*index) {
        if *line_indent != indent || (content != "-" && !content.starts_with("- ")) {
            break;
        }
        let line_no = *line_no;
        let item_path = data_index_path(path, items.len());
        nodes.entry(item_path.clone()).or_insert(line_no);
        let rest = content
            .strip_prefix('-')
            .unwrap_or_default()
            .trim_start()
            .to_owned();
        *index += 1;
        if rest.is_empty() {
            if lines
                .get(*index)
                .is_some_and(|(_, next_indent, _)| *next_indent > indent)
            {
                let next_indent = lines[*index].1;
                items.push(parse_yaml_block(
                    lines,
                    index,
                    next_indent,
                    anchors,
                    &item_path,
                    nodes,
                )?);
            } else {
                items.push(DataValue::Scalar(String::new()));
            }
            continue;
        }
        if let Some(style) = block_scalar_style(&rest) {
            items.push(parse_yaml_block_scalar(lines, index, indent, style));
            continue;
        }
        let cleaned = strip_comment(&rest).trim().to_owned();
        if is_yaml_complex_key(&cleaned) || cleaned.starts_with('!') {
            return None;
        }
        if let Some((key, value_text)) = split_yaml_entry(&cleaned) {
            let mut entries = Vec::new();
            let mut merges = Vec::new();
            let key_path = data_child_path(&item_path, &key);
            nodes.entry(key_path.clone()).or_insert(line_no);
            let value = parse_yaml_value(
                lines,
                index,
                indent,
                &value_text,
                anchors,
                &key_path,
                line_no,
                nodes,
            )?;
            if key == "<<" {
                merges.push(value);
            } else {
                entries.push((key, value));
            }
            if lines.get(*index).is_some_and(|(_, next_indent, next)| {
                *next_indent > indent && !next.trim_start().starts_with('-')
            }) {
                let child_indent = lines[*index].1;
                if let DataValue::Object(more) =
                    parse_yaml_mapping(lines, index, child_indent, anchors, &item_path, nodes)?
                {
                    entries.extend(more);
                }
            }
            apply_yaml_merges(&mut entries, merges)?;
            items.push(DataValue::Object(entries));
        } else {
            items.push(parse_yaml_value(
                lines, index, indent, &cleaned, anchors, &item_path, line_no, nodes,
            )?);
        }
    }
    Some(DataValue::Array(items))
}

fn parse_yaml_mapping(
    lines: &[YamlLine],
    index: &mut usize,
    indent: usize,
    anchors: &mut BTreeMap<String, DataValue>,
    path: &str,
    nodes: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let mut entries = Vec::new();
    let mut merges = Vec::new();
    while let Some((line_no, line_indent, content)) = lines.get(*index) {
        if *line_indent != indent {
            break;
        }
        let content = strip_comment(content).trim();
        if content.is_empty() || content.starts_with('-') {
            break;
        }
        if is_yaml_complex_key(content) || content.starts_with('!') {
            return None;
        }
        let line_no = *line_no;
        let (key, value_text) = split_yaml_entry(content)?;
        *index += 1;
        let key_path = data_child_path(path, &key);
        nodes.entry(key_path.clone()).or_insert(line_no);
        let value = parse_yaml_value(
            lines,
            index,
            indent,
            &value_text,
            anchors,
            &key_path,
            line_no,
            nodes,
        )?;
        if key == "<<" {
            merges.push(value);
        } else {
            entries.push((key, value));
        }
    }
    apply_yaml_merges(&mut entries, merges)?;
    (!entries.is_empty()).then_some(DataValue::Object(entries))
}

fn is_yaml_complex_key(text: &str) -> bool {
    let trimmed = text.trim_start();
    trimmed == "?" || trimmed.starts_with("? ") || trimmed.starts_with("?\t")
}

fn apply_yaml_merges(entries: &mut Vec<(String, DataValue)>, merges: Vec<DataValue>) -> Option<()> {
    let mut merged = Vec::new();
    for value in merges {
        match value {
            DataValue::Object(pairs) => merged.push(pairs),
            DataValue::Array(items) => {
                for item in items {
                    let DataValue::Object(pairs) = item else {
                        return None;
                    };
                    merged.push(pairs);
                }
            }
            _ => return None,
        }
    }
    for pairs in merged {
        for (key, value) in pairs {
            if !entries.iter().any(|(existing, _)| existing == &key) {
                entries.push((key, value));
            }
        }
    }
    Some(())
}

fn block_scalar_style(text: &str) -> Option<char> {
    let trimmed = text.trim();
    let style = trimmed.chars().next()?;
    if !matches!(style, '|' | '>') {
        return None;
    }
    let rest = &trimmed[style.len_utf8()..];
    rest.chars()
        .all(|ch| matches!(ch, '+' | '-' | '1'..='9'))
        .then_some(style)
}

fn parse_yaml_block_scalar(
    lines: &[YamlLine],
    index: &mut usize,
    parent_indent: usize,
    style: char,
) -> DataValue {
    let Some(base) = lines
        .get(*index)
        .filter(|(_, line_indent, _)| *line_indent > parent_indent)
        .map(|(_, line_indent, _)| *line_indent)
    else {
        return DataValue::Scalar(String::new());
    };
    let mut parts = Vec::new();
    while let Some((_, line_indent, content)) = lines.get(*index) {
        if *line_indent < base {
            break;
        }
        parts.push(format!(
            "{}{}",
            " ".repeat(line_indent.saturating_sub(base)),
            content.trim_end()
        ));
        *index += 1;
    }
    let text = if style == '|' {
        parts.join("\n")
    } else {
        let mut folded = String::new();
        for (at, line) in parts.iter().enumerate() {
            if at > 0 {
                if line.is_empty() || parts[at - 1].is_empty() {
                    folded.push('\n');
                } else {
                    folded.push(' ');
                }
            }
            folded.push_str(line);
        }
        folded
    };
    DataValue::Scalar(text)
}

#[allow(clippy::too_many_arguments)]
fn parse_yaml_value(
    lines: &[YamlLine],
    index: &mut usize,
    parent_indent: usize,
    value_text: &str,
    anchors: &mut BTreeMap<String, DataValue>,
    path: &str,
    line_no: usize,
    nodes: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let mut text = value_text.trim();
    let mut anchor = None;
    if let Some(rest) = text.strip_prefix('&') {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let name = &rest[..end];
        if name.is_empty()
            || name
                .chars()
                .any(|ch| matches!(ch, '[' | ']' | '{' | '}' | ','))
        {
            return None;
        }
        anchor = Some(name.to_owned());
        text = rest[end..].trim();
    }
    if text.starts_with('!') {
        return None;
    }
    if let Some(alias) = text.strip_prefix('*') {
        let name = alias.trim();
        if anchor.is_some()
            || name.is_empty()
            || name
                .chars()
                .any(|ch| ch.is_whitespace() || matches!(ch, '[' | ']' | '{' | '}' | ','))
        {
            return None;
        }
        return anchors.get(name).cloned();
    }
    let value = if let Some(style) = block_scalar_style(text) {
        parse_yaml_block_scalar(lines, index, parent_indent, style)
    } else if text.is_empty() {
        if lines
            .get(*index)
            .is_some_and(|(_, next_indent, _)| *next_indent > parent_indent)
        {
            let next_indent = lines[*index].1;
            parse_yaml_block(lines, index, next_indent, anchors, path, nodes)?
        } else {
            DataValue::Object(Vec::new())
        }
    } else {
        parse_yaml_inline(text, anchors, path, line_no, nodes)?
    };
    if let Some(name) = anchor {
        anchors.insert(name, value.clone());
    }
    Some(value)
}

fn split_yaml_entry(text: &str) -> Option<(String, String)> {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (at, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ':' if depth <= 0 => {
                let raw_key = text[..at].trim();
                if raw_key.starts_with('!') || is_yaml_complex_key(raw_key) {
                    return None;
                }
                let key = unquote(raw_key);
                if key.is_empty() {
                    return None;
                }
                return Some((key, text[at + 1..].trim().to_owned()));
            }
            _ => {}
        }
    }
    None
}

fn parse_yaml_inline(
    text: &str,
    anchors: &mut BTreeMap<String, DataValue>,
    path: &str,
    line_no: usize,
    nodes: &mut BTreeMap<String, usize>,
) -> Option<DataValue> {
    let mut text = text.trim();
    let mut anchor = None;
    if let Some(rest) = text.strip_prefix('&') {
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        let name = &rest[..end];
        if name.is_empty()
            || name
                .chars()
                .any(|ch| matches!(ch, '[' | ']' | '{' | '}' | ','))
        {
            return None;
        }
        anchor = Some(name.to_owned());
        text = rest[end..].trim();
    }
    if text.starts_with('!') {
        return None;
    }
    if let Some(alias) = text.strip_prefix('*') {
        let name = alias.trim();
        if anchor.is_some()
            || name.is_empty()
            || name
                .chars()
                .any(|ch| ch.is_whitespace() || matches!(ch, '[' | ']' | '{' | '}' | ','))
        {
            return None;
        }
        return anchors.get(name).cloned();
    }
    let value = if text.starts_with('[') && text.ends_with(']') {
        let inner = &text[1..text.len() - 1];
        let mut items = Vec::new();
        for part in split_top(inner) {
            if !part.trim().is_empty() {
                let item_path = data_index_path(path, items.len());
                nodes.entry(item_path.clone()).or_insert(line_no);
                items.push(parse_yaml_inline(
                    part, anchors, &item_path, line_no, nodes,
                )?);
            }
        }
        DataValue::Array(items)
    } else if text.starts_with('{') && text.ends_with('}') {
        let inner = &text[1..text.len() - 1];
        let mut entries = Vec::new();
        for part in split_top(inner) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }
            if is_yaml_complex_key(part) || part.starts_with('!') {
                return None;
            }
            let (key, value) = split_yaml_entry(part)?;
            let key_path = data_child_path(path, &key);
            nodes.entry(key_path.clone()).or_insert(line_no);
            entries.push((
                key,
                parse_yaml_inline(&value, anchors, &key_path, line_no, nodes)?,
            ));
        }
        DataValue::Object(entries)
    } else {
        DataValue::Scalar(unquote(text))
    };
    if let Some(name) = anchor {
        anchors.insert(name, value.clone());
    }
    Some(value)
}

fn split_first_top_word(text: &str) -> (&str, &str) {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (at, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ch if ch.is_whitespace() && depth <= 0 => {
                return (text[..at].trim(), text[at..].trim());
            }
            _ => {}
        }
    }
    (text.trim(), "")
}

fn split_last_top_word(text: &str) -> Option<(&str, &str)> {
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    let mut last = None;
    for (at, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ch if ch.is_whitespace() && depth <= 0 => last = Some((at, ch.len_utf8())),
            _ => {}
        }
    }
    let (at, len) = last?;
    let before = text[..at].trim();
    let after = text[at + len..].trim();
    (!before.is_empty() && !after.is_empty()).then_some((before, after))
}

fn split_top(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quote: Option<char> = None;
    let mut depth = 0i32;
    for (at, ch) in text.char_indices() {
        if let Some(open) = quote {
            if ch == open {
                quote = None;
            }
            continue;
        }
        match ch {
            '"' | '\'' => quote = Some(ch),
            '[' | '{' => depth += 1,
            ']' | '}' => depth -= 1,
            ',' if depth <= 0 => {
                out.push(&text[start..at]);
                start = at + 1;
            }
            _ => {}
        }
    }
    out.push(&text[start..]);
    out
}

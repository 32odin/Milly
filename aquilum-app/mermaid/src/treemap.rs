//! Treemap parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Scene, SourceMap, Treemap, TreemapItem, color_hue};

#[derive(Default, Clone, Copy)]
struct TreemapStyle {
    hue: Option<usize>,
    stroke_hue: Option<usize>,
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
                let key = key.trim();
                let value = unquote(value.trim());
                if !key.is_empty() && !value.is_empty() && key != "config" {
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
    if !matches!(key.as_str(), "treemap" | "treemap-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut items: Vec<TreemapItem> = Vec::new();
    let mut item_classes: Vec<Vec<String>> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    let mut stack: Vec<(usize, usize)> = Vec::new();
    let mut class_defs: BTreeMap<String, TreemapStyle> = BTreeMap::new();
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
        if let Some(rest) = trimmed.strip_prefix("title ") {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default().trim_end_matches(';');
            if !name.is_empty() {
                class_defs.insert(name.to_owned(), parse_style_declarations(body));
            }
            continue;
        }
        let (main, classes) = split_classes(trimmed);
        let (name, value) = split_node(&main);
        if name.is_empty() {
            continue;
        }
        let indent = expanded.len() - expanded.trim_start().len();
        while stack.last().is_some_and(|&(level, _)| level >= indent) {
            stack.pop();
        }
        let index = items.len();
        items.push(TreemapItem {
            name,
            value,
            children: Vec::new(),
            hue: None,
            stroke_hue: None,
        });
        map.items.push(line_no);
        item_classes.push(classes);
        match stack.last() {
            Some(&(_, parent)) => items[parent].children.push(index),
            None => roots.push(index),
        }
        stack.push((indent, index));
    }
    for index in (0..items.len()).rev() {
        if !items[index].children.is_empty() {
            items[index].value = items[index]
                .children
                .iter()
                .map(|&child| items[child].value)
                .sum();
        }
        let style = item_classes[index]
            .iter()
            .filter_map(|class| class_defs.get(class))
            .copied()
            .fold(TreemapStyle::default(), |mut merged, style| {
                if style.hue.is_some() {
                    merged.hue = style.hue;
                }
                if style.stroke_hue.is_some() {
                    merged.stroke_hue = style.stroke_hue;
                }
                merged
            });
        items[index].hue = style.hue;
        items[index].stroke_hue = style.stroke_hue;
    }
    let number = |key: &str| {
        metadata
            .get(key)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite())
    };
    let padding = number("padding").filter(|value| *value >= 0.0);
    let diagram_padding = number("diagramPadding").filter(|value| *value >= 0.0);
    let border_width = number("borderWidth").filter(|value| *value >= 0.0);
    let value_font_size = number("valueFontSize").filter(|value| *value > 0.0);
    let label_font_size = number("labelFontSize").filter(|value| *value > 0.0);
    let node_width = number("nodeWidth").filter(|value| *value > 0.0);
    let node_height = number("nodeHeight").filter(|value| *value > 0.0);
    let show_values = metadata
        .get("showValues")
        .is_none_or(|value| !value.eq_ignore_ascii_case("false"));
    let value_format = metadata
        .get("valueFormat")
        .cloned()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| ",".to_owned());
    Some(Scene {
        family: "treemap".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Treemap(Treemap {
            items,
            roots,
            padding,
            diagram_padding,
            show_values,
            value_format,
            border_width,
            value_font_size,
            label_font_size,
            node_width,
            node_height,
        })),
    })
}

fn split_classes(line: &str) -> (String, Vec<String>) {
    let mut quoted = false;
    let mut at = None;
    for (index, ch) in line.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && line[index..].starts_with(":::") {
            at = Some(index);
            break;
        }
    }
    let Some(at) = at else {
        return (line.trim().to_owned(), Vec::new());
    };
    let main = line[..at].trim().to_owned();
    let classes = line[at + 3..]
        .trim()
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter(|class| !class.is_empty())
        .map(str::to_owned)
        .collect();
    (main, classes)
}

fn split_node(text: &str) -> (String, f64) {
    let mut quoted = false;
    let mut colon = None;
    for (index, ch) in text.char_indices() {
        if ch == '"' {
            quoted = !quoted;
            continue;
        }
        if !quoted && ch == ':' {
            colon = Some(index);
            break;
        }
    }
    match colon {
        Some(index) => {
            let name = unquote(text[..index].trim());
            let value = text[index + 1..]
                .trim()
                .parse::<f64>()
                .ok()
                .filter(|value| value.is_finite())
                .unwrap_or(0.0);
            (name, value)
        }
        None => (unquote(text.trim()), 0.0),
    }
}

fn parse_style_declarations(body: &str) -> TreemapStyle {
    let mut style = TreemapStyle::default();
    for part in body.split([',', ';']) {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        match key.trim().to_ascii_lowercase().as_str() {
            "fill" | "color" => {
                if style.hue.is_none() {
                    style.hue = color_hue(value);
                }
            }
            "stroke" => style.stroke_hue = color_hue(value),
            _ => {}
        }
    }
    style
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

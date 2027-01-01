//! Sankey diagram parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Sankey, SankeyLink, SankeyLinkColor, SankeyNode, Scene, SourceMap,
};

struct SaneFrontmatter {
    metadata: BTreeMap<String, String>,
    config: BTreeMap<String, String>,
}

fn read_frontmatter(lines: &[&str]) -> SaneFrontmatter {
    let mut metadata = BTreeMap::new();
    let mut config = BTreeMap::new();
    let mut parents: Vec<(usize, String)> = Vec::new();
    for line in lines {
        let text = line.trim();
        if text.is_empty() || text.starts_with('#') {
            continue;
        }
        let Some((key, raw)) = text.split_once(':') else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let key = key.trim();
        let value = unquote(raw.trim());
        while parents.last().is_some_and(|(level, _)| *level >= indent) {
            parents.pop();
        }
        if key.is_empty() {
            continue;
        }
        if value.is_empty() {
            parents.push((indent, key.to_owned()));
            continue;
        }
        let mut parts: Vec<&str> = parents.iter().map(|(_, part)| part.as_str()).collect();
        parts.push(key);
        let path = parts.join(".");
        if path.starts_with("config.") {
            config.insert(path, value);
        } else if path == "title" {
            metadata.insert("title".to_owned(), value);
        }
    }
    SaneFrontmatter { metadata, config }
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

fn css_color_hue(text: &str) -> Option<usize> {
    let value = unquote(text);
    if let Some(hue) = crate::color_hue(&value) {
        return Some(hue);
    }
    let lower = value.to_ascii_lowercase();
    let hex = match lower.as_str() {
        "black" => "#000000",
        "white" => "#ffffff",
        "red" => "#ff0000",
        "green" => "#008000",
        "blue" => "#0000ff",
        "yellow" => "#ffff00",
        "orange" => "#ffa500",
        "purple" => "#800080",
        "teal" => "#008080",
        "gray" | "grey" => "#808080",
        _ => {
            if let Some(inner) = lower
                .strip_prefix("rgb(")
                .and_then(|rest| rest.strip_suffix(')'))
            {
                let channels: Vec<f64> = inner
                    .split(',')
                    .filter_map(|part| part.trim().parse::<f64>().ok())
                    .map(|value| value.clamp(0.0, 255.0))
                    .collect();
                if channels.len() == 3 {
                    let hex = format!(
                        "#{:02x}{:02x}{:02x}",
                        channels[0].round() as u8,
                        channels[1].round() as u8,
                        channels[2].round() as u8
                    );
                    return crate::color_hue(&hex);
                }
            }
            return None;
        }
    };
    crate::color_hue(hex)
}

fn parse_csv_row(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    current.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                current.push(ch);
            }
        } else {
            match ch {
                '"' => quoted = true,
                ',' => {
                    fields.push(current.trim().to_owned());
                    current.clear();
                }
                _ => current.push(ch),
            }
        }
    }
    fields.push(current.trim().to_owned());
    fields
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut start = 0usize;
    let mut front = SaneFrontmatter {
        metadata: BTreeMap::new(),
        config: BTreeMap::new(),
    };
    if lines.first().map(|line| line.trim()) == Some("---")
        && let Some(end) = lines
            .iter()
            .skip(1)
            .position(|line| line.trim() == "---")
            .map(|at| at + 1)
    {
        front = read_frontmatter(&lines[1..end]);
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let keyword = body[header_index]
        .split_whitespace()
        .next()?
        .to_ascii_lowercase();
    if !matches!(keyword.as_str(), "sankey" | "sankey-beta") {
        return None;
    }
    let mut metadata = front.metadata;
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut nodes: Vec<SankeyNode> = Vec::new();
    let mut links: Vec<SankeyLink> = Vec::new();
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() {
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
        let cells = parse_csv_row(trimmed);
        if cells.len() != 3 {
            continue;
        }
        let source_name = cells[0].trim();
        let target_name = cells[1].trim();
        let Ok(value) = cells[2].trim().parse::<f64>() else {
            continue;
        };
        if source_name.is_empty()
            || target_name.is_empty()
            || source_name == target_name
            || !value.is_finite()
            || value <= 0.0
        {
            continue;
        }
        let mut index_of = |name: &str| {
            nodes
                .iter()
                .position(|node| node.name == name)
                .unwrap_or_else(|| {
                    nodes.push(SankeyNode {
                        name: name.to_owned(),
                        hue: None,
                    });
                    nodes.len() - 1
                })
        };
        let source = index_of(source_name);
        let target = index_of(target_name);
        map.nodes.entry(source_name.to_owned()).or_insert(line_no);
        map.nodes.entry(target_name.to_owned()).or_insert(line_no);
        links.push(SankeyLink {
            source,
            target,
            value,
        });
        map.edges.push(line_no);
    }
    let config = |key: &str| front.config.get(key).map(String::as_str);
    let number = |key: &str| {
        config(key)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite())
    };
    let flag = |key: &str, default: bool| {
        config(key).map_or(default, |value| {
            let value = value.trim().to_ascii_lowercase();
            !matches!(value.as_str(), "false" | "0" | "no" | "off")
        })
    };
    let node_colors: Vec<(String, usize)> = front
        .config
        .iter()
        .filter_map(|(key, value)| {
            let name = key.strip_prefix("config.sankey.nodeColors.")?;
            Some((unquote(name.trim()), css_color_hue(value)?))
        })
        .collect();
    for node in &mut nodes {
        node.hue = node_colors
            .iter()
            .find(|(name, _)| name == &node.name)
            .map(|(_, hue)| *hue);
    }
    let link_color = match config("config.sankey.linkColor")
        .map(|value| unquote(value).to_ascii_lowercase())
        .as_deref()
    {
        Some("source") => SankeyLinkColor::Source,
        Some("target") => SankeyLinkColor::Target,
        Some("gradient") | None => SankeyLinkColor::Gradient,
        Some(other) => css_color_hue(other)
            .map(SankeyLinkColor::Hue)
            .unwrap_or(SankeyLinkColor::Gradient),
    };
    let node_alignment = config("config.sankey.nodeAlignment")
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| matches!(value.as_str(), "justify" | "center" | "left" | "right"))
        .unwrap_or_else(|| "justify".to_owned());
    let label_style = config("config.sankey.labelStyle")
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| matches!(value.as_str(), "legacy" | "outlined"))
        .unwrap_or_else(|| "legacy".to_owned());
    Some(Scene {
        family: "sankey".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Sankey(Sankey {
            nodes,
            links,
            show_values: flag("config.sankey.showValues", true),
            width: number("config.sankey.width").filter(|value| *value > 0.0),
            height: number("config.sankey.height").filter(|value| *value > 0.0),
            link_color,
            node_alignment,
            label_style,
            node_width: number("config.sankey.nodeWidth").filter(|value| *value > 0.0),
            node_padding: number("config.sankey.nodePadding").filter(|value| *value >= 0.0),
        })),
    })
}

//! Pie chart parser for the neutral Next scene.

use std::collections::{BTreeMap, BTreeSet};

use crate::{Direction, FamilyModel, Pie, PieSlice, Scene, SourceMap};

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
    let words: Vec<&str> = header.split_whitespace().collect();
    if !words
        .first()
        .is_some_and(|word| word.eq_ignore_ascii_case("pie"))
    {
        return None;
    }
    let mut show_data = false;
    let mut title = metadata.get("title").cloned();
    let mut index = 1;
    if words
        .get(index)
        .is_some_and(|word| word.eq_ignore_ascii_case("showData"))
    {
        show_data = true;
        index += 1;
    }
    if words
        .get(index)
        .is_some_and(|word| word.eq_ignore_ascii_case("title"))
    {
        let rest = header[header.find("title").unwrap_or(0) + "title".len()..].trim();
        let value = unquote(rest);
        if !value.is_empty() {
            title = Some(value);
        }
    } else if words
        .get(index)
        .is_some_and(|word| word.eq_ignore_ascii_case("showdata"))
    {
        show_data = true;
    }
    let mut slices: Vec<PieSlice> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut directives = Vec::new();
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
        if trimmed.starts_with("accDescr") {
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
        let Some((label, value)) = trimmed.rsplit_once(':') else {
            continue;
        };
        let label = unquote(label.trim());
        let value = value.trim().trim_end_matches('%').trim();
        let Ok(value) = value.parse::<f64>() else {
            continue;
        };
        if label.is_empty() || !value.is_finite() || value <= 0.0 || !seen.insert(label.clone()) {
            continue;
        }
        slices.push(PieSlice { label, value });
        map.items.push(line_no);
    }
    let number = |key: &str| {
        metadata
            .get(key)
            .and_then(|value| value.trim().parse::<f64>().ok())
            .filter(|value| value.is_finite())
    };
    let text_position = number("textPosition").map(|value| value.clamp(0.0, 1.0));
    let donut_hole = number("donutHole").map(|value| value.clamp(0.0, 0.9));
    let legend_position = metadata
        .get("legendPosition")
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| {
            matches!(
                value.as_str(),
                "top" | "bottom" | "left" | "right" | "center"
            )
        })
        .unwrap_or_else(|| "right".to_owned());
    let highlight_slice = metadata
        .get("highlightSlice")
        .map(|value| unquote(value.trim()))
        .filter(|value| !value.is_empty() && value != "hover");
    Some(Scene {
        family: "pie".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Pie(Pie {
            slices,
            show_data,
            text_position,
            donut_hole,
            legend_position,
            highlight_slice,
        })),
    })
}

fn unquote(text: &str) -> String {
    let text = text.trim();
    if text.len() >= 2
        && ((text.starts_with('"') && text.ends_with('"'))
            || (text.starts_with('\'') && text.ends_with('\'')))
    {
        text[1..text.len() - 1].replace("\\\"", "\"")
    } else {
        text.to_owned()
    }
}

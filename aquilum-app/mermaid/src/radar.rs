//! Radar chart parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Radar, RadarAxis, RadarCurve, RadarValue, Scene, SourceMap, split_top,
};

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
    if !matches!(key.as_str(), "radar" | "radar-beta") {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut axes: Vec<RadarAxis> = Vec::new();
    let mut curves: Vec<RadarCurve> = Vec::new();
    let mut min = None;
    let mut max = None;
    let mut ticks = 5usize;
    let mut polygon = false;
    let mut show_legend = true;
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
        let (keyword, rest) = trimmed
            .split_once(char::is_whitespace)
            .unwrap_or((trimmed, ""));
        let rest = rest.trim();
        match keyword.to_ascii_lowercase().as_str() {
            "title" => {
                let value = unquote(rest);
                if !value.is_empty() {
                    title = Some(value);
                }
            }
            "axis" => {
                for item in split_top(rest, ',') {
                    let (id, label) = named(item);
                    if !id.is_empty() {
                        axes.push(RadarAxis { id, label });
                    }
                }
            }
            "curve" => {
                for item in split_top(rest, ',') {
                    if let Some(curve) = parse_curve(item) {
                        curves.push(curve);
                        map.items.push(line_no);
                    }
                }
            }
            "max" => {
                max = rest
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
            }
            "min" => {
                min = rest
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .filter(|value| value.is_finite())
            }
            "ticks" => {
                if let Ok(value) = rest.trim().parse::<usize>() {
                    ticks = value.max(1);
                }
            }
            "graticule" => polygon = rest.trim().eq_ignore_ascii_case("polygon"),
            "showlegend" => {
                show_legend = !rest.trim().eq_ignore_ascii_case("false");
            }
            _ => {}
        }
    }
    let number = |key: &str| {
        metadata
            .get(key)
            .and_then(|value| value.trim().parse::<f64>().ok())
    };
    let width = number("width").filter(|value| *value > 0.0);
    let height = number("height").filter(|value| *value > 0.0);
    let margins = match (
        number("marginTop"),
        number("marginRight"),
        number("marginBottom"),
        number("marginLeft"),
    ) {
        (Some(top), Some(right), Some(bottom), Some(left)) => Some([top, right, bottom, left]),
        _ => None,
    };
    let axis_label_factor = number("axisLabelFactor").filter(|value| *value > 0.0);
    let curve_tension = number("curveTension").filter(|value| (0.0..=1.0).contains(value));
    Some(Scene {
        family: "radar".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Radar(Radar {
            axes,
            curves,
            min,
            max,
            ticks,
            polygon,
            show_legend,
            width,
            height,
            margins,
            axis_label_factor,
            curve_tension,
        })),
    })
}

fn parse_curve(item: &str) -> Option<RadarCurve> {
    let open = item.find('{')?;
    let close = item.rfind('}')?;
    if close <= open {
        return None;
    }
    let (id, label) = named(&item[..open]);
    if id.is_empty() {
        return None;
    }
    let mut values = Vec::new();
    for part in split_top(&item[open + 1..close], ',') {
        let part = part.trim();
        if part.is_empty() {
            continue;
        }
        let (axis, raw) = part.split_once(':').map_or((None, part), |(axis, value)| {
            (Some(axis.trim().to_owned()), value.trim())
        });
        let Ok(value) = raw.trim().parse::<f64>() else {
            continue;
        };
        if value.is_finite() {
            values.push(RadarValue { axis, value });
        }
    }
    Some(RadarCurve { id, label, values })
}

fn named(item: &str) -> (String, String) {
    let item = item.trim();
    match (item.find('['), item.rfind(']')) {
        (Some(open), Some(close)) if close > open => {
            let id = item[..open].trim().to_owned();
            let label = unquote(&item[open + 1..close]);
            let label = if label.is_empty() { id.clone() } else { label };
            (id, label)
        }
        _ => {
            let id = unquote(item);
            (id.clone(), id)
        }
    }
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

//! Quadrant chart parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{Direction, FamilyModel, Quadrant, QuadrantPoint, Scene};

#[derive(Default, Clone, Copy)]
struct PointStyle {
    radius: Option<f64>,
    color: Option<usize>,
    stroke_width: Option<f64>,
    stroke_color: Option<usize>,
}

impl PointStyle {
    fn merge(&mut self, other: PointStyle) {
        if other.radius.is_some() {
            self.radius = other.radius;
        }
        if other.color.is_some() {
            self.color = other.color;
        }
        if other.stroke_width.is_some() {
            self.stroke_width = other.stroke_width;
        }
        if other.stroke_color.is_some() {
            self.stroke_color = other.stroke_color;
        }
    }
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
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
    if key != "quadrantchart" {
        return None;
    }
    let mut title = metadata.get("title").cloned();
    let mut directives = Vec::new();
    let mut x_axis = [String::new(), String::new()];
    let mut y_axis = [String::new(), String::new()];
    let mut quadrants: [String; 4] = std::array::from_fn(|_| String::new());
    let mut point_lines: Vec<String> = Vec::new();
    let mut class_defs: BTreeMap<String, PointStyle> = BTreeMap::new();
    let mut in_accessibility_block = false;
    for line in &body[header_index + 1..] {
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
        if let Some(rest) = trimmed.strip_prefix("title ") {
            let value = unquote(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("x-axis") {
            let rest = rest.trim();
            let (left, right) = rest
                .split_once("-->")
                .map_or((rest, ""), |(left, right)| (left, right));
            x_axis = [unquote(left.trim()), unquote(right.trim())];
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("y-axis") {
            let rest = rest.trim();
            let (bottom, top) = rest
                .split_once("-->")
                .map_or((rest, ""), |(bottom, top)| (bottom, top));
            y_axis = [unquote(bottom.trim()), unquote(top.trim())];
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("quadrant-") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let number = parts.next().and_then(|raw| raw.parse::<usize>().ok());
            let label = unquote(parts.next().unwrap_or_default().trim());
            if let Some(slot) = number
                .and_then(|number| number.checked_sub(1))
                .and_then(|index| quadrants.get_mut(index))
            {
                *slot = label;
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("classDef ") {
            let mut parts = rest.splitn(2, char::is_whitespace);
            let name = parts.next().unwrap_or_default().trim();
            let body = parts.next().unwrap_or_default();
            if !name.is_empty() {
                class_defs.insert(name.to_owned(), parse_style_list(body));
            }
            continue;
        }
        if trimmed.contains('[') {
            point_lines.push(trimmed.to_owned());
        }
    }
    let points: Vec<QuadrantPoint> = point_lines
        .iter()
        .filter_map(|line| parse_point(line, &class_defs))
        .collect();
    let width = metadata
        .get("chartWidth")
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| *value >= 120.0);
    let height = metadata
        .get("chartHeight")
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| *value >= 120.0);
    let padding = metadata
        .get("quadrantPadding")
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| *value >= 0.0);
    let point_radius = metadata
        .get("pointRadius")
        .and_then(|value| value.trim().parse::<f64>().ok())
        .filter(|value| *value > 0.0);
    let y_axis_right = metadata
        .get("yAxisPosition")
        .is_some_and(|value| value.eq_ignore_ascii_case("right"));
    Some(Scene {
        family: "quadrant".to_owned(),
        direction: Direction::LeftRight,
        title,
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::Quadrant(Quadrant {
            x_axis,
            y_axis,
            quadrants,
            points,
            width,
            height,
            padding,
            point_radius,
            y_axis_right,
        })),
    })
}

fn parse_point(line: &str, class_defs: &BTreeMap<String, PointStyle>) -> Option<QuadrantPoint> {
    let open = line.find('[')?;
    let close = line[open + 1..].find(']')? + open + 1;
    let left = line[..open].trim().trim_end_matches(':').trim();
    let (name_part, classes) =
        left.split_once(":::")
            .map_or((left, Vec::new()), |(name, classes)| {
                (
                    name,
                    classes
                        .split(|ch: char| ch == ',' || ch.is_whitespace())
                        .map(str::trim)
                        .filter(|class| !class.is_empty())
                        .collect::<Vec<_>>(),
                )
            });
    let name = unquote(name_part.trim());
    if name.is_empty() {
        return None;
    }
    let inside = &line[open + 1..close];
    let (x, y) = inside.split_once(',')?;
    let x = x.trim().parse::<f64>().ok()?.clamp(0.0, 1.0);
    let y = y.trim().parse::<f64>().ok()?.clamp(0.0, 1.0);
    let mut style = PointStyle::default();
    for class in classes {
        if let Some(defined) = class_defs.get(class) {
            style.merge(*defined);
        }
    }
    style.merge(parse_style_list(&line[close + 1..]));
    Some(QuadrantPoint {
        name,
        x,
        y,
        radius: style.radius,
        color: style.color,
        stroke_width: style.stroke_width,
        stroke_color: style.stroke_color,
    })
}

fn parse_style_list(text: &str) -> PointStyle {
    let mut style = PointStyle::default();
    for part in text.split(',') {
        let Some((key, value)) = part.split_once(':') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        match key.as_str() {
            "color" => style.color = parse_color_hue(value),
            "radius" => style.radius = parse_px(value).map(|value| value.clamp(1.0, 32.0)),
            "stroke-width" => {
                style.stroke_width = parse_px(value).map(|value| value.clamp(0.0, 12.0))
            }
            "stroke-color" => style.stroke_color = parse_color_hue(value),
            _ => {}
        }
    }
    style
}

fn parse_px(text: &str) -> Option<f64> {
    text.trim()
        .trim_end_matches("px")
        .trim()
        .parse::<f64>()
        .ok()
}

fn parse_color_hue(text: &str) -> Option<usize> {
    let raw = text
        .trim()
        .trim_matches(['"', '\''])
        .trim_start_matches('#');
    let (r, g, b) = match raw.len() {
        3 => {
            let digit = |at: usize| {
                u8::from_str_radix(&raw[at..=at], 16)
                    .ok()
                    .map(|value| value * 17)
            };
            (digit(0)?, digit(1)?, digit(2)?)
        }
        6 => (
            u8::from_str_radix(&raw[0..2], 16).ok()?,
            u8::from_str_radix(&raw[2..4], 16).ok()?,
            u8::from_str_radix(&raw[4..6], 16).ok()?,
        ),
        _ => return None,
    };
    let (r, g, b) = (
        f64::from(r) / 255.0,
        f64::from(g) / 255.0,
        f64::from(b) / 255.0,
    );
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    if delta < 0.001 {
        return None;
    }
    let mut hue = if (max - r).abs() < f64::EPSILON {
        60.0 * (((g - b) / delta) % 6.0)
    } else if (max - g).abs() < f64::EPSILON {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    if hue < 0.0 {
        hue += 360.0;
    }
    Some(if hue < 20.0 || hue >= 345.0 {
        5
    } else if hue < 70.0 {
        2
    } else if hue < 170.0 {
        3
    } else if hue < 200.0 {
        1
    } else if hue < 260.0 {
        0
    } else {
        4
    })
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

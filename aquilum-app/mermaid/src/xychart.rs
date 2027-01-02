//! XY chart parser for the neutral Next scene.

use std::collections::BTreeMap;

use crate::{
    Direction, FamilyModel, Scene, SourceMap, XYAxis, XYAxisStyle, XYChart, XYSeries, color_hue,
};

struct Frontmatter {
    metadata: BTreeMap<String, String>,
    config: BTreeMap<String, String>,
}

fn frontmatter(lines: &[&str]) -> Frontmatter {
    let mut metadata = BTreeMap::new();
    let mut config = BTreeMap::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    for line in lines {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, raw_value)) = trimmed.split_once(':') else {
            continue;
        };
        let indent = line.len() - line.trim_start().len();
        let key = key.trim();
        if key.is_empty() {
            continue;
        }
        while stack.last().is_some_and(|(level, _)| *level >= indent) {
            stack.pop();
        }
        let value = unwrap(raw_value.trim());
        if value.is_empty() {
            stack.push((indent, key.to_owned()));
            continue;
        }
        let mut path: Vec<&str> = stack.iter().map(|(_, key)| key.as_str()).collect();
        path.push(key);
        let joined = path.join(".");
        if joined.starts_with("config.") {
            config.insert(joined, value);
        } else if joined == "title" {
            metadata.insert("title".to_owned(), value);
        } else {
            metadata.insert(joined, value);
        }
    }
    Frontmatter { metadata, config }
}

pub(crate) fn parse(source: &str) -> Option<Scene> {
    parse_map(source, &mut SourceMap::default())
}

pub(crate) fn parse_with_source(source: &str, map: &mut SourceMap) -> Option<Scene> {
    parse_map(source, map)
}

fn parse_map(source: &str, map: &mut SourceMap) -> Option<Scene> {
    let lines: Vec<&str> = source.lines().collect();
    let mut start = 0;
    let mut front = Frontmatter {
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
        front = frontmatter(&lines[1..end]);
        start = end + 1;
    }
    let body = &lines[start..];
    let header_index = body.iter().position(|line| {
        let trimmed = line.trim();
        !trimmed.is_empty() && !trimmed.starts_with("%%")
    })?;
    let header = body[header_index].trim();
    let words: Vec<&str> = header.split_whitespace().collect();
    let keyword = words.first()?.to_ascii_lowercase();
    if !matches!(keyword.as_str(), "xychart" | "xychart-beta") {
        return None;
    }
    let header_horizontal = words[1..]
        .iter()
        .any(|word| word.eq_ignore_ascii_case("horizontal"));
    let mut title = front.metadata.get("title").cloned();
    let mut x = XYAxis {
        title: String::new(),
        names: Vec::new(),
        range: None,
    };
    let mut y = XYAxis {
        title: String::new(),
        names: Vec::new(),
        range: None,
    };
    let mut series: Vec<XYSeries> = Vec::new();
    let mut directives = Vec::new();
    let mut metadata = front.metadata;
    for (offset, line) in body[header_index + 1..].iter().enumerate() {
        let line_no = start + header_index + 1 + offset;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("%%") {
            if trimmed.starts_with("%%{") {
                directives.push(trimmed.to_owned());
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accTitle:") {
            metadata.insert("accTitle".to_owned(), unwrap(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("accDescr:") {
            metadata.insert("accDescr".to_owned(), unwrap(rest.trim()));
            continue;
        }
        if let Some(rest) = trimmed
            .strip_prefix("title ")
            .or_else(|| trimmed.strip_prefix("title\t"))
        {
            let value = unwrap(rest.trim());
            if !value.is_empty() {
                title = Some(value);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("x-axis") {
            x = parse_axis(rest.trim());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("y-axis") {
            y = parse_axis(rest.trim());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("bar") {
            if rest.starts_with(char::is_whitespace) || rest.starts_with('[') {
                series.push(parse_series(true, rest.trim()));
                map.items.push(line_no);
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("line")
            && (rest.starts_with(char::is_whitespace) || rest.starts_with('['))
        {
            series.push(parse_series(false, rest.trim()));
            map.items.push(line_no);
        }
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
    let axis_style = |prefix: &str| {
        let key = |name: &str| format!("config.xyChart.{prefix}.{name}");
        let get = |name: &str| front.config.get(&key(name)).map(String::as_str);
        let axis_number = |name: &str, default: f64| {
            get(name)
                .and_then(|value| value.trim().parse::<f64>().ok())
                .filter(|value| value.is_finite())
                .unwrap_or(default)
        };
        let axis_flag = |name: &str, default: bool| {
            get(name).map_or(default, |value| {
                let value = value.trim().to_ascii_lowercase();
                !matches!(value.as_str(), "false" | "0" | "no" | "off")
            })
        };
        XYAxisStyle {
            show_label: axis_flag("showLabel", true),
            label_font_size: get("labelFontSize")
                .and_then(|value| value.trim().parse::<f64>().ok())
                .filter(|value| *value > 0.0),
            label_padding: axis_number("labelPadding", 5.0),
            show_title: axis_flag("showTitle", true),
            title_font_size: get("titleFontSize")
                .and_then(|value| value.trim().parse::<f64>().ok())
                .filter(|value| *value > 0.0),
            title_padding: axis_number("titlePadding", 5.0),
            show_tick: axis_flag("showTick", true),
            tick_length: axis_number("tickLength", 5.0),
            tick_width: axis_number("tickWidth", 2.0),
            show_axis_line: axis_flag("showAxisLine", true),
            axis_line_width: axis_number("axisLineWidth", 2.0),
            label_rotation: axis_number("labelRotation", 0.0),
        }
    };
    let palette = config("config.themeVariables.xyChart.plotColorPalette")
        .map(|raw| {
            raw.split(',')
                .enumerate()
                .filter_map(|(index, color)| {
                    let color = color.trim();
                    if color.is_empty() {
                        None
                    } else {
                        Some(color_hue(color).unwrap_or(index % 6))
                    }
                })
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let config_orientation = config("config.xyChart.chartOrientation")
        .map(str::trim)
        .filter(|value| !value.is_empty());
    let horizontal = config_orientation.map_or(header_horizontal, |value| {
        value.eq_ignore_ascii_case("horizontal")
    });
    let show_title = flag("config.xyChart.showTitle", true);
    Some(Scene {
        family: "xychart".to_owned(),
        direction: Direction::LeftRight,
        title: show_title.then_some(title).flatten(),
        metadata,
        directives,
        nodes: Vec::new(),
        edges: Vec::new(),
        groups: Vec::new(),
        styles: Vec::new(),
        class_defs: BTreeMap::new(),
        model: Some(FamilyModel::XYChart(XYChart {
            horizontal,
            x,
            y,
            series,
            width: number("config.xyChart.width").filter(|value| *value > 0.0),
            height: number("config.xyChart.height").filter(|value| *value > 0.0),
            title_padding: number("config.xyChart.titlePadding")
                .filter(|value| *value >= 0.0)
                .unwrap_or(10.0),
            title_font_size: number("config.xyChart.titleFontSize").filter(|value| *value > 0.0),
            show_title,
            show_legend: flag("config.xyChart.showLegend", true),
            legend_font_size: number("config.xyChart.legendFontSize").filter(|value| *value > 0.0),
            legend_padding: number("config.xyChart.legendPadding")
                .filter(|value| *value >= 0.0)
                .unwrap_or(10.0),
            plot_reserved_space_percent: number("config.xyChart.plotReservedSpacePercent")
                .map(|value| value.clamp(0.0, 100.0))
                .unwrap_or(50.0),
            show_data_label: flag("config.xyChart.showDataLabel", false),
            show_data_label_outside_bar: flag("config.xyChart.showDataLabelOutsideBar", false),
            x_style: axis_style("xAxis"),
            y_style: axis_style("yAxis"),
            palette,
        })),
    })
}

fn parse_axis(rest: &str) -> XYAxis {
    let rest = rest.trim();
    if let (Some(open), Some(close)) = (rest.find('['), rest.rfind(']'))
        && close > open
    {
        let title = unwrap(rest[..open].trim());
        let names = split_commas(&rest[open + 1..close])
            .into_iter()
            .map(|name| unwrap(&name))
            .filter(|name| !name.is_empty())
            .collect();
        return XYAxis {
            title,
            names,
            range: None,
        };
    }
    if let Some((head, high)) = rest.split_once("-->") {
        let head = head.trim_end();
        let high_ok = high
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|value| value.is_finite());
        let (title_part, low_part) = head
            .rsplit_once(char::is_whitespace)
            .map_or(("", head.trim()), |(title, low)| (title.trim(), low.trim()));
        if let (Some(high), Ok(low)) = (high_ok, low_part.parse::<f64>())
            && low.is_finite()
        {
            return XYAxis {
                title: unwrap(title_part),
                names: Vec::new(),
                range: Some((low, high)),
            };
        }
    }
    XYAxis {
        title: unwrap(rest),
        names: Vec::new(),
        range: None,
    }
}

fn parse_series(bar: bool, rest: &str) -> XYSeries {
    let (name, inside) = rest
        .find('[')
        .zip(rest.rfind(']'))
        .map_or((rest, ""), |(open, close)| {
            (&rest[..open], &rest[open + 1..close])
        });
    let name = unwrap(name);
    let mut values = Vec::new();
    let mut labels = Vec::new();
    for item in split_commas(inside) {
        let item = item.trim();
        if item.is_empty() {
            continue;
        }
        let quote = item.find(['"', '\'']);
        let (number_part, label) = match quote {
            Some(at) => {
                let label = unwrap(&item[at..]);
                (&item[..at], (!label.is_empty()).then_some(label))
            }
            None => (item, None),
        };
        let Ok(value) = number_part.trim().parse::<f64>() else {
            continue;
        };
        if !value.is_finite() {
            continue;
        }
        values.push(value);
        labels.push(if bar { None } else { label });
    }
    XYSeries {
        bar,
        name,
        values,
        labels,
    }
}

fn split_commas(text: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut current = String::new();
    let mut quote: Option<char> = None;
    for ch in text.chars() {
        match ch {
            '\'' | '"' if quote == Some(ch) => {
                quote = None;
                current.push(ch);
            }
            '\'' | '"' if quote.is_none() => {
                quote = Some(ch);
                current.push(ch);
            }
            ',' if quote.is_none() => {
                items.push(current.clone());
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    items.push(current);
    items
}

fn unwrap(text: &str) -> String {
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

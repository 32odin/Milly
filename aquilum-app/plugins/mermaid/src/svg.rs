//! Minimal SVG -> [`Scene`] adapter for the Mermaid renderer.
//!
//! Mermaid emits machine-generated SVG: groups with transforms, rect/path/
//! polygon/circle shapes and `<text>` with `<tspan>` children. This module
//! walks that subset and produces the neutral display list. Markers (arrow
//! heads), gradients and CSS classes are out of scope for v0.

use std::collections::HashMap;

use milly_api::{
    Brush, Color, PathSegment, Point, Rect, Scene, SceneItem, TextMeasure, TextSpan, Transform,
};

const KAPPA: f64 = 0.552_284_749_830_793_4;

pub fn scene(svg: &str, measure: &dyn TextMeasure) -> Option<Scene> {
    let mut parser = Parser {
        src: svg,
        pos: 0,
        stack: vec![Element::root()],
        items: Vec::new(),
        measure,
    };
    parser.run();
    if parser.items.is_empty() {
        None
    } else {
        Some(Scene {
            items: parser.items,
            hits: Vec::new(),
        })
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Anchor {
    Start,
    Middle,
    End,
}

#[derive(Clone)]
struct Style {
    fill: Option<Brush>,
    stroke: Option<Brush>,
    stroke_width: f64,
    font_size: f32,
    anchor: Anchor,
}

impl Default for Style {
    fn default() -> Self {
        Style {
            fill: Some(Brush::Color(Color::rgb(0, 0, 0))),
            stroke: None,
            stroke_width: 1.0,
            font_size: 16.0,
            anchor: Anchor::Start,
        }
    }
}

struct Element {
    name: String,
    transform: Transform,
    style: Style,
    skip: bool,
    text: Option<TextElement>,
}

impl Element {
    fn root() -> Self {
        Element {
            name: "svg".into(),
            transform: Transform::identity(),
            style: Style::default(),
            skip: false,
            text: None,
        }
    }
}

#[derive(Clone)]
struct PendingLine {
    x: f64,
    y: f64,
    spans: Vec<TextSpan>,
}

struct TextElement {
    x: f64,
    y: f64,
    size: f32,
    brush: Brush,
    anchor: Anchor,
    lines: Vec<PendingLine>,
    current: String,
    current_x: Option<f64>,
    current_dy: f64,
}

struct Parser<'a> {
    src: &'a str,
    pos: usize,
    stack: Vec<Element>,
    items: Vec<SceneItem>,
    measure: &'a dyn TextMeasure,
}

impl Parser<'_> {
    fn top(&self) -> &Element {
        self.stack.last().expect("root frame")
    }

    fn run(&mut self) {
        while self.pos < self.src.len() {
            let Some(open) = self.src[self.pos..].find('<').map(|at| self.pos + at) else {
                break;
            };
            if open > self.pos {
                let text = self.src[self.pos..open].to_owned();
                self.text(&text);
            }
            self.pos = open;
            if self.src[self.pos..].starts_with("<!--") {
                self.pos = self.src[self.pos..]
                    .find("-->")
                    .map_or(self.src.len(), |at| self.pos + at + 3);
                continue;
            }
            if self.src[self.pos..].starts_with("<?") || self.src[self.pos..].starts_with("<!") {
                self.pos = self.src[self.pos..]
                    .find('>')
                    .map_or(self.src.len(), |at| self.pos + at + 1);
                continue;
            }
            let Some(end) = tag_end(self.src, self.pos) else {
                break;
            };
            let tag = self.src[self.pos + 1..end].to_owned();
            self.pos = end + 1;
            if let Some(name) = tag.strip_prefix('/') {
                self.close(name.trim());
            } else {
                self.open(&tag);
            }
        }
        while self.stack.len() > 1 {
            let name = self.top().name.clone();
            self.close(&name);
        }
    }

    fn open(&mut self, tag: &str) {
        let self_closing = tag.trim_end().ends_with('/');
        let (name, attrs) = split_tag(tag);
        let parent = self.top();
        let parent_style = parent.style.clone();
        let transform = compose(parent.transform, transform_of(attr(&attrs, "transform")));
        let skip = parent.skip
            || matches!(
                name.as_str(),
                "defs"
                    | "style"
                    | "marker"
                    | "pattern"
                    | "lineargradient"
                    | "radialgradient"
                    | "clippath"
                    | "title"
                    | "desc"
                    | "metadata"
                    | "foreignobject"
                    | "symbol"
            );
        let mut style = parent_style;
        apply_style(&mut style, &attrs);
        let text = (name == "text").then(|| {
            let x = number(attr(&attrs, "x")).unwrap_or(0.0);
            let y = number(attr(&attrs, "y")).unwrap_or(0.0);
            TextElement {
                x,
                y,
                size: style.font_size,
                brush: style
                    .fill
                    .clone()
                    .unwrap_or_else(|| Brush::Token("text".into())),
                anchor: style.anchor,
                lines: Vec::new(),
                current: String::new(),
                current_x: None,
                current_dy: 0.0,
            }
        });
        let element = Element {
            name: name.clone(),
            transform,
            style: style.clone(),
            skip,
            text,
        };
        if name == "tspan" && !skip {
            self.apply_span(&attrs, &style);
        }
        if !skip
            && !matches!(name.as_str(), "text" | "tspan" | "g" | "svg")
            && let Some(item) = self.shape(&name, &attrs, &style)
        {
            self.push(item, transform);
        }
        if !self_closing {
            self.stack.push(element);
        }
    }

    fn close(&mut self, name: &str) {
        let Some(element) = self.stack.pop() else {
            return;
        };
        if !name.eq_ignore_ascii_case(&element.name) {
            self.stack.push(element);
            return;
        }
        if let Some(text) = element.text {
            let transform = element.transform;
            self.emit_text(&text, transform);
        }
    }

    fn text(&mut self, raw: &str) {
        let Some(text) = self.text_frame() else {
            return;
        };
        text.current.push_str(&decode(raw));
    }

    fn text_frame(&mut self) -> Option<&mut TextElement> {
        self.stack
            .iter_mut()
            .rev()
            .find_map(|element| element.text.as_mut())
    }

    fn apply_span(&mut self, attrs: &HashMap<&str, &str>, style: &Style) {
        let Some(text) = self.text_frame() else {
            return;
        };
        text.flush();
        if let Some(x) = number(attr(attrs, "x")) {
            text.current_x = Some(x);
        }
        if let Some(dy) = length(attr(attrs, "dy"), style.font_size) {
            text.current_dy += dy;
        }
        text.size = style.font_size;
        if let Some(brush) = style.fill.clone() {
            text.brush = brush;
        }
    }

    fn shape(&self, name: &str, attrs: &HashMap<&str, &str>, style: &Style) -> Option<SceneItem> {
        let fill = style.fill.clone();
        let stroke = style
            .stroke
            .clone()
            .map(|brush| milly_api::Stroke::new(style.stroke_width, brush));
        match name {
            "rect" => {
                let rect = rect_of(attrs)?;
                let radius = number(attr(attrs, "rx"))
                    .or_else(|| number(attr(attrs, "ry")))
                    .unwrap_or(0.0);
                Some(SceneItem::Rect {
                    rect,
                    radius,
                    fill,
                    stroke,
                })
            }
            "line" => {
                let segments = vec![
                    PathSegment::MoveTo(Point::new(
                        number(attr(attrs, "x1"))?,
                        number(attr(attrs, "y1"))?,
                    )),
                    PathSegment::LineTo(Point::new(
                        number(attr(attrs, "x2"))?,
                        number(attr(attrs, "y2"))?,
                    )),
                ];
                Some(SceneItem::Path {
                    segments,
                    fill: None,
                    stroke,
                })
            }
            "polyline" | "polygon" => {
                let points = parse_points(attr(attrs, "points")?);
                if points.len() < 2 {
                    return None;
                }
                let mut segments = vec![PathSegment::MoveTo(points[0])];
                segments.extend(points[1..].iter().copied().map(PathSegment::LineTo));
                if name == "polygon" {
                    segments.push(PathSegment::Close);
                }
                Some(SceneItem::Path {
                    segments,
                    fill,
                    stroke,
                })
            }
            "path" => Some(SceneItem::Path {
                segments: parse_path(attr(attrs, "d")?)?,
                fill,
                stroke,
            }),
            "circle" => {
                let (cx, cy, r) = (
                    number(attr(attrs, "cx"))?,
                    number(attr(attrs, "cy"))?,
                    number(attr(attrs, "r"))?,
                );
                Some(SceneItem::Path {
                    segments: ellipse_path(cx, cy, r, r),
                    fill,
                    stroke,
                })
            }
            "ellipse" => {
                let (cx, cy) = (number(attr(attrs, "cx"))?, number(attr(attrs, "cy"))?);
                let (rx, ry) = (number(attr(attrs, "rx"))?, number(attr(attrs, "ry"))?);
                Some(SceneItem::Path {
                    segments: ellipse_path(cx, cy, rx, ry),
                    fill,
                    stroke,
                })
            }
            "image" => {
                let source = attrs
                    .get("href")
                    .or_else(|| attrs.get("xlink:href"))?
                    .to_string();
                let rect = rect_of(attrs)?;
                Some(SceneItem::Image { source, rect })
            }
            _ => None,
        }
    }

    fn push(&mut self, item: SceneItem, transform: Transform) {
        if transform == Transform::identity() {
            self.items.push(item);
        } else {
            self.items.push(SceneItem::Group {
                transform,
                clip: None,
                items: vec![item],
            });
        }
    }

    fn emit_text(&mut self, text: &TextElement, transform: Transform) {
        let mut lines = text.lines.clone();
        if !text.current.trim().is_empty() {
            lines.push(PendingLine {
                x: text.current_x.unwrap_or(text.x),
                y: text.y + text.current_dy,
                spans: vec![TextSpan::new(text.current.trim())],
            });
        }
        for line in lines {
            let joined: String = line.spans.iter().map(|span| span.text.as_str()).collect();
            let width = self.measure.measure_text(&joined, text.size, None).width;
            let x = match text.anchor {
                Anchor::Start => line.x,
                Anchor::Middle => line.x - width / 2.0,
                Anchor::End => line.x - width,
            };
            let item = SceneItem::Text {
                spans: line.spans,
                at: Point::new(x, line.y - f64::from(text.size) * 0.8),
                size: text.size,
                brush: text.brush.clone(),
            };
            self.push(item, transform);
        }
    }
}

impl TextElement {
    fn flush(&mut self) {
        let text = std::mem::take(&mut self.current);
        if text.trim().is_empty() {
            return;
        }
        let x = self.current_x.unwrap_or(self.x);
        let y = self.y + self.current_dy;
        match self
            .lines
            .iter_mut()
            .find(|line| (line.x - x).abs() < 0.01 && (line.y - y).abs() < 0.01)
        {
            Some(line) => line
                .spans
                .push(TextSpan::brushed(text.trim(), self.brush.clone())),
            None => self.lines.push(PendingLine {
                x,
                y,
                spans: vec![TextSpan::brushed(text.trim(), self.brush.clone())],
            }),
        }
        self.current_x = None;
    }
}

fn tag_end(src: &str, at: usize) -> Option<usize> {
    let bytes = src.as_bytes();
    let mut quote = None;
    let mut i = at + 1;
    while i < bytes.len() {
        let byte = bytes[i];
        match quote {
            Some(q) if byte == q => quote = None,
            Some(_) => {}
            None if byte == b'"' || byte == b'\'' => quote = Some(byte),
            None if byte == b'>' => return Some(i),
            _ => {}
        }
        i += 1;
    }
    None
}

fn split_tag(tag: &str) -> (String, HashMap<&str, &str>) {
    let tag = tag.trim().trim_end_matches('/').trim();
    let name_end = tag.find(char::is_whitespace).unwrap_or(tag.len());
    let name = tag[..name_end].to_ascii_lowercase();
    let mut attrs = HashMap::new();
    let rest = &tag[name_end..];
    let bytes = rest.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        while i < bytes.len() && (bytes[i].is_ascii_whitespace() || bytes[i] == b'/') {
            i += 1;
        }
        let start = i;
        while i < bytes.len() && bytes[i] != b'=' && !bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let key = rest[start..i].trim();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() || bytes[i] != b'=' {
            continue;
        }
        i += 1;
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= bytes.len() {
            break;
        }
        let quote = bytes[i];
        let value = if quote == b'"' || quote == b'\'' {
            i += 1;
            let value_start = i;
            while i < bytes.len() && bytes[i] != quote {
                i += 1;
            }
            let value = &rest[value_start..i];
            i += usize::from(i < bytes.len());
            value
        } else {
            let value_start = i;
            while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'/' {
                i += 1;
            }
            &rest[value_start..i]
        };
        if !key.is_empty() {
            attrs.insert(key, value);
        }
    }
    (name, attrs)
}

fn apply_style(style: &mut Style, attrs: &HashMap<&str, &str>) {
    if let Some(fill) = attrs.get("fill") {
        style.fill = brush(fill, attr(attrs, "fill-opacity"));
    }
    if let Some(stroke) = attrs.get("stroke") {
        style.stroke = brush(stroke, attr(attrs, "stroke-opacity"));
    }
    if let Some(width) = number(attr(attrs, "stroke-width")) {
        style.stroke_width = width;
    }
    if let Some(size) = length(attr(attrs, "font-size"), 16.0) {
        style.font_size = size as f32;
    }
    if let Some(anchor) = attrs.get("text-anchor") {
        style.anchor = anchor_of(anchor);
    }
    if let Some(css) = attr(attrs, "style") {
        for (key, value) in css.split(';').filter_map(|part| part.split_once(':')) {
            match key.trim() {
                "fill" => style.fill = brush(value.trim(), attr(attrs, "fill-opacity")),
                "stroke" => {
                    style.stroke = brush(value.trim(), attr(attrs, "stroke-opacity"));
                }
                "stroke-width" => {
                    style.stroke_width = number(Some(value.trim())).unwrap_or(style.stroke_width);
                }
                "font-size" => {
                    style.font_size = length(Some(value.trim()), 16.0)
                        .unwrap_or(f64::from(style.font_size))
                        as f32;
                }
                "text-anchor" => style.anchor = anchor_of(value.trim()),
                _ => {}
            }
        }
    }
}

fn anchor_of(value: &str) -> Anchor {
    match value.trim() {
        "middle" => Anchor::Middle,
        "end" => Anchor::End,
        _ => Anchor::Start,
    }
}

fn brush(raw: &str, opacity: Option<&str>) -> Option<Brush> {
    let raw = raw.trim();
    if raw.is_empty() || raw == "none" || raw == "transparent" {
        return None;
    }
    let alpha = opacity
        .and_then(|value| number(Some(value)))
        .map_or(1.0, |value| value.clamp(0.0, 1.0));
    if let Some(hex) = raw.strip_prefix('#') {
        let (rgb, alpha) = match hex.len() {
            3 => (expand3(hex), alpha),
            4 => (
                expand3(&hex[..3]),
                alpha * f64::from(u8::from_str_radix(&hex[3..4], 16).ok()?) / 255.0,
            ),
            6 => (hex.to_owned(), alpha),
            8 => (
                hex[..6].to_owned(),
                alpha * f64::from(u8::from_str_radix(&hex[6..8], 16).ok()?) / 255.0,
            ),
            _ => return None,
        };
        let channel = |at: usize| u8::from_str_radix(&rgb[at..at + 2], 16).ok();
        return Some(Brush::Color(Color::rgba(
            channel(0)?,
            channel(2)?,
            channel(4)?,
            (alpha * 255.0).round() as u8,
        )));
    }
    if let Some(inner) = raw
        .strip_prefix("rgb(")
        .and_then(|rest| rest.strip_suffix(')'))
    {
        let parts: Vec<f64> = inner
            .split(',')
            .filter_map(|part| number(Some(part.trim())))
            .collect();
        if parts.len() >= 3 {
            let channel = |value: f64| value.clamp(0.0, 255.0) as u8;
            return Some(Brush::Color(Color::rgba(
                channel(parts[0]),
                channel(parts[1]),
                channel(parts[2]),
                (alpha * 255.0).round() as u8,
            )));
        }
    }
    let named = match raw.to_ascii_lowercase().as_str() {
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "gray" | "grey" => (128, 128, 128),
        "currentcolor" => return Some(Brush::Token("text".into())),
        _ => return Some(Brush::Token("text-muted".into())),
    };
    Some(Brush::Color(Color::rgba(
        named.0,
        named.1,
        named.2,
        (alpha * 255.0).round() as u8,
    )))
}

fn expand3(hex: &str) -> String {
    let digit = |at: usize| hex[at..at + 1].repeat(2);
    format!("{}{}{}", digit(0), digit(1), digit(2))
}

fn attr<'a>(attrs: &HashMap<&str, &'a str>, key: &str) -> Option<&'a str> {
    attrs.get(key).copied()
}

fn rect_of(attrs: &HashMap<&str, &str>) -> Option<Rect> {
    Some(Rect::new(
        number(attr(attrs, "x"))?,
        number(attr(attrs, "y"))?,
        number(attr(attrs, "width"))?,
        number(attr(attrs, "height"))?,
    ))
}

fn number(raw: Option<&str>) -> Option<f64> {
    let raw = raw?.trim();
    let raw = raw.strip_suffix("px").unwrap_or(raw);
    raw.parse().ok()
}

fn length(raw: Option<&str>, em: f32) -> Option<f64> {
    let raw = raw?.trim();
    if let Some(value) = raw.strip_suffix("em") {
        return value.parse::<f64>().ok().map(|value| value * f64::from(em));
    }
    number(Some(raw.trim_end_matches("px")))
}

fn transform_of(raw: Option<&str>) -> Transform {
    let Some(raw) = raw else {
        return Transform::identity();
    };
    let mut out = Transform::identity();
    let mut rest = raw.trim();
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim();
        let Some(close) = rest[open..].find(')') else {
            break;
        };
        let end = open + close;
        let args: Vec<f64> = rest[open + 1..end]
            .split(',')
            .filter_map(|part| number(Some(part.trim())))
            .collect();
        let local = match name {
            "translate" => Transform::translate(
                args.first().copied().unwrap_or(0.0),
                args.get(1).copied().unwrap_or(0.0),
            ),
            "scale" => Transform::scale(
                args.first().copied().unwrap_or(1.0),
                args.get(1)
                    .copied()
                    .unwrap_or_else(|| args.first().copied().unwrap_or(1.0)),
            ),
            "rotate" => rotate(
                args.first().copied().unwrap_or(0.0),
                args.get(1).copied(),
                args.get(2).copied(),
            ),
            "matrix" if args.len() == 6 => Transform {
                matrix: [args[0], args[1], args[2], args[3], args[4], args[5]],
            },
            _ => Transform::identity(),
        };
        out = compose(out, local);
        rest = rest[end + 1..].trim_start();
    }
    out
}

fn rotate(degrees: f64, cx: Option<f64>, cy: Option<f64>) -> Transform {
    let angle = degrees.to_radians();
    let (sin, cos) = angle.sin_cos();
    let rotation = Transform {
        matrix: [cos, sin, -sin, cos, 0.0, 0.0],
    };
    match (cx, cy) {
        (Some(cx), Some(cy)) => compose(
            compose(Transform::translate(cx, cy), rotation),
            Transform::translate(-cx, -cy),
        ),
        _ => rotation,
    }
}

fn compose(parent: Transform, local: Transform) -> Transform {
    let [a, b, c, d, e, f] = parent.matrix;
    let [g, h, i, j, k, l] = local.matrix;
    Transform {
        matrix: [
            a * g + c * h,
            b * g + d * h,
            a * i + c * j,
            b * i + d * j,
            a * k + c * l + e,
            b * k + d * l + f,
        ],
    }
}

fn parse_points(raw: &str) -> Vec<Point> {
    let mut args = raw
        .split(|ch: char| ch == ',' || ch.is_whitespace())
        .filter_map(|part| number(Some(part)));
    std::iter::from_fn(|| Some(Point::new(args.next()?, args.next()?))).collect()
}

fn ellipse_path(cx: f64, cy: f64, rx: f64, ry: f64) -> Vec<PathSegment> {
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    vec![
        PathSegment::MoveTo(Point::new(cx - rx, cy)),
        PathSegment::CubicTo(
            Point::new(cx - rx, cy - ky),
            Point::new(cx - kx, cy - ry),
            Point::new(cx, cy - ry),
        ),
        PathSegment::CubicTo(
            Point::new(cx + kx, cy - ry),
            Point::new(cx + rx, cy - ky),
            Point::new(cx + rx, cy),
        ),
        PathSegment::CubicTo(
            Point::new(cx + rx, cy + ky),
            Point::new(cx + kx, cy + ry),
            Point::new(cx, cy + ry),
        ),
        PathSegment::CubicTo(
            Point::new(cx - kx, cy + ry),
            Point::new(cx - rx, cy + ky),
            Point::new(cx - rx, cy),
        ),
        PathSegment::Close,
    ]
}

fn parse_path(raw: &str) -> Option<Vec<PathSegment>> {
    let mut tokens = PathTokens::new(raw);
    let mut segments = Vec::new();
    let mut cursor = Point::new(0.0, 0.0);
    let mut start = cursor;
    while let Some(command) = tokens.command() {
        let relative = command.is_ascii_lowercase();
        let upper = command.to_ascii_uppercase();
        match upper {
            'M' | 'L' => {
                let point = tokens.point(relative, cursor)?;
                if upper == 'M' {
                    segments.push(PathSegment::MoveTo(point));
                    start = point;
                } else {
                    segments.push(PathSegment::LineTo(point));
                }
                cursor = point;
                while tokens.peek_number() {
                    let point = tokens.point(relative, cursor)?;
                    segments.push(PathSegment::LineTo(point));
                    cursor = point;
                }
            }
            'H' | 'V' => {
                let value = tokens.number()?;
                let point = if upper == 'H' {
                    Point::new(if relative { cursor.x + value } else { value }, cursor.y)
                } else {
                    Point::new(cursor.x, if relative { cursor.y + value } else { value })
                };
                segments.push(PathSegment::LineTo(point));
                cursor = point;
            }
            'C' => {
                let one = tokens.point(relative, cursor)?;
                let two = tokens.point(relative, cursor)?;
                let three = tokens.point(relative, cursor)?;
                segments.push(PathSegment::CubicTo(one, two, three));
                cursor = three;
            }
            'Q' => {
                let one = tokens.point(relative, cursor)?;
                let two = tokens.point(relative, cursor)?;
                segments.push(PathSegment::QuadTo(one, two));
                cursor = two;
            }
            'Z' => {
                segments.push(PathSegment::Close);
                cursor = start;
            }
            _ => return None,
        }
    }
    Some(segments)
}

struct PathTokens<'a> {
    src: &'a str,
    pos: usize,
}

impl<'a> PathTokens<'a> {
    fn new(src: &'a str) -> Self {
        PathTokens { src, pos: 0 }
    }

    fn skip(&mut self) {
        let bytes = self.src.as_bytes();
        while self.pos < bytes.len()
            && (bytes[self.pos].is_ascii_whitespace() || bytes[self.pos] == b',')
        {
            self.pos += 1;
        }
    }

    fn command(&mut self) -> Option<char> {
        self.skip();
        let ch = self.src[self.pos..].chars().next()?;
        if ch.is_ascii_alphabetic() {
            self.pos += ch.len_utf8();
            Some(ch)
        } else {
            None
        }
    }

    fn peek_number(&mut self) -> bool {
        self.skip();
        self.src[self.pos..].starts_with([
            '-', '+', '.', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9',
        ])
    }

    fn number(&mut self) -> Option<f64> {
        self.skip();
        let start = self.pos;
        let bytes = self.src.as_bytes();
        if self.pos < bytes.len() && (bytes[self.pos] == b'-' || bytes[self.pos] == b'+') {
            self.pos += 1;
        }
        while self.pos < bytes.len()
            && (bytes[self.pos].is_ascii_digit() || bytes[self.pos] == b'.')
        {
            self.pos += 1;
        }
        self.src[start..self.pos].parse().ok()
    }

    fn point(&mut self, relative: bool, cursor: Point) -> Option<Point> {
        let (x, y) = (self.number()?, self.number()?);
        Some(if relative {
            Point::new(cursor.x + x, cursor.y + y)
        } else {
            Point::new(x, y)
        })
    }
}

fn decode(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        let Some(end) = rest[at..].find(';').map(|end| at + end) else {
            out.push_str(&rest[at..]);
            return out;
        };
        let entity = &rest[at + 1..end];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => entity
                .strip_prefix("#x")
                .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                .or_else(|| {
                    entity
                        .strip_prefix('#')
                        .and_then(|num| num.parse::<u32>().ok())
                })
                .and_then(char::from_u32),
        };
        match decoded {
            Some(ch) => out.push(ch),
            None => out.push_str(&rest[at..=end]),
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::Approximate;

    fn items(svg: &str) -> Vec<SceneItem> {
        scene(svg, &Approximate).expect("scene").items
    }

    #[test]
    fn rect_path_and_transform_become_scene_items() {
        let svg = r##"<svg><g transform="translate(10,5)"><rect x="0" y="0" width="20" height="10" rx="2" fill="#ff0000"/><path d="M0 0 L10 10" stroke="#000000"/></g></svg>"##;
        let items = items(svg);
        assert_eq!(items.len(), 2);
        assert!(items.iter().all(|item| matches!(
            item,
            SceneItem::Group { transform, .. }
                if transform.matrix[4] == 10.0 && transform.matrix[5] == 5.0
        )));
    }

    #[test]
    fn text_and_tspans_become_spans() {
        let svg = r##"<svg><text x="50" y="20" text-anchor="middle" font-size="12" fill="#333333"><tspan x="50" dy="0em">Hello</tspan><tspan x="50" dy="1.15em">world</tspan></text></svg>"##;
        let items = items(svg);
        let texts: Vec<&Vec<TextSpan>> = items
            .iter()
            .filter_map(|item| match item {
                SceneItem::Text { spans, .. } => Some(spans),
                _ => None,
            })
            .collect();
        assert_eq!(texts.len(), 2);
        assert_eq!(texts[0][0].text, "Hello");
        assert_eq!(texts[1][0].text, "world");
    }

    #[test]
    fn inline_style_and_circle_are_supported() {
        let svg = r##"<svg><circle cx="10" cy="10" r="5" style="fill: #00ff00; stroke: #000000; stroke-width: 2"/></svg>"##;
        let items = items(svg);
        assert!(matches!(
            &items[0],
            SceneItem::Path { segments, fill: Some(_), stroke: Some(_) } if segments.len() == 6
        ));
    }

    #[test]
    fn the_upstream_renderer_produces_a_parsable_flowchart() {
        let svg =
            mermaid_rs_renderer::render("flowchart LR\n    A[Start] --> B[Done]").expect("svg");
        let items = items(&svg);
        assert!(items.len() > 4, "слишком мало элементов: {}", items.len());
        assert!(items.iter().any(|item| matches!(
            item,
            SceneItem::Text { spans, .. } if spans.iter().any(|span| span.text.contains("Start"))
        )));
    }

    #[test]
    fn entities_and_missing_colors_stay_visible() {
        let svg = r##"<svg><text x="0" y="10" fill="var(--mermaid)">a &amp; b</text></svg>"##;
        let items = items(svg);
        assert!(matches!(
            &items[0],
            SceneItem::Text { spans, brush: Brush::Token(_), .. } if spans[0].text == "a & b"
        ));
    }
}

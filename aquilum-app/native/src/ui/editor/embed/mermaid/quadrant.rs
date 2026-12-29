use masonry::kurbo::{Circle, Point, Rect, RoundedRect};

use super::super::super::markdown::DIAGRAM_MUTED;
use super::super::panel::Tone as Hue;
use super::super::shade::Look;
use super::super::tone::{Tone, ink};
use super::canvas::{BODY, Canvas, LINE, Label, SMALL, Text, width};
use super::{titled, unquote};
use crate::ui::tokens::size;

const SIZE: f64 = 360.0;
const DOT: f64 = 4.0;
const SEAM: f64 = 4.0;
const HEAD: f64 = 40.0;
const LEFT_AXIS: f64 = 30.0;
const HUES: [Hue; 4] = [Hue::Idea, Hue::Accent, Hue::Info, Hue::Warning];

fn ellipsize(text: &str, max_width: f64, font: f64) -> String {
    if width(text, font) <= max_width {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut probe = out.clone();
        probe.push(ch);
        if width(&format!("{probe}…"), font) > max_width {
            break;
        }
        out.push(ch);
    }
    if out.is_empty() {
        out.push_str("…");
    } else {
        out.push('…');
    }
    out
}

fn fit_lines(text: &str, max_width: f64, max_lines: usize, font: f64) -> Text {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };
        if width(&candidate, font) <= max_width || current.is_empty() {
            current = candidate;
        } else {
            lines.push(ellipsize(&current, max_width, font));
            current = word.to_owned();
        }
    }
    if !current.is_empty() {
        lines.push(ellipsize(&current, max_width, font));
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            *last = ellipsize(&format!("{last}…"), max_width, font);
        }
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    let widest = lines.iter().map(|line| width(line, font)).fold(0.0, f64::max);
    Text { lines, width: widest }
}

fn vertical(text: &str, max_chars: usize) -> String {
    let mut chars: Vec<char> = text.chars().collect();
    if chars.len() > max_chars {
        chars.truncate(max_chars.saturating_sub(1));
        chars.push('…');
    }
    chars.into_iter().map(String::from).collect::<Vec<_>>().join("\n")
}

fn axis(rest: &str) -> [String; 2] {
    let (low, high) = rest.split_once("-->").unwrap_or((rest, ""));
    [unquote(low).to_owned(), unquote(high).to_owned()]
}

fn point(rest: &str) -> Option<(f64, f64)> {
    let inside = &rest[rest.find('[')? + 1..rest.find(']')?];
    let (x, y) = inside.split_once(',')?;
    Some((x.trim().parse::<f64>().ok()?.clamp(0.0, 1.0), y.trim().parse::<f64>().ok()?.clamp(0.0, 1.0)))
}

pub(super) fn draw(lines: &[&str], canvas: &mut Canvas) {
    let (title, body) = titled(lines);
    let (mut xs, mut ys, mut names, mut points) = ([String::new(), String::new()], [String::new(), String::new()], [""; 4], Vec::new());
    for line in body {
        if let Some(rest) = line.strip_prefix("x-axis") {
            xs = axis(rest);
        } else if let Some(rest) = line.strip_prefix("y-axis") {
            ys = axis(rest);
        } else if let Some((n, text)) = line.strip_prefix("quadrant-").and_then(|r| r.split_once(' ')) {
            if let Some(slot) = n.parse::<usize>().ok().and_then(|n| n.checked_sub(1)).and_then(|n| names.get_mut(n)) {
                *slot = unquote(text);
            }
        } else if let Some((name, rest)) = line.split_once(':') {
            points.extend(point(rest).map(|(x, y)| (unquote(name), x, y)));
        }
    }
    if points.is_empty() && names.iter().all(|n| n.is_empty()) {
        return;
    }
    let half = SIZE / 2.0;
    let cells = [(half, 0.0), (0.0, 0.0), (0.0, half), (half, half)];
    for (k, &(x, y)) in cells.iter().enumerate() {
        let cell = Rect::new(x, y, x + half, y + half).inflate(-SEAM, -SEAM);
        canvas.shape(RoundedRect::from_rect(cell, size::RADIUS_3XL), Some(Tone::Role(HUES[k], Look::Cell)), None);
        let max = (cell.width() - size::GAP_XL * 2.0).max(1.0);
        let label = fit_lines(names[k], max, 2, BODY);
        let block = Label::block(Point::new(cell.x0 + size::GAP_XL, cell.y0 + size::GAP_XL + LINE / 2.0), &label, BODY, ink(HUES[k])).bold().start(label.width);
        canvas.label(block);
    }
    let mut taken_labels: Vec<Rect> = Vec::new();
    for (name, x, y) in &points {
        let fold = |v: f64| {
            let (start, local) = if v < 0.5 { (0.0, v * 2.0) } else { (half, v * 2.0 - 1.0) };
            start + HEAD + local * (half - HEAD - SEAM * 2.0)
        };
        let at = Point::new(x * SIZE, fold(1.0 - y));
        let cell = match (*x < 0.5, *y < 0.5) {
            (false, false) => 0,
            (true, false) => 1,
            (true, true) => 2,
            (false, true) => 3,
        };
        canvas.shape(Circle::new(at, DOT), Some(Tone::Role(HUES[cell], Look::Ring)), None);
        let right = at.x + DOT + size::GAP_MD;
        let room_right = (SIZE - size::GAP_LG - right).max(0.0);
        let natural = width(name, SMALL);
        let (shown, label_x, align, w) = if natural <= room_right {
            ((*name).to_owned(), right, 0.0, natural)
        } else {
            let left_x = at.x - DOT - size::GAP_MD;
            let room_left = (left_x - size::GAP_LG).max(0.0);
            let label = ellipsize(name, room_left, SMALL);
            let w = width(&label, SMALL);
            (label, left_x, w, w)
        };
        let base_y = at.y.clamp(LINE, SIZE - LINE);
        let left = if align > 0.0 { label_x - w } else { label_x };
        let mut y = base_y;
        let candidates = [0.0, LINE, -LINE, LINE * 2.0, -LINE * 2.0, LINE * 3.0, -LINE * 3.0];
        for offset in candidates {
            let probe = base_y + offset;
            if probe - LINE / 2.0 < 0.0 || probe + LINE / 2.0 > SIZE {
                continue;
            }
            let rect = Rect::new(left, probe - LINE / 2.0, left + w, probe + LINE / 2.0);
            if taken_labels.iter().any(|other| other.intersect(rect).area() > 0.0) {
                continue;
            }
            y = probe;
            break;
        }
        taken_labels.push(Rect::new(left, y - LINE / 2.0, left + w, y + LINE / 2.0));
        canvas.label(Label::new(Point::new(label_x, y), shown, SMALL, DIAGRAM_MUTED).medium().start(align));
    }
    for (k, text) in xs.iter().enumerate() {
        let max = half - size::GAP_LG * 2.0;
        let shown = ellipsize(text, max, SMALL);
        canvas.label(Label::new(Point::new(half * (k as f64 + 0.5), SIZE + LINE), shown, SMALL, DIAGRAM_MUTED).medium());
    }
    let vertical_len = ((half - LINE) / LINE).floor().max(1.0) as usize;
    for (k, text) in ys.iter().enumerate() {
        let shown = vertical(text, vertical_len);
        canvas.label(Label::new(Point::new(-LEFT_AXIS / 2.0, SIZE - half * (k as f64 + 0.5)), shown, SMALL, DIAGRAM_MUTED).medium());
    }
    canvas.title(title, Vec::new());
}

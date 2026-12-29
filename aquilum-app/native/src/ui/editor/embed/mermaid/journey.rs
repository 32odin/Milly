use masonry::kurbo::{BezPath, Circle, Line, Point, Rect, RoundedRect};

use super::super::super::markdown::SECONDARY;
use super::super::panel::Tone as Hue;
use super::super::shade::Look;
use super::super::tone::{Tone, ink};
use super::canvas::{Canvas, LINK, Label, Pen, SMALL, Text, width};
use super::shape::polygon;
use super::{hue, titled, unquote};
use crate::ui::tokens::size;

const LEFT: f64 = 150.0;
const GAP: f64 = 12.0;
const TASK_TOP: f64 = 28.0;
const BAND_PAD: f64 = 8.0;
const AXIS_GAP: f64 = 30.0;
const LEVEL: f64 = 32.0;
const FACE: f64 = 11.0;
const FACE_TOP: f64 = 38.0;
const DOT: f64 = 3.4;

struct Step {
    name: String,
    score: u8,
    actors: Vec<String>,
    section: Option<usize>,
}

fn ellipsize(text: &str, max_width: f64) -> String {
    if width(text, SMALL) <= max_width {
        return text.to_owned();
    }
    let mut out = String::new();
    for ch in text.chars() {
        let mut probe = out.clone();
        probe.push(ch);
        if width(&format!("{probe}…"), SMALL) > max_width {
            break;
        }
        out.push(ch);
    }
    out.push('…');
    out
}

fn fit_lines(text: &str, max_width: f64, max_lines: usize) -> Text {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };
        if width(&candidate, SMALL) <= max_width || current.is_empty() {
            current = candidate;
        } else {
            lines.push(ellipsize(&current, max_width));
            current = word.to_owned();
        }
    }
    if !current.is_empty() {
        lines.push(ellipsize(&current, max_width));
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
        if let Some(last) = lines.last_mut() {
            *last = ellipsize(&format!("{last}…"), max_width);
        }
    }
    let widest = lines.iter().map(|line| width(line, SMALL)).fold(0.0, f64::max);
    Text { lines, width: widest }
}

fn mood(score: u8) -> Hue {
    match score {
        4.. => Hue::Success,
        3 => Hue::Warning,
        _ => Hue::Danger,
    }
}

fn face(canvas: &mut Canvas, at: Point, score: u8) {
    let hue = mood(score);
    canvas.shape(Circle::new(at, FACE), Some(Tone::Role(hue, Look::Tile)), Some(Pen::new(Tone::Ink(hue), LINK * 0.9)));
    for side in [-1.0, 1.0] {
        canvas.shape(Circle::new(at + (side * 4.0, -3.0), 1.4), Some(Tone::Ink(hue)), None);
    }
    let mut mouth = BezPath::new();
    mouth.move_to(at + (-4.5, 2.0));
    if score >= 4 {
        mouth.quad_to(at + (0.0, 6.5), at + (4.5, 2.0));
    } else if score == 3 {
        mouth.line_to(at + (4.5, 2.0));
    } else {
        mouth.quad_to(at + (0.0, -2.5), at + (4.5, 2.0));
    }
    canvas.shape(mouth, None, Some(Pen::new(Tone::Ink(hue), 1.4).softened()));
}

pub(super) fn draw(lines: &[&str], canvas: &mut Canvas) {
    let (title, body) = titled(lines);
    let (mut sections, mut steps) = (Vec::new(), Vec::<Step>::new());
    for line in body {
        if let Some(rest) = line.strip_prefix("section ") {
            sections.push(unquote(rest));
        } else if let Some((name, rest)) = line.split_once(':') {
            let mut parts = rest.splitn(2, ':');
            let score = parts.next().unwrap_or_default().trim().parse::<u8>().unwrap_or(3).clamp(1, 5);
            let actors: Vec<String> = parts
                .next()
                .map(|list| list.split(',').map(str::trim).filter(|name| !name.is_empty()).map(str::to_owned).collect())
                .unwrap_or_default();
            steps.push(Step {
                name: unquote(name).to_owned(),
                score,
                actors,
                section: sections.len().checked_sub(1),
            });
        }
    }
    if steps.is_empty() {
        return;
    }
    let mut actors: Vec<String> = Vec::new();
    for step in &steps {
        for actor in &step.actors {
            if !actors.iter().any(|known| known == actor) {
                actors.push(actor.clone());
            }
        }
    }
    let actor_hue = |name: &str| actors.iter().position(|actor| actor == name).map_or(hue(0), hue);
    let chart = (canvas.room() - LEFT).max(120.0);
    let natural = 150.0;
    let width = ((chart - GAP * (steps.len().saturating_sub(1)) as f64) / steps.len() as f64).clamp(76.0, natural);
    let total = width * steps.len() as f64 + GAP * (steps.len().saturating_sub(1)) as f64;
    let left = LEFT + ((chart - total) / 2.0).max(0.0);
    let xs: Vec<f64> = (0..steps.len()).map(|i| left + i as f64 * (width + GAP)).collect();
    let labels: Vec<Text> = steps.iter().map(|step| fit_lines(&step.name, (width - 20.0).max(1.0), 2)).collect();
    let max_lines = labels.iter().map(|label| label.lines.len()).max().unwrap_or(1).max(1);
    let task_h = (size::SPACE_20 + max_lines as f64 * 16.0).max(42.0);
    let band_top = 0.0;
    let band_h = TASK_TOP + task_h + BAND_PAD;
    let band_hue = |section: usize| hue(section);

    for (k, name) in sections.iter().enumerate() {
        let cols: Vec<f64> = steps.iter().zip(&xs).filter(|(step, _)| step.section == Some(k)).map(|(_, &x)| x).collect();
        if let (Some(a), Some(b)) = (cols.first(), cols.last()) {
            let rect = Rect::new(a - BAND_PAD, band_top, b + width + BAND_PAD, band_h);
            canvas.shape(RoundedRect::from_rect(rect, size::RADIUS_LG), Some(Tone::Role(band_hue(k), Look::Bound)), None);
            canvas.label(Label::new(Point::new((rect.x0 + rect.x1) / 2.0, band_top + 14.0), *name, SMALL, ink(band_hue(k))).bold());
        }
    }

    let axis_y = TASK_TOP + task_h + AXIS_GAP;
    let axis_start = left - BAND_PAD;
    let axis_end = left + total + BAND_PAD + 10.0;
    for (i, step) in steps.iter().enumerate() {
        let x = xs[i];
        let center = x + width / 2.0;
        let face_y = axis_y + FACE_TOP + f64::from(5 - step.score) * LEVEL;
        canvas.shape(Line::new(Point::new(center, TASK_TOP + task_h + 2.0), Point::new(center, face_y)), None, Some(Pen::border(Tone::Grid).dashed()));
        let card = Rect::new(x, TASK_TOP, x + width, TASK_TOP + task_h);
        let hue0 = step.actors.first().map_or_else(|| hue(i), |actor| actor_hue(actor));
        canvas.shape(RoundedRect::from_rect(card, size::RADIUS_MD), Some(Tone::Panel(hue0)), None);
        canvas.label(Label::block(Point::new(center, TASK_TOP + task_h / 2.0), &labels[i], SMALL, ink(hue0)).medium());
        let max_dots = ((width - 18.0) / 8.0).floor().max(1.0) as usize;
        for (j, actor) in step.actors.iter().take(max_dots).enumerate() {
            let at = Point::new(x + 9.0 + j as f64 * 8.0, TASK_TOP + 9.0);
            canvas.shape(Circle::new(at, DOT), Some(Tone::Solid(actor_hue(actor))), None);
        }
        face(canvas, Point::new(center, face_y), step.score);
    }

    canvas.shape(Line::new(Point::new(axis_start, axis_y), Point::new(axis_end, axis_y)), None, Some(Pen::new(Tone::Edge, LINK).softened()));
    canvas.shape(
        polygon(&[
            Point::new(axis_end + 9.0, axis_y),
            Point::new(axis_end - 1.0, axis_y - 5.0),
            Point::new(axis_end - 1.0, axis_y + 5.0),
        ], true),
        Some(Tone::Edge),
        None,
    );

    let legend_x = 10.0;
    let mut legend_y = 22.0;
    for actor in &actors {
        let color = actor_hue(actor);
        canvas.shape(Circle::new(Point::new(legend_x + DOT, legend_y), DOT), Some(Tone::Solid(color)), None);
        canvas.label(Label::new(Point::new(legend_x + DOT * 2.0 + size::GAP_MD, legend_y), actor.as_str(), SMALL, SECONDARY).medium().start(0.0));
        legend_y += 18.0;
    }
    canvas.title(title, Vec::new());
}

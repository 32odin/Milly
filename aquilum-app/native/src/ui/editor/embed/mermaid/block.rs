use std::collections::HashMap;

use masonry::kurbo::{Point, Rect, RoundedRect};
use mermaid_rs_renderer::NodeShape;

use super::super::super::markdown::{SECONDARY, TEXT};
use super::super::panel::Tone as Hue;
use super::super::tone::{Tone, ink};
use super::canvas::{BODY, CAPTION, Canvas, FONT, Label, Pen, Text, single};
use super::graph::edge;
use super::scene::Wire;
use super::layout::{NODE_GAP, RANK_GAP, measure};
use super::shape::{Node, opening, polygon};
use super::{arrow, hue, unquote};
use crate::ui::tokens::size;

const PAD: f64 = 12.0;
const MIN: f64 = 96.0;
const ARROW_HEAD: f64 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ArrowDir {
    Left,
    Right,
    Up,
    Down,
}

enum Kind<'a> {
    Leaf(&'a str, Text, NodeShape, (f64, f64)),
    Arrow(&'a str, Text, (f64, f64), ArrowDir),
    Space,
    Group(&'a str, Option<Text>, usize, Vec<Cell<'a>>),
}

struct Cell<'a> {
    kind: Kind<'a>,
    span: usize,
}

type Link<'a> = (&'a str, &'a str, Option<String>, bool);

fn tokens(line: &str) -> Vec<&str> {
    let (mut out, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, None);
    for (i, c) in line.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '[' | '(' | '{' if !quoted => depth += 1,
            ']' | ')' | '}' if !quoted => depth -= 1,
            _ => {}
        }
        if c.is_whitespace() && depth <= 0 && !quoted {
            out.extend(start.take().map(|s| &line[s..i]));
        } else if start.is_none() {
            start = Some(i);
        }
    }
    out.extend(start.map(|s| &line[s..]));
    out
}

fn split_span(token: &str) -> (&str, usize) {
    let spanned = token.rsplit_once(':').filter(|(_, s)| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()));
    spanned.map_or((token, 1), |(body, span)| (body, span.parse().unwrap_or(1).max(1)))
}

/// Extracts the visible label from the shape suffix of one block token.
fn label_of(rest: &str) -> String {
    let start = match rest.find(['[', '(', '{']) {
        Some(at) => at,
        None => return unquote(rest).to_owned(),
    };
    let open = rest[start..].chars().next().unwrap_or('[');
    let (mut depth, mut quoted, mut end) = (0i32, false, None);
    let close = match open {
        '(' => ')',
        '{' => '}',
        _ => ']',
    };
    for (i, ch) in rest[start..].char_indices() {
        match ch {
            '"' => quoted = !quoted,
            c if !quoted && (c == open || (open == '[' && c == '[')) => depth += 1,
            c if !quoted && c == close => {
                depth -= 1;
                if depth == 0 {
                    end = Some(start + i);
                    break;
                }
            }
            _ => {}
        }
    }
    let inner = end.map_or(&rest[start + 1..], |at| &rest[start + 1..at]);
    let cleaned = inner.trim().trim_matches(|c| "[](){}<>/\\\"".contains(c));
    unquote(cleaned).to_owned()
}

fn id_of(body: &str) -> &str {
    let cut = body.find(['[', '(', '{', '>', '<']).unwrap_or(body.len());
    body[..cut].trim()
}

fn arrow_dir(rest: &str) -> Option<ArrowDir> {
    let lower = rest.to_lowercase();
    [
        ("(right)", ArrowDir::Right),
        ("(left)", ArrowDir::Left),
        ("(up)", ArrowDir::Up),
        ("(down)", ArrowDir::Down),
    ]
    .into_iter()
    .find_map(|(token, dir)| lower.ends_with(token).then_some(dir))
}

fn leaf(token: &str) -> Cell<'_> {
    let (body, span) = split_span(token);
    if body == "space" {
        return Cell { kind: Kind::Space, span };
    }
    let id = id_of(body);
    let rest = &body[id.len()..];
    let label = if rest.is_empty() { id } else { &rest };
    let shown = if rest.is_empty() { id.to_owned() } else { label_of(label) };
    if rest.starts_with('<')
        && let Some(dir) = arrow_dir(rest)
    {
        let (text, (w, h)) = measure(NodeShape::Rectangle, &shown);
        let dims = match dir {
            ArrowDir::Left | ArrowDir::Right => (w + ARROW_HEAD, h + size::GAP_MD),
            ArrowDir::Up | ArrowDir::Down => (w + size::GAP_LG, h + ARROW_HEAD),
        };
        return Cell { kind: Kind::Arrow(id, text, dims, dir), span };
    }
    let shape = if rest.starts_with('<') { NodeShape::Asymmetric } else { opening(rest) };
    let (text, dims) = measure(shape, &shown);
    Cell { kind: Kind::Leaf(id, text, shape, dims), span }
}

fn block_token(token: &str) -> Option<(&str, Option<Text>, usize)> {
    let rest = token.strip_prefix("block:")?;
    let (body, span) = split_span(rest);
    let id = id_of(body);
    if id.is_empty() {
        return None;
    }
    let label = &body[id.len()..];
    let title = (!label.is_empty()).then(|| measure(NodeShape::Rectangle, &label_of(label)).0);
    Some((id, title, span))
}

fn link(line: &str) -> Option<Link<'_>> {
    let (at, len, head) = [("-->", true), ("==>", true), ("---", false)].iter().find_map(|(a, head)| line.find(a).map(|i| (i, a.len(), *head)))?;
    let (left, right) = (&line[..at], line[at + len..].trim());
    let (from, label) = left.split_once("--").map_or((left.trim(), None), |(f, l)| (f.trim(), Some(unquote(l).to_owned())));
    let (label, to) = right.strip_prefix('|').and_then(|r| r.split_once('|')).map_or((label, right), |(l, t)| (Some(unquote(l).to_owned()), t.trim()));
    Some((from, to, label.filter(|l| !l.is_empty()), head))
}

fn directive(line: &str) -> bool {
    line.starts_with("style ") || line.starts_with("classDef ") || line.starts_with("class ") || line.starts_with("linkStyle ") || line.starts_with("direction ")
}

fn grid<'a>(lines: &[&'a str], i: &mut usize, links: &mut Vec<Link<'a>>) -> (usize, Vec<Cell<'a>>) {
    let (mut columns, mut cells) = (0, Vec::new());
    while *i < lines.len() {
        let line = lines[*i].trim();
        *i += 1;
        if line == "end" {
            break;
        }
        if let Some(n) = line.strip_prefix("columns ") {
            columns = n.trim().parse().unwrap_or(0);
        } else if directive(line) {
            continue;
        } else if let Some(l) = link(line) {
            links.push(l);
        } else {
            for token in tokens(line) {
                if let Some((id, title, span)) = block_token(token) {
                    let (inner, kids) = grid(lines, i, links);
                    cells.push(Cell { kind: Kind::Group(id, title, inner, kids), span });
                } else {
                    cells.push(leaf(token));
                }
            }
        }
    }
    (columns, cells)
}

fn fitted(shape: NodeShape, cell: Rect, dims: (f64, f64)) -> Rect {
    match shape {
        NodeShape::Circle | NodeShape::DoubleCircle | NodeShape::Diamond => Rect::from_center_size(cell.center(), dims),
        _ => cell,
    }
}

fn natural(cells: &[Cell]) -> f64 {
    cells.iter().map(|c| match &c.kind {
        Kind::Leaf(.., dims) if c.span == 1 => dims.0,
        Kind::Arrow(.., dims, _) if c.span == 1 => dims.0,
        Kind::Group(_, _, _, kids) => natural(kids),
        _ => 0.0,
    }).fold(MIN, f64::max)
}

fn title_height(title: &Option<Text>) -> f64 {
    title.as_ref().map_or(0.0, |text| text.height() * CAPTION / FONT + size::GAP_SM)
}

fn lay<'a>(cells: &'a [Cell<'a>], columns: usize, origin: Point, width: f64, out: &mut Vec<(Rect, &'a Kind<'a>)>) -> f64 {
    let columns = if columns == 0 { cells.iter().map(|c| c.span).sum::<usize>().max(1) } else { columns };
    let col = (width - NODE_GAP * (columns - 1) as f64) / columns as f64;
    let (mut c, mut y, mut tall, mut row) = (0, origin.y, 0.0f64, Vec::new());
    let stretch = |row: &mut Vec<usize>, tall: f64, out: &mut Vec<(Rect, &'a Kind<'a>)>| row.drain(..).for_each(|k| out[k].0.y1 = out[k].0.y0 + tall);
    for cell in cells {
        let span = cell.span.min(columns);
        if c + span > columns {
            stretch(&mut row, tall, out);
            (c, y, tall) = (0, y + tall + RANK_GAP, 0.0);
        }
        let (x, w) = (origin.x + c as f64 * (col + NODE_GAP), span as f64 * col + (span - 1) as f64 * NODE_GAP);
        let high = match &cell.kind {
            Kind::Group(_, title, inner, kids) => {
                let at = out.len();
                out.push((Rect::ZERO, &cell.kind));
                let head = PAD + title_height(title);
                let high = lay(kids, *inner, Point::new(x + PAD, y + head), (w - PAD * 2.0).max(1.0), out) + head + PAD;
                out[at].0 = Rect::new(x, y, x + w, y + high);
                high
            }
            Kind::Leaf(.., dims) => {
                row.push(out.len());
                out.push((Rect::new(x, y, x + w, y + dims.1), &cell.kind));
                dims.1
            }
            Kind::Arrow(_, _, dims, _) => {
                row.push(out.len());
                out.push((Rect::new(x, y, x + w, y + dims.1), &cell.kind));
                dims.1
            }
            Kind::Space => 0.0,
        };
        (tall, c) = (tall.max(high), c + span);
    }
    stretch(&mut row, tall, out);
    y + tall - origin.y
}

pub(super) fn draw(lines: &[&str], canvas: &mut Canvas) {
    let (mut i, mut links) = (0, Vec::new());
    let (columns, cells) = grid(lines, &mut i, &mut links);
    let count = if columns == 0 { cells.iter().map(|c| c.span).sum::<usize>() } else { columns };
    if count == 0 {
        return;
    }
    let mut out = Vec::new();
    lay(&cells, columns, Point::ZERO, count as f64 * natural(&cells) + NODE_GAP * (count - 1) as f64, &mut out);
    let mut nodes: HashMap<&str, Node> = HashMap::new();
    let hues: HashMap<&str, Hue> = out
        .iter()
        .filter_map(|(_, kind)| match kind {
            Kind::Leaf(id, ..) | Kind::Arrow(id, ..) => Some(*id),
            _ => None,
        })
        .enumerate()
        .map(|(i, id)| (id, hue(i)))
        .collect();
    for (r, kind) in &out {
        match kind {
            Kind::Leaf(id, _, shape, dims) => _ = nodes.insert(id, Node { rect: fitted(*shape, *r, *dims), shape: *shape }),
            Kind::Arrow(id, ..) => _ = nodes.insert(id, Node { rect: *r, shape: NodeShape::Rectangle }),
            Kind::Group(id, title, ..) => {
                canvas.shape(RoundedRect::from_rect(*r, size::RADIUS_XL), None, Some(Pen::border(Tone::Border)));
                if let Some(title) = title {
                    canvas.label(Label::block(Point::new(r.x0 + PAD, r.y0 + PAD / 2.0 + title_height(&Some(title.clone())) / 2.0), title, CAPTION, SECONDARY).start(title.width * CAPTION / FONT).bold());
                }
                if !id.is_empty() {
                    nodes.insert(id, Node { rect: *r, shape: NodeShape::Rectangle });
                }
            }
            Kind::Space => {}
        }
    }
    for (from, to, label, head) in &links {
        let (Some(a), Some(b)) = (nodes.get(from), nodes.get(to)) else { continue };
        let walls: Vec<_> = nodes.iter().filter(|(id, _)| *id != from && *id != to).map(|(_, n)| n.rect).collect();
        let wire = Wire::between(edge(from, to, label.clone(), (false, *head)), label.as_deref().map(single), *a, *b, arrow::sides(*a, *b, &walls));
        arrow::edges(&[wire], &nodes, true, |_| (hues.get(from).map_or(Tone::Edge, |&h| Tone::Ink(h)), hues.get(to).copied()), canvas);
    }
    for (r, kind) in &out {
        match kind {
            Kind::Leaf(id, text, shape, dims) => {
                let node = Node { rect: fitted(*shape, *r, *dims), shape: *shape };
                let h = hues.get(id).copied();
                if let (Some(outline), Some(h)) = (node.outline(), h) {
                    canvas.shape(outline, Some(Tone::Panel(h)), None);
                }
                canvas.label(match h {
                    Some(h) => Label::block(r.center(), text, BODY, ink(h)).bold(),
                    None => Label::block(r.center(), text, FONT, TEXT),
                });
            }
            Kind::Arrow(id, text, dims, dir) => {
                let h = hues.get(id).copied().unwrap_or(Hue::Accent);
                let rect = fitted(NodeShape::Rectangle, *r, *dims);
                let (x0, y0, x1, y1) = (rect.x0, rect.y0, rect.x1, rect.y1);
                let (cx, cy) = (rect.center().x, rect.center().y);
                let head = ARROW_HEAD.min(rect.width().min(rect.height()) * 0.45);
                let points = match dir {
                    ArrowDir::Right => vec![Point::new(x0, y0), Point::new(x1 - head, y0), Point::new(x1, cy), Point::new(x1 - head, y1), Point::new(x0, y1)],
                    ArrowDir::Left => vec![Point::new(x1, y0), Point::new(x0 + head, y0), Point::new(x0, cy), Point::new(x0 + head, y1), Point::new(x1, y1)],
                    ArrowDir::Up => vec![Point::new(x0, y1), Point::new(x0, y0 + head), Point::new(cx, y0), Point::new(x1, y0 + head), Point::new(x1, y1)],
                    ArrowDir::Down => vec![Point::new(x0, y0), Point::new(x1, y0), Point::new(x1, y1 - head), Point::new(cx, y1), Point::new(x0, y1 - head)],
                };
                canvas.shape(polygon(&points, true), Some(Tone::Panel(h)), None);
                let shift = match dir {
                    ArrowDir::Right => Point::new(-head / 2.0, 0.0),
                    ArrowDir::Left => Point::new(head / 2.0, 0.0),
                    ArrowDir::Up => Point::new(0.0, head / 2.0),
                    ArrowDir::Down => Point::new(0.0, -head / 2.0),
                };
                canvas.label(Label::block(Point::new(cx, cy) + shift.to_vec2(), text, BODY, ink(h)).bold());
            }
            _ => {}
        }
    }
}

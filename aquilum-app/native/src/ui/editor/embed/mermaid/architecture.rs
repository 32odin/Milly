use std::collections::{BTreeSet, HashMap, VecDeque};

use masonry::kurbo::{BezPath, Circle, Line, Point, Rect, RoundedRect};
use mermaid_rs_renderer::{Graph, NodeShape, Subgraph};

use super::super::panel::Tone as Hue;
use super::super::tone::Tone;
use super::canvas::{Canvas, LINE, Pen};
use super::graph::{draw as paint, edge};
use super::layout::measure;
use super::scene::{Frame, Placed, Scene, Wire};
use super::shape::{Node, Side};
use super::unquote;

const ACROSS: f64 = 96.0;
const DOWN: f64 = 80.0;
const PAD: f64 = 16.0;

type Cell = (i32, i32);

fn shape(kind: &str) -> NodeShape {
    match kind {
        "database" | "disk" => NodeShape::Cylinder,
        _ => NodeShape::Rectangle,
    }
}

/// Splits the trailing ` in parent` clause outside labels and shape brackets.
fn item(rest: &str) -> (&str, &str, &str, Option<&str>) {
    let mut depth = 0i32;
    let mut cut = None;
    for (i, ch) in rest.char_indices() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if depth == 0 && rest[i..].starts_with(" in ") {
            cut = Some(i);
            break;
        }
    }
    let (head, parent) = cut.map_or((rest, None), |at| (&rest[..at], Some(rest[at + 4..].trim())));
    let head = head.trim();
    let id = &head[..head.find(['(', '[']).unwrap_or(head.len())];
    let between = |a: char, b: char| head.find(a).zip(head.rfind(b)).filter(|(x, y)| y > x).map(|(x, y)| &head[x + 1..y]);
    (id, between('(', ')').unwrap_or_default(), between('[', ']').map_or(id, unquote), parent)
}

fn end(part: &str) -> (&str, Side) {
    let part = part.trim().trim_matches(['<', '>']).trim();
    let (a, b) = part.split_once(':').unwrap_or((part, ""));
    let (id, side) = if a.len() == 1 && !b.is_empty() { (b, a) } else { (a, b) };
    let side = match side.trim() {
        "L" => Side::Left,
        "T" => Side::Top,
        "B" => Side::Bottom,
        _ => Side::Right,
    };
    (id.split('{').next().unwrap_or(id).trim(), side)
}

fn step(side: Side) -> Cell {
    match side {
        Side::Left => (-1, 0),
        Side::Right => (1, 0),
        Side::Top => (0, -1),
        Side::Bottom => (0, 1),
    }
}

fn put<'a>(id: &'a str, mut at: Cell, d: Cell, cells: &mut HashMap<&'a str, Cell>, taken: &mut HashMap<Cell, &'a str>) {
    while taken.contains_key(&at) {
        at = (at.0 + d.0, at.1 + d.1);
    }
    cells.insert(id, at);
    taken.insert(at, id);
}

fn words(line: &str) -> (&str, &str) {
    let line = line.trim();
    line.split_once(char::is_whitespace).unwrap_or((line, ""))
}

pub(super) fn scene(lines: &[&str]) -> Option<(Graph, Scene)> {
    let mut graph = Graph::new();
    let (mut parents, mut groups, mut links) = (HashMap::new(), HashMap::new(), Vec::new());
    for line in lines {
        let (word, rest) = words(line);
        if matches!(word, "group" | "service" | "junction") {
            let (id, kind, label, parent) = item(rest);
            parents.extend(parent.map(|p| (id, p)));
            match word {
                "group" => {
                    groups.insert(id, graph.subgraphs.len());
                    graph.subgraphs.push(Subgraph { id: None, label: label.to_owned(), nodes: Vec::new(), direction: None, icon: None });
                }
                "junction" => graph.ensure_node(id, Some(String::new()), Some(NodeShape::Circle)),
                _ => graph.ensure_node(id, Some(label.to_owned()), Some(shape(kind))),
            }
        } else if let Some((left, right)) = line.split_once("--") {
            let ((from, a), (to, b)) = (end(left), end(right));
            graph.ensure_node(from, None, None);
            graph.ensure_node(to, None, None);
            links.push((from, to, [a, b], (left.trim_end().ends_with('<'), right.trim_start().starts_with('>'))));
        }
    }
    let mut ids: Vec<&str> = graph.nodes.keys().map(String::as_str).collect();
    ids.sort_by_key(|id| graph.node_order.get(*id).copied().unwrap_or(usize::MAX));
    if ids.is_empty() {
        return None;
    }
    let (mut cells, mut taken) = (HashMap::new(), HashMap::new());
    for &start in &ids {
        if cells.contains_key(start) {
            continue;
        }
        let right = taken.keys().map(|c: &Cell| c.0).max().map_or(0, |x| x + 2);
        put(start, (right, 0), (0, 1), &mut cells, &mut taken);
        let mut queue = VecDeque::from([start]);
        while let Some(u) = queue.pop_front() {
            for &(from, to, sides, _) in &links {
                let (v, side) = if from == u { (to, sides[0]) } else if to == u { (from, sides[1]) } else { continue };
                if cells.contains_key(v) {
                    continue;
                }
                let (here, d) = (cells[u], step(side));
                put(v, (here.0 + d.0, here.1 + d.1), d, &mut cells, &mut taken);
                queue.push_back(v);
            }
        }
    }
    let sizes: HashMap<&str, _> = ids.iter().map(|&id| (id, measure(graph.nodes[id].shape, &graph.nodes[id].label))).collect();
    let (xs, ys): (BTreeSet<i32>, BTreeSet<i32>) = (cells.values().map(|c| c.0).collect(), cells.values().map(|c| c.1).collect());
    let span = |axis: &BTreeSet<i32>, of: &dyn Fn(&str) -> (i32, f64), gap: f64| {
        let wide = |k: i32| ids.iter().map(|&id| of(id)).filter(|(c, _)| *c == k).map(|(_, w)| w).fold(0.0, f64::max);
        let mut at = 0.0;
        let mut out = HashMap::new();
        for &k in axis {
            out.insert(k, (at, wide(k)));
            at += wide(k) + gap;
        }
        out
    };
    let cols = span(&xs, &|id| (cells[id].0, sizes[id].1.0), ACROSS);
    let rows = span(&ys, &|id| (cells[id].1, sizes[id].1.1), DOWN);
    let rect = |id: &str| {
        let ((x, w), (y, h), (cw, ch)) = (cols[&cells[id].0], rows[&cells[id].1], sizes[id].1);
        Rect::from_center_size((x + w / 2.0, y + h / 2.0), (cw, ch))
    };
    for &id in &ids {
        let at = parents.get(id).copied();
        let mut group = at;
        while let Some(g) = group {
            if let Some(&k) = groups.get(g) {
                graph.subgraphs[k].nodes.push(id.to_owned());
            }
            group = parents.get(g).copied();
        }
    }
    let live: Vec<usize> = (0..graph.subgraphs.len()).filter(|&k| !graph.subgraphs[k].nodes.is_empty()).collect();
    let group_parent: HashMap<usize, usize> = groups
        .iter()
        .filter_map(|(child, &k)| parents.get(*child).and_then(|parent| groups.get(*parent).map(|&p| (k, p))))
        .collect();
    let depth = |mut k: usize| {
        let mut depth = 0;
        while let Some(&p) = group_parent.get(&k) {
            depth += 1;
            k = p;
        }
        depth
    };
    let mut order = live.clone();
    order.sort_by_key(|&k| std::cmp::Reverse(depth(k)));
    let mut boxes: HashMap<usize, Rect> = HashMap::new();
    for &k in &order {
        let members = &graph.subgraphs[k].nodes;
        let content = members
            .iter()
            .map(|n| rect(n))
            .chain(boxes.iter().filter(|(o, _)| group_parent.get(o) == Some(&k)).map(|(_, r)| *r))
            .reduce(|a, b| a.union(b))
            .unwrap_or_default();
        boxes.insert(k, Rect::new(content.x0 - PAD, content.y0 - PAD - LINE, content.x1 + PAD, content.y1 + PAD));
    }
    // A node that is not declared `in` a group must never visually fall inside
    // that group's frame just because it occupies a cell between its members.
    let mut placed: HashMap<&str, Rect> = HashMap::new();
    for &id in &ids {
        let mut r = rect(id);
        let size = r.size();
        for &k in &live {
            if graph.subgraphs[k].nodes.iter().any(|n| n == id) {
                continue;
            }
            let frame = boxes[&k];
            if r.center().x > frame.x0 && r.center().x < frame.x1 && r.center().y > frame.y0 && r.center().y < frame.y1 {
                r = Rect::from_center_size(Point::new(r.center().x, frame.y1 + PAD + size.height / 2.0), size);
            }
        }
        placed.insert(id, r);
    }
    let mut scene = Scene::default();
    for &id in &ids {
        scene.nodes.insert(id.to_owned(), Placed { rect: placed[id], shape: graph.nodes[id].shape, label: sizes[id].0.clone(), hidden: false });
    }
    for &k in &live {
        scene.frames.push(Frame { rect: boxes[&k], title: measure(NodeShape::Rectangle, &graph.subgraphs[k].label).0 });
    }
    for &(from, to, sides, arrows) in &links {
        let node = |id: &str| Node { rect: placed[id], shape: graph.nodes[id].shape };
        scene.wires.push(Wire::between(edge(from, to, None, arrows), None, node(from), node(to), sides));
    }
    Some((graph, scene))
}

fn draw_icon(canvas: &mut Canvas, kind: &str, at: Point, h: Hue) {
    let pen = Pen::new(Tone::Ink(h), 1.4).softened();
    let badge = Rect::from_center_size(at, (20.0, 20.0));
    canvas.shape(RoundedRect::from_rect(badge, 6.0), Some(Tone::Panel(h)), Some(Pen::border(Tone::Ink(h))));
    match kind {
        "database" => {
            let r = Rect::from_center_size(at, (13.0, 13.0));
            canvas.shape(RoundedRect::from_rect(r, 4.0), None, Some(pen));
            canvas.shape(Line::new((r.x0 + 2.0, at.y - 1.5), (r.x1 - 2.0, at.y - 1.5)), None, Some(pen));
            canvas.shape(Line::new((r.x0 + 2.0, at.y + 2.0), (r.x1 - 2.0, at.y + 2.0)), None, Some(pen));
        }
        "disk" => {
            let r = Rect::from_center_size((at.x, at.y + 1.0), (14.0, 10.0));
            canvas.shape(RoundedRect::from_rect(r, 5.0), None, Some(pen));
            canvas.shape(Circle::new((at.x, at.y + 1.0), 1.4), Some(Tone::Ink(h)), None);
        }
        "cloud" => {
            let mut cloud = BezPath::new();
            cloud.move_to((at.x - 6.0, at.y + 3.5));
            cloud.curve_to((at.x - 8.0, at.y - 1.5), (at.x - 3.0, at.y - 4.0), (at.x - 1.0, at.y - 2.5));
            cloud.curve_to((at.x + 1.0, at.y - 6.0), (at.x + 6.0, at.y - 4.0), (at.x + 5.0, at.y - 0.5));
            cloud.curve_to((at.x + 8.5, at.y - 0.5), (at.x + 7.5, at.y + 3.5), (at.x + 4.5, at.y + 3.5));
            cloud.line_to((at.x - 6.0, at.y + 3.5));
            canvas.shape(cloud, None, Some(pen));
        }
        "internet" => {
            canvas.shape(Circle::new(at, 7.0), None, Some(pen));
            canvas.shape(Line::new((at.x - 7.0, at.y), (at.x + 7.0, at.y)), None, Some(pen));
            let mut meridian = BezPath::new();
            meridian.move_to((at.x, at.y - 7.0));
            meridian.curve_to((at.x - 4.5, at.y - 2.0), (at.x - 4.5, at.y + 2.0), (at.x, at.y + 7.0));
            meridian.curve_to((at.x + 4.5, at.y + 2.0), (at.x + 4.5, at.y - 2.0), (at.x, at.y - 7.0));
            canvas.shape(meridian, None, Some(pen));
        }
        "server" => {
            let r = Rect::from_center_size(at, (14.0, 14.0));
            canvas.shape(RoundedRect::from_rect(r, 3.0), None, Some(pen));
            for y in [-2.5, 2.5] {
                canvas.shape(Circle::new((at.x - 4.0, at.y + y), 1.0), Some(Tone::Ink(h)), None);
                canvas.shape(Line::new((at.x - 1.0, at.y + y), (at.x + 5.0, at.y + y)), None, Some(pen));
            }
        }
        _ => {
            let r = Rect::from_center_size(at, (12.0, 12.0));
            canvas.shape(RoundedRect::from_rect(r, 3.0), None, Some(pen));
        }
    }
}

pub(super) fn draw(lines: &[&str], canvas: &mut Canvas) {
    if let Some((graph, scene)) = scene(lines) {
        paint(&graph, &scene, &[], canvas);
        for line in lines {
            let (word, rest) = words(line);
            if word != "service" {
                continue;
            }
            let (id, kind, _, _) = item(rest);
            if let Some(node) = scene.nodes.get(id) {
                let h = match kind {
                    "database" | "disk" => Hue::Idea,
                    _ => Hue::Accent,
                };
                draw_icon(canvas, kind, Point::new(node.rect.x0 - 6.0, node.rect.center().y), h);
            }
        }
    }
}

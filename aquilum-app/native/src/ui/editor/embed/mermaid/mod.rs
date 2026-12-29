mod architecture;
mod arrow;
mod block;
mod c4;
mod canvas;
mod class;
#[cfg(test)]
mod check;
mod flowchart;
mod gantt;
mod git;
mod graph;
mod journey;
mod kanban;
mod layout;
mod packet;
mod pie;
mod quadrant;
mod radar;
mod requirement;
mod sankey;
mod scene;
mod sequence;
mod shape;
mod spline;
mod style;
#[cfg(test)]
mod tests;
mod timeline;
mod treemap;
mod xychart;
mod zenuml;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::rc::Rc;
use std::sync::Once;

use masonry::core::BrushIndex;
use masonry::kurbo::Point;
use masonry::parley::{Alignment, Layout};
use mermaid_rs_renderer::{DiagramKind, Edge, Graph, parse_mermaid};

use super::panel::Tone as Hue;
use super::{Drawing, Spec};
use canvas::{Canvas, Label, wrap};
use scene::Scene;

const KEEP: usize = 16;

pub(super) const PALETTE: [Hue; 5] = [Hue::Accent, Hue::Info, Hue::Warning, Hue::Success, Hue::Idea];

pub(super) fn hue(i: usize) -> Hue {
    PALETTE[i % PALETTE.len()]
}

pub(super) fn titled<'a>(lines: &[&'a str]) -> (Option<&'a str>, Vec<&'a str>) {
    let (heads, body): (Vec<&str>, Vec<&str>) = lines.iter().map(|l| l.trim()).partition(|l| l.starts_with("title "));
    (heads.last().map(|l| unquote(&l["title ".len()..])), body)
}

pub(super) fn unquote(text: &str) -> &str {
    text.trim().trim_matches('"').trim()
}

pub(super) fn split(list: &str) -> Vec<&str> {
    let (mut parts, mut depth, mut quoted, mut start) = (Vec::new(), 0i32, false, 0);
    for (i, c) in list.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '[' | '{' | '(' if !quoted => depth += 1,
            ']' | '}' | ')' if !quoted => depth -= 1,
            ',' if depth == 0 && !quoted => {
                parts.push(&list[start..i]);
                start = i + 1;
            }
            _ => {}
        }
    }
    parts.push(&list[start..]);
    parts.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}

pub(super) fn number(value: f64) -> String {
    format!("{value:.2}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

struct Laid {
    graph: Graph,
    scene: Option<Scene>,
    loops: Vec<Edge>,
}

thread_local! {
    static LAID: RefCell<VecDeque<(u64, Option<Rc<Laid>>)>> = const { RefCell::new(VecDeque::new()) };
}

fn lines(source: &str) -> Vec<&str> {
    let mut front = false;
    source
        .lines()
        .map(str::trim_end)
        .filter(|l| {
            let t = l.trim();
            if t == "---" {
                front = !front;
                return false;
            }
            !front && !t.is_empty() && !t.starts_with("%%") && !t.starts_with("title ")
        })
        .collect()
}

/// Finds a diagram title in YAML frontmatter (`title: ...`) or as a
/// top-level `title ...` line, for every Mermaid family.
fn source_title(source: &str) -> Option<String> {
    let all: Vec<&str> = source.lines().map(str::trim).collect();
    let mut start = 0;
    let mut title = None;
    if all.first().copied() == Some("---")
        && let Some(end) = all.iter().skip(1).position(|line| *line == "---").map(|at| at + 1)
    {
        for line in &all[1..end] {
            if let Some(value) = line.strip_prefix("title:") {
                let value = unquote(value);
                if !value.is_empty() {
                    title = Some(value.to_owned());
                }
            }
        }
        start = end + 1;
    }
    if title.is_none() {
        for line in all.iter().skip(start) {
            if let Some(value) = line.strip_prefix("title ") {
                let value = unquote(value);
                if !value.is_empty() {
                    title = Some(value.to_owned());
                }
            }
        }
    }
    title
}

#[cfg(test)]
fn built(source: &str) -> Option<(Graph, Scene)> {
    let lines = lines(source);
    let head = lines.first()?.trim().to_lowercase();
    let body = &lines[1..];
    let laid = |graph: Graph| {
        let scene = layout::lay(&graph, &[], 1.0);
        (graph, scene)
    };
    match head.split(|c: char| c.is_whitespace() || c == ':').next()? {
        "requirementdiagram" => Some(laid(requirement::graph(body))),
        "c4context" | "c4container" | "c4component" | "c4dynamic" | "c4deployment" => Some(laid(c4::graph(body))),
        "architecture-beta" | "architecture" => architecture::scene(body),
        _ => None,
    }
}

fn own(head: &str) -> Option<fn(&[&str], &mut Canvas)> {
    Some(match head.split(|c: char| c.is_whitespace() || c == ':').next()? {
        "timeline" => timeline::draw,
        "gitgraph" if head.contains("tb") => git::down,
        "gitgraph" if head.contains("bt") => git::up,
        "gitgraph" => git::draw,
        "kanban" => kanban::draw,
        "quadrantchart" => quadrant::draw,
        "xychart-beta" | "xychart" if head.contains("horizontal") => xychart::across,
        "xychart-beta" | "xychart" => xychart::draw,
        "journey" => journey::draw,
        "packet-beta" | "packet" => packet::draw,
        "radar-beta" | "radar" => radar::draw,
        "treemap-beta" | "treemap" => treemap::draw,
        "block-beta" | "block" => block::draw,
        "requirementdiagram" => requirement::draw,
        "c4context" | "c4container" | "c4component" | "c4dynamic" | "c4deployment" => c4::draw,
        "architecture-beta" | "architecture" => architecture::draw,
        "zenuml" => zenuml::draw,
        "sankey-beta" | "sankey" => sankey::draw,
        _ => return None,
    })
}

/// Known Mermaid families that are on the official syntax list but do not have
/// a Milly renderer yet. Keeping their names here gives the editor an explicit
/// notice instead of silently dropping the block into plain source.
fn unsupported_family(head: &str) -> Option<&'static str> {
    let key = head.split(|c: char| c.is_whitespace() || c == ':').next()?.to_ascii_lowercase();
    Some(match key.as_str() {
        "agentflow" | "agentflow-beta" => "Agentflow",
        "cynefin" | "cynefin-beta" => "Cynefin",
        "eventmodeling" | "eventmodeling-beta" => "Event Modeling",
        "ishikawa" | "ishikawa-beta" => "Ishikawa",
        "json" | "json-beta" | "yaml" | "yaml-beta" => "JSON / YAML",
        "railroad" | "railroad-beta" | "railroad-ebnf" | "railroad-ebnf-beta" | "railroad-abnf" | "railroad-abnf-beta" | "railroad-peg" | "railroad-peg-beta" => "Railroad",
        "swimlane" | "swimlane-beta" | "swimlanes" | "swimlanes-beta" => "Swimlanes",
        "treeview" | "treeview-beta" => "TreeView",
        "usecase" | "usecase-beta" => "Use case",
        "venn" | "venn-beta" => "Venn",
        "wardley" | "wardley-beta" => "Wardley",
        _ => return None,
    })
}

fn unsupported_card(family: &str, title: Option<&str>, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    let room = (available - super::panel::PAD * 2.0).max(1.0);
    let mut canvas = Canvas::new(room);
    let header = crate::i18n::t_with("diagram.unsupportedTitle", &[("family", family)]);
    canvas.card(Some(&header), Vec::new());
    let hint = crate::i18n::t("diagram.unsupportedHint");
    let block = wrap(&hint, (room * 0.75).max(140.0));
    canvas.label(Label {
        align: Alignment::Start,
        ..Label::block(Point::ORIGIN, &block, style::BODY, crate::ui::editor::markdown::SECONDARY)
    });
    canvas.supply_title(title);
    canvas.finish(available, print, make)
}

/// Narrow screens stack horizontal graph layouts vertically instead of
/// shrinking a wide chain until its labels become unreadable.
const VERTICAL_WIDTH: f64 = 480.0;

pub fn mermaid(source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    let title = source_title(source);
    let lines = lines(source);
    let head = lines.first()?.trim().to_lowercase();
    if let Some(family) = unsupported_family(&head) {
        return unsupported_card(family, title.as_deref(), available, print, make);
    }
    let mut canvas = Canvas::new(available - super::panel::PAD * 2.0);
    if let Some(draw) = own(&head) {
        draw(&lines[1..], &mut canvas);
    } else {
        let vertical = !print && available < VERTICAL_WIDTH;
        let laid = laid_with(source, vertical)?;
        match laid.graph.kind {
            DiagramKind::Sequence => sequence::draw(&laid.graph, &mut canvas),
            DiagramKind::Pie => pie::draw(&laid.graph, available - super::panel::PAD * 2.0, &mut canvas),
            DiagramKind::Gantt => gantt::draw(&laid.graph, &mut canvas),
            _ => graph::draw(&laid.graph, laid.scene.as_ref()?, &laid.loops, &mut canvas),
        }
    }
    canvas.supply_title(title.as_deref());
    canvas.finish(available, print, make)
}

/// Align simple state start markers over their only target without moving them
/// into composite frames or other nodes; complex layouts keep their solved spot.
fn center_state_starts(graph: &Graph, scene: &mut Scene) {
    use masonry::kurbo::Rect;
    use mermaid_rs_renderer::Direction;
    let vertical = matches!(graph.direction, Direction::TopDown | Direction::BottomTop);
    let starts: Vec<String> = scene.nodes.keys().filter(|id| id.starts_with("__start_")).cloned().collect();
    let mut moves = Vec::new();
    for id in starts {
        let Some(node) = scene.nodes.get(&id) else { continue };
        let edges: Vec<_> = graph.edges.iter().filter(|e| e.from == id || e.to == id).collect();
        if edges.len() != 1 {
            continue;
        }
        let edge = edges[0];
        let Some(other) = scene.nodes.get(if edge.from == id { &edge.to } else { &edge.from }) else { continue };
        let old = node.rect;
        let new = if vertical {
            Rect::from_center_size(masonry::kurbo::Point::new(other.rect.center().x, old.center().y), old.size())
        } else {
            Rect::from_center_size(masonry::kurbo::Point::new(old.center().x, other.rect.center().y), old.size())
        };
        let inside = |f: &masonry::kurbo::Rect| f.contains(old.center()) && f.contains(other.rect.center());
        let blocked = scene.frames.iter().any(|f| f.rect.inflate(2.0, 2.0).intersect(new).area() > 0.0 && !inside(&f.rect))
            || scene.nodes.iter().any(|(nid, n)| nid != &id && nid != &edge.from && nid != &edge.to && n.rect.intersect(new).area() > 0.0);
        if !blocked {
            moves.push((id, old.center(), new));
        }
    }
    for (id, old, new) in moves {
        if let Some(node) = scene.nodes.get_mut(&id) {
            node.rect = new;
        }
        let delta = new.center() - old;
        for wire in &mut scene.wires {
            if wire.edge.from != id && wire.edge.to != id {
                continue;
            }
            let near = |p: &masonry::kurbo::Point| (p.x - old.x).abs() + (p.y - old.y).abs();
            let first = wire.points.first().map_or(f64::MAX, near);
            let last = wire.points.last().map_or(f64::MAX, near);
            let index = if first <= last { 0 } else { wire.points.len().saturating_sub(1) };
            if let Some(point) = wire.points.get_mut(index) {
                if first.min(last) < 40.0 {
                    point.x += delta.x;
                    point.y += delta.y;
                }
            }
        }
    }
}

#[cfg(test)]
fn laid(source: &str) -> Option<Rc<Laid>> {
    laid_with(source, false)
}

fn laid_with(source: &str, vertical: bool) -> Option<Rc<Laid>> {
    let vertical_source = vertical.then(|| vertical_source(source)).filter(|text| text.as_ref() != source);
    let source = vertical_source.as_deref().unwrap_or(source);
    let mut hasher = DefaultHasher::new();
    source.hash(&mut hasher);
    let key = hasher.finish();
    LAID.with_borrow_mut(|cache| {
        let entry = match cache.iter().position(|(k, _)| *k == key) {
            Some(i) => cache.remove(i)?,
            None => (key, compute(source).map(Rc::new)),
        };
        if cache.len() >= KEEP {
            cache.pop_front();
        }
        cache.push_back(entry);
        cache.back().and_then(|(_, laid)| laid.clone())
    })
}

/// Rewrites horizontal chart directions to top-down for narrow/mobile layouts.
fn vertical_source(source: &str) -> std::borrow::Cow<'_, str> {
    let mut out = String::with_capacity(source.len());
    let mut changed = false;
    let mut front = false;
    for (index, line) in source.lines().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        let trimmed = line.trim();
        if trimmed == "---" {
            front = !front;
            out.push_str(line);
            continue;
        }
        if front || trimmed.is_empty() || trimmed.starts_with("%%") {
            out.push_str(line);
            continue;
        }
        let rewritten = vertical_line(line);
        changed |= rewritten.is_some();
        out.push_str(rewritten.as_deref().unwrap_or(line));
    }
    if changed { std::borrow::Cow::Owned(out) } else { std::borrow::Cow::Borrowed(source) }
}

fn vertical_line(line: &str) -> Option<String> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    let first_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let first = rest[..first_end].to_ascii_lowercase();
    let allowed = matches!(first.as_str(), "flowchart" | "flowchart-elk" | "graph" | "direction");
    if !allowed {
        return None;
    }
    let after_first = &rest[first_end..];
    let gap = after_first.len() - after_first.trim_start().len();
    let after_dir = &after_first[gap..];
    let dir_end = after_dir.find(char::is_whitespace).unwrap_or(after_dir.len());
    let dir = &after_dir[..dir_end];
    if !matches!(dir, "LR" | "RL" | "lr" | "rl") {
        return None;
    }
    let at = indent + first_end + gap;
    Some(format!("{}TD{}", &line[..at], &line[at + dir.len()..]))
}

fn compute(source: &str) -> Option<Laid> {
    static FONTS: Once = Once::new();
    FONTS.call_once(|| mermaid_rs_renderer::use_fonts(&crate::ui::theme::inter_upright()));
    let normalized = flowchart::normalize(source);
    let mut graph = parse_mermaid(&normalized).ok()?.graph;
    if matches!(graph.kind, DiagramKind::Sequence | DiagramKind::Pie | DiagramKind::Gantt) {
        return Some(Laid { graph, scene: None, loops: Vec::new() });
    }
    if !matches!(graph.kind, DiagramKind::Flowchart | DiagramKind::Class | DiagramKind::State | DiagramKind::Er | DiagramKind::Mindmap) {
        return None;
    }
    let loops: Vec<Edge> = graph.edges.extract_if(.., |e| e.from == e.to).collect();
    let mut scene = match graph.kind {
        DiagramKind::Mindmap => layout::tree(&graph),
        _ => layout::lay(&graph, &loops, if graph.kind == DiagramKind::Er { 1.5 } else { 1.0 }),
    };
    if graph.kind == DiagramKind::State {
        center_state_starts(&graph, &mut scene);
    }
    Some(Laid { graph, scene: Some(scene), loops })
}

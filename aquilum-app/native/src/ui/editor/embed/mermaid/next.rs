//! Next Mermaid backend: shared `milly-mermaid` model + layout, painted by the
//! Milly Canvas adapter. Flowchart/graph is the first migrated family.

use masonry::core::BrushIndex;
use masonry::parley::Layout;
use milly_mermaid::layout::{self, Options, Point as ModelPoint};
use milly_mermaid::{EdgeStyle, End, Shape as ModelShape};
use mermaid_rs_renderer::NodeShape;

use super::super::super::markdown::{TEXT, SECONDARY};
use super::super::panel::Tone as Hue;
use super::super::tone::{Tone, ink};

// `ink` gives each node label its panel hue ink; edges stay in the neutral edge tone.
use super::super::{Drawing, Font, Spec};
use super::canvas::{BODY, Canvas, LINK, Label, Pen, SMALL};
use super::shape::{Node, polygon};
use super::style;
use crate::ui::tokens::size;

fn node_shape(shape: ModelShape) -> NodeShape {
    match shape {
        ModelShape::Rectangle => NodeShape::Rectangle,
        ModelShape::RoundRect => NodeShape::RoundRect,
        ModelShape::Stadium => NodeShape::Stadium,
        ModelShape::Subroutine => NodeShape::Subroutine,
        ModelShape::Cylinder => NodeShape::Cylinder,
        ModelShape::Circle => NodeShape::Circle,
        ModelShape::DoubleCircle => NodeShape::DoubleCircle,
        ModelShape::Asymmetric => NodeShape::Asymmetric,
        ModelShape::Diamond => NodeShape::Diamond,
        ModelShape::Hexagon => NodeShape::Hexagon,
        ModelShape::Parallelogram => NodeShape::Parallelogram,
        ModelShape::ParallelogramAlt => NodeShape::ParallelogramAlt,
        ModelShape::Trapezoid => NodeShape::Trapezoid,
        ModelShape::TrapezoidAlt => NodeShape::TrapezoidAlt,
    }
}

fn arrowhead(canvas: &mut Canvas, tip: ModelPoint, from: ModelPoint, color: Tone) {
    let dx = tip.x - from.x;
    let dy = tip.y - from.y;
    let length = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let back = style::ARROW_HEAD;
    let side = back * 0.45;
    let base = ModelPoint::new(tip.x - ux * back, tip.y - uy * back);
    let a = ModelPoint::new(base.x - uy * side, base.y + ux * side);
    let b = ModelPoint::new(base.x + uy * side, base.y - ux * side);
    canvas.shape(
        polygon(&[masonry::kurbo::Point::new(tip.x, tip.y), masonry::kurbo::Point::new(a.x, a.y), masonry::kurbo::Point::new(b.x, b.y)], true),
        Some(color),
        None,
    );
}

fn edge(canvas: &mut Canvas, edge: &milly_mermaid::layout::RoutedEdge) {
    if edge.points.len() < 2 {
        return;
    }
    let points: Vec<masonry::kurbo::Point> = edge.points.iter().map(|p| masonry::kurbo::Point::new(p.x, p.y)).collect();
    let pen = match edge.style {
        EdgeStyle::Dotted => Pen::new(Tone::Edge, LINK).dashed(),
        EdgeStyle::Thick => Pen::new(Tone::Edge, LINK + 1.0),
        EdgeStyle::Solid => Pen::new(Tone::Edge, LINK),
    };
    canvas.shape(polygon(&points, false), None, Some(pen.softened()));
    let end = *points.last().unwrap();
    let color = Tone::Edge;
    match edge.end {
        End::Arrow => arrowhead(canvas, edge.points[edge.points.len() - 1], edge.points[edge.points.len() - 2], color),
        End::Circle => canvas.shape(masonry::kurbo::Circle::new(end, 4.0), Some(Tone::Editor), Some(pen)),
        End::Cross => {
            let p = |x: f64, y: f64| masonry::kurbo::Point::new(x, y);
            let line = |canvas: &mut Canvas, a: masonry::kurbo::Point, b: masonry::kurbo::Point| canvas.shape(masonry::kurbo::Line::new(a, b), None, Some(pen));
            line(canvas, p(end.x - 4.0, end.y - 4.0), p(end.x + 4.0, end.y + 4.0));
            line(canvas, p(end.x - 4.0, end.y + 4.0), p(end.x + 4.0, end.y - 4.0));
        }
        End::None => {}
    }
    if edge.start == End::Arrow {
        arrowhead(canvas, edge.points[0], edge.points[1], color);
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        canvas.label(Label::new(masonry::kurbo::Point::new(at.x, at.y - 10.0), label.as_str(), SMALL, SECONDARY).medium().backed());
    }
}

pub(super) fn render(source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    let scene = milly_mermaid::parse(source)?;
    let font_size = BODY.round() as u8;
    let mut measure = |text: &str, _size: f64| {
        let layout = make(&Spec::plain(text, Font::Ui(font_size), TEXT));
        (f64::from(layout.width()).max(1.0), f64::from(layout.height()).max(BODY * 1.4))
    };
    let laid = layout::layout(&scene, &mut measure, Options { font_size: BODY, ..Options::default() });
    drop(measure);
    let mut canvas = Canvas::new(available - super::super::panel::PAD * 2.0);
    for group in &laid.groups {
        let rect = masonry::kurbo::Rect::new(group.x, group.y, group.x + group.w, group.y + group.h);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, size::RADIUS_XL),
            Some(Tone::SurfaceSubtle),
            Some(Pen::border(Tone::Border)),
        );
        canvas.label(Label::new(masonry::kurbo::Point::new(group.x + size::GAP_XL, group.y + BODY), label_text(&group.label), SMALL, SECONDARY).medium().start(0.0));
    }
    let hues: Vec<Hue> = (0..laid.nodes.len()).map(super::hue).collect();
    for routed in &laid.edges {
        edge(&mut canvas, routed);
    }
    for (index, placed) in laid.nodes.iter().enumerate() {
        let shape = node_shape(placed.shape);
        let rect = masonry::kurbo::Rect::new(placed.x, placed.y, placed.x + placed.w, placed.y + placed.h);
        let node = Node { rect, shape };
        let hue = hues[index];
        if let Some(outline) = node.outline() {
            canvas.shape(outline, Some(Tone::Panel(hue)), None);
        }
        canvas.label(Label::new(rect.center(), label_text(&placed.label), BODY, ink(hue)).bold());
    }
    canvas.title(scene.title.as_deref(), Vec::new());
    canvas.finish(available, print, make)
}

fn label_text(text: &str) -> String {
    text.replace('\n', " ")
}

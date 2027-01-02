//! Next Mermaid backend: shared `milly-mermaid` model + layout, painted by the
//! Milly Canvas adapter. Flowchart/graph is the first migrated family.

use std::collections::HashMap;

use masonry::core::BrushIndex;
use masonry::parley::Layout;
use milly_mermaid::layout::{
    self, ArchitectureLayout, BlockLayout, CynefinLayout, DataLayout, EventModelLayout,
    FamilyLayout, FishboneKind, FishboneLayout, GanttLayout, GitGraphLayout, MindmapLayout,
    SequenceLayout,
    JourneyLayout, KanbanLayout, Options, PacketLayout, PieLayout, PlacedNode, Point as ModelPoint, QuadrantLayout,
    RadarLayout, RailroadBoxKind, RailroadLayout, SankeyLayout, TimelineLayout, TreemapLayout,
    TreeLayout, VennItemKind, VennLayout, WardleyLayout, XYAnchor, XYChartLayout,
};
use milly_mermaid::{
    CynefinDomain, EdgeStyle, End, EventFrameKind, GitMark, IconGlyph, Shape as ModelShape,
    WardleyLinkKind, WardleyNodeKind,
};
use mermaid_rs_renderer::NodeShape;

use super::super::shade::Look;
use super::super::super::markdown::{ACCENT, ON_FILL, SECONDARY, TEXT};
use super::super::panel::Tone as Hue;
use super::super::tone::{Tone, ink};
use super::super::{Drawing, Font, Spec};
use super::super::drawing::SourceKind;
use super::canvas::{BODY, Canvas, LINK, Label, Pen, SMALL, single};
use super::shape::{Node, polygon};
use super::style;
use crate::ui::theme;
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
        ModelShape::Ellipse => NodeShape::Circle,
        ModelShape::Parallelogram => NodeShape::Parallelogram,
        ModelShape::ParallelogramAlt => NodeShape::ParallelogramAlt,
        ModelShape::Trapezoid => NodeShape::Trapezoid,
        ModelShape::TrapezoidAlt => NodeShape::TrapezoidAlt,
        ModelShape::Triangle | ModelShape::Text => NodeShape::Rectangle,
    }
}

fn shape_hue(shape: ModelShape) -> Hue {
    match shape {
        ModelShape::Stadium | ModelShape::Circle | ModelShape::DoubleCircle => Hue::Info,
        ModelShape::Diamond | ModelShape::Hexagon => Hue::Warning,
        ModelShape::Cylinder => Hue::Idea,
        _ => Hue::Accent,
    }
}

fn unit_toward(tip: ModelPoint, from: ModelPoint) -> (f64, f64) {
    let dx = tip.x - from.x;
    let dy = tip.y - from.y;
    let length = dx.hypot(dy).max(0.001);
    (dx / length, dy / length)
}

fn arrow_path(tip: ModelPoint, from: ModelPoint, hollow: bool) -> masonry::kurbo::BezPath {
    let (ux, uy) = unit_toward(tip, from);
    let back = style::ARROW_HEAD;
    let side = back * if hollow { style::ARROW_SIDE_HOLLOW } else { style::ARROW_SIDE };
    let base = ModelPoint::new(tip.x - ux * back, tip.y - uy * back);
    let a = ModelPoint::new(base.x - uy * side, base.y + ux * side);
    let b = ModelPoint::new(base.x + uy * side, base.y - ux * side);
    polygon(
        &[
            masonry::kurbo::Point::new(tip.x, tip.y),
            masonry::kurbo::Point::new(a.x, a.y),
            masonry::kurbo::Point::new(b.x, b.y),
        ],
        true,
    )
}

fn arrowhead(canvas: &mut Canvas, tip: ModelPoint, from: ModelPoint, hue: Hue, hollow: bool) {
    let path = arrow_path(tip, from, hollow);
    if hollow {
        canvas.shape(
            path,
            Some(Tone::Editor),
            Some(Pen::new(Tone::Ink(hue), style::LINK)),
        );
    } else {
        canvas.shape(path, Some(Tone::Role(hue, Look::Tip)), None);
    }
}

fn canvas_points(points: &[ModelPoint]) -> Vec<masonry::kurbo::Point> {
    points.iter().map(|point| masonry::kurbo::Point::new(point.x, point.y)).collect()
}

fn warning_box(canvas: &mut Canvas, rect: masonry::kurbo::Rect, label: &str, bold: bool) {
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
        Some(Tone::Panel(Hue::Warning)),
        None,
    );
    let label = Label::new(rect.center(), label_text(label), BODY, ink(Hue::Warning));
    canvas.label(if bold { label.bold() } else { label.medium() });
}

fn path_ops_bezier(ops: &[milly_mermaid::PathOp]) -> masonry::kurbo::BezPath {
    let mut path = masonry::kurbo::BezPath::new();
    for op in ops {
        match op {
            milly_mermaid::PathOp::Move(point) => {
                path.move_to((point.x, point.y));
            }
            milly_mermaid::PathOp::Line(point) => {
                path.line_to((point.x, point.y));
            }
            milly_mermaid::PathOp::Quad { ctrl, to } => {
                path.quad_to((ctrl.x, ctrl.y), (to.x, to.y));
            }
        }
    }
    path
}

fn connector_bezier(points: &[ModelPoint]) -> masonry::kurbo::BezPath {
    let appearance = style::appearance();
    let ops = milly_mermaid::connector_path(
        points,
        appearance.smooth_connectors,
        style::connector_radius(),
    );
    path_ops_bezier(&ops)
}

fn requirement_kind_hue(kind: &str) -> usize {
    match kind {
        "interfaceRequirement" | "element" => 1,
        "performanceRequirement" => 2,
        "physicalRequirement" => 3,
        "designConstraint" => 4,
        _ => 0,
    }
}

fn requirement_risk_hue(risk: &str) -> Hue {
    match risk.trim().to_ascii_lowercase().as_str() {
        "low" => Hue::Success,
        "medium" => Hue::Warning,
        _ => Hue::Danger,
    }
}

fn requirement_node_hue(node: &PlacedNode) -> Hue {
    node.metadata
        .get("req_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or_else(
            || {
                quadrant_hue(requirement_kind_hue(
                    node.metadata.get("req_kind").map_or("", String::as_str),
                ))
            },
            quadrant_hue,
        )
}

fn paint_requirement_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let font = BODY;
    let kind = placed.metadata.get("req_kind").map_or("requirement", String::as_str);
    let stroke_hue = placed
        .metadata
        .get("req_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue, quadrant_hue);
    let rect = paint_placed_sheet(
        canvas,
        placed,
        hue,
        stroke_hue,
        style::REQUIREMENT_CARD_RADIUS,
    );
    let kind_size = font * 0.78;
    let field_size = font * 0.82;
    let pad_x = font * 0.8;
    let pad_y = font * 0.65;
    let header_h = kind_size * 1.45;
    let name_h = font * 1.35;
    let line_h = font * 1.25;
    let header = format!("<{kind}>");
    let header_w = super::canvas::width(&header, kind_size);
    let chip = masonry::kurbo::Rect::new(
        rect.x0 + pad_x,
        rect.y0 + pad_y,
        rect.x0 + pad_x + header_w + font * 0.7,
        rect.y0 + pad_y + header_h,
    );
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(chip, style::radius(style::CHIP_RADIUS)),
        Some(Tone::Role(hue, Look::Chip)),
        None,
    );
    canvas.label(
        Label::new(chip.center(), header, kind_size, ink(hue)).bold(),
    );
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(rect.x0 + pad_x, rect.y0 + pad_y + header_h + name_h / 2.0),
            label_text(&placed.label),
            font,
            TEXT,
        )
        .bold()
        .start(0.0),
    );
    let fields = placed.metadata.get("req_lines").map_or("", String::as_str);
    let lines: Vec<(&str, &str)> = fields
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.split_once('\t').unwrap_or((line, "")))
        .collect();
    if lines.is_empty() {
        return;
    }
    let key_w = lines
        .iter()
        .map(|(key, _)| super::canvas::width(key, field_size))
        .fold(0.0, f64::max);
    let fields_top = rect.y0 + pad_y + header_h + name_h + font * 0.45;
    canvas.shape(
        masonry::kurbo::Line::new(
            masonry::kurbo::Point::new(rect.x0 + pad_x, fields_top - font * 0.22),
            masonry::kurbo::Point::new(rect.x1 - pad_x, fields_top - font * 0.22),
        ),
        None,
        Some(Pen::border(Tone::Grid)),
    );
    for (index, (key, value)) in lines.iter().enumerate() {
        let y = fields_top + line_h * (index as f64 + 0.5);
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(rect.x0 + pad_x, y),
                *key,
                field_size,
                SECONDARY,
            )
            .start(0.0),
        );
        let risk_value = if *key == "risk" {
            let risk = placed.metadata.get("req_risk").map_or(*value, String::as_str);
            ink(requirement_risk_hue(risk))
        } else {
            TEXT
        };
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(rect.x0 + pad_x + key_w + font * 0.5, y),
                *value,
                field_size,
                risk_value,
            )
            .medium()
            .start(0.0),
        );
    }
}

fn placed_rect(placed: &PlacedNode) -> masonry::kurbo::Rect {
    masonry::kurbo::Rect::new(placed.x, placed.y, placed.x + placed.w, placed.y + placed.h)
}

fn paint_journey_face(canvas: &mut Canvas, x: f64, y: f64, radius: f64, score: f64, hue: Hue) {
    canvas.shape(
        masonry::kurbo::Circle::new(masonry::kurbo::Point::new(x, y), radius),
        Some(Tone::Role(hue, Look::Tile)),
        Some(Pen::new(Tone::Ink(hue), style::JOURNEY_FACE_STROKE)),
    );
    let scale = radius / 11.0;
    let eye = 1.4 * scale;
    for side in [-1.0, 1.0] {
        canvas.shape(
            masonry::kurbo::Circle::new(
                masonry::kurbo::Point::new(x + side * 4.0 * scale, y - 3.0 * scale),
                eye,
            ),
            Some(Tone::Ink(hue)),
            None,
        );
    }
    let mut mouth = masonry::kurbo::BezPath::new();
    mouth.move_to((x - 4.5 * scale, y + 2.0 * scale));
    if score >= 3.5 {
        mouth.quad_to((x, y + 6.5 * scale), (x + 4.5 * scale, y + 2.0 * scale));
    } else if score >= 2.5 {
        mouth.line_to((x + 4.5 * scale, y + 2.0 * scale));
    } else {
        mouth.quad_to((x, y - 2.5 * scale), (x + 4.5 * scale, y + 2.0 * scale));
    }
    canvas.shape(
        mouth,
        None,
        Some(Pen::new(Tone::Ink(hue), 1.4 * scale).softened()),
    );
}

fn paint_journey(canvas: &mut Canvas, journey: &JourneyLayout, source: &milly_mermaid::SourceMap) {
    for (index, section) in journey.sections.iter().enumerate() {
        let hue = quadrant_hue(section.hue);
        let rect = masonry::kurbo::Rect::new(
            section.x,
            section.y,
            section.x + section.w,
            section.y + section.h,
        );
        if let Some(&line) = source.sections.get(index) {
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(
                    rect,
                    style::radius(style::JOURNEY_SECTION_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                rect,
                style::radius(style::JOURNEY_SECTION_RADIUS),
            ),
            Some(Tone::Role(hue, Look::Zone)),
            Some(Pen::new(Tone::Ink(hue), style::BORDER).softened()),
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(section.label.x, section.label.y),
                section.label.text.as_str(),
                section.label.size,
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
    }
    for guide in &journey.guides {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(guide.x1, guide.y),
                masonry::kurbo::Point::new(guide.x2, guide.y),
            ),
            None,
            Some(Pen::border(Tone::Grid).dashed()),
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(guide.label.x, guide.label.y),
                guide.label.text.as_str(),
                guide.label.size,
                SECONDARY,
            )
            .start(0.0),
        );
    }
    for card in &journey.cards {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(card.x + card.w / 2.0, card.y + card.h),
                masonry::kurbo::Point::new(card.face_x, card.face_y),
            ),
            None,
            Some(Pen::border(Tone::Grid).dashed()),
        );
    }
    canvas.shape(
        masonry::kurbo::Line::new(
            masonry::kurbo::Point::new(journey.axis_start.x, journey.axis_start.y),
            masonry::kurbo::Point::new(journey.axis_end.x, journey.axis_end.y),
        ),
        None,
        Some(Pen::new(Tone::Edge, style::JOURNEY_AXIS).softened()),
    );
    let tip = journey.axis_end.x + 8.0;
    canvas.shape(
        polygon(
            &[
                masonry::kurbo::Point::new(tip, journey.axis_end.y),
                masonry::kurbo::Point::new(journey.axis_end.x - 1.0, journey.axis_end.y - 5.0),
                masonry::kurbo::Point::new(journey.axis_end.x - 1.0, journey.axis_end.y + 5.0),
            ],
            true,
        ),
        Some(Tone::Edge),
        None,
    );
    for card in &journey.cards {
        let hue = quadrant_hue(card.hue);
        let rect = masonry::kurbo::Rect::new(card.x, card.y, card.x + card.w, card.y + card.h);
        let radius = style::radius(style::JOURNEY_CARD_RADIUS);
        if let Some(&line) = source.items.get(card.step_index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
            );
        }
        node_shadow(canvas, rect, radius);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, radius),
            Some(Tone::Role(hue, Look::Bound)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        for line in &card.name_lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    ink(hue),
                )
                .medium()
                .start(0.0),
            );
        }
        for dot in &card.actor_dots {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(dot.x, dot.y),
                    dot.radius,
                ),
                Some(Tone::Solid(quadrant_hue(dot.hue))),
                None,
            );
        }
        paint_journey_face(
            canvas,
            card.face_x,
            card.face_y,
            card.face_radius,
            card.score,
            quadrant_hue(card.face_hue),
        );
    }
    for item in &journey.legend {
        paint_legend_item(
            canvas,
            quadrant_hue(item.hue),
            item.dot_x,
            item.dot_y,
            item.dot_radius,
            item.text.x,
            item.text.y,
            item.text.size,
            &item.actor,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_legend_item(
    canvas: &mut Canvas,
    hue: Hue,
    dot_x: f64,
    dot_y: f64,
    dot_radius: f64,
    text_x: f64,
    text_y: f64,
    text_size: f64,
    label: &str,
) {
    canvas.shape(
        masonry::kurbo::Circle::new(masonry::kurbo::Point::new(dot_x, dot_y), dot_radius),
        Some(Tone::Solid(hue)),
        None,
    );
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(text_x, text_y),
            label,
            text_size,
            SECONDARY,
        )
        .medium()
        .start(0.0),
    );
}

fn indexed_cell(hue: usize, x: f64, y: f64, w: f64, h: f64) -> (Hue, masonry::kurbo::Rect) {
    (
        quadrant_hue(hue),
        masonry::kurbo::Rect::new(x, y, x + w, y + h),
    )
}

fn paint_placed_sheet(
    canvas: &mut Canvas,
    placed: &PlacedNode,
    hue: Hue,
    stroke_hue: Hue,
    radius_base: f64,
) -> masonry::kurbo::Rect {
    let rect = placed_rect(placed);
    let radius = style::radius(radius_base);
    node_shadow(canvas, rect, radius);
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(rect, radius),
        Some(Tone::Role(hue, Look::Sheet)),
        Some(Pen::new(Tone::Ink(stroke_hue), style::BORDER)),
    );
    rect
}

fn mindmap_shape(shape: milly_mermaid::MindmapShape) -> ModelShape {
    match shape {
        milly_mermaid::MindmapShape::Default | milly_mermaid::MindmapShape::Rounded => {
            ModelShape::RoundRect
        }
        milly_mermaid::MindmapShape::Square => ModelShape::Rectangle,
        milly_mermaid::MindmapShape::Circle => ModelShape::Circle,
        milly_mermaid::MindmapShape::Bang => ModelShape::Asymmetric,
        milly_mermaid::MindmapShape::Cloud => ModelShape::Ellipse,
        milly_mermaid::MindmapShape::Hexagon => ModelShape::Hexagon,
    }
}

fn paint_sequence_text(
    canvas: &mut Canvas,
    line: &milly_mermaid::layout::LaidSequenceText,
    brush: BrushIndex,
    bold: bool,
    backed: bool,
    source: Option<(usize, SourceKind)>,
) {
    let mut label = Label::new(
        masonry::kurbo::Point::new(line.x, line.y),
        line.text.as_str(),
        line.size,
        brush,
    );
    if bold {
        label = label.bold();
    } else {
        label = label.medium();
    }
    label = match line.anchor {
        XYAnchor::Start => label.start(0.0),
        XYAnchor::Middle => label,
        XYAnchor::End => label.beside(-1.0),
    };
    if backed {
        label = label.backed();
    }
    if let Some((line, kind)) = source {
        let rect = label.rect().inflate(size::GAP_XS, size::GAP_XS);
        canvas.source_box(
            line,
            kind,
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
        );
    }
    canvas.label(label);
}

fn paint_sequence(canvas: &mut Canvas, sequence: &SequenceLayout, source: &milly_mermaid::SourceMap) {
    for group in &sequence.boxes {
        let hue = quadrant_hue(group.hue);
        let rect = box_rect(group.x, group.y, group.w, group.h);
        let shape = masonry::kurbo::RoundedRect::from_rect(
            rect,
            style::radius(style::SEQ_FRAME_RADIUS),
        );
        if let Some(&line) = source.boxes.get(group.box_index) {
            canvas.source_box(line, SourceKind::Group, shape);
        }
        canvas.shape(
            shape,
            Some(Tone::Panel(hue)),
            None,
        );
        if !group.title.is_empty() {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(group.title_x, group.title_y),
                    group.title.as_str(),
                    group.title_size,
                    ink(hue),
                )
                .bold()
                .start(0.0),
            );
        }
    }
    for (frame_index, frame) in sequence.frames.iter().enumerate() {
        let shape = masonry::kurbo::RoundedRect::from_rect(
            box_rect(frame.x0, frame.y0, frame.x1 - frame.x0, frame.y1 - frame.y0),
            style::radius(style::SEQ_FRAME_RADIUS),
        );
        if let Some(&line) = source
            .frame_tabs
            .get(frame_index)
            .and_then(|lines| lines.first())
        {
            canvas.source_box(line, SourceKind::Group, shape);
        }
        if frame.kind == "rect" {
            canvas.shape(shape, Some(Tone::Panel(Hue::Accent)), None);
        }
    }
    for participant in &sequence.participants {
        let hue = quadrant_hue(participant.hue);
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(participant.center_x, participant.lifeline_top),
                masonry::kurbo::Point::new(participant.center_x, participant.lifeline_bottom),
            ),
            None,
            Some(
                Pen::new(
                    Tone::Role(hue, Look::Life),
                    style::edge_width(style::SEQ_LIFELINE),
                )
                .dashed(),
            ),
        );
    }
    for (frame_index, frame) in sequence.frames.iter().enumerate() {
        if frame.kind == "rect" {
            continue;
        }
        let radius = style::radius(style::SEQ_FRAME_RADIUS);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                box_rect(frame.x0, frame.y0, frame.x1 - frame.x0, frame.y1 - frame.y0),
                radius,
            ),
            None,
            Some(Pen::border(Tone::Accent).dashed()),
        );
        for (index, tab) in frame.tabs.iter().enumerate() {
            if index > 0 {
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(frame.x0, tab.y),
                        masonry::kurbo::Point::new(frame.x1, tab.y),
                    ),
                    None,
                    Some(Pen::border(Tone::Accent).dashed()),
                );
            }
            let tab_shape = masonry::kurbo::RoundedRect::from_rect(
                box_rect(tab.x, tab.y, tab.w, tab.h),
                style::radius(style::SEQ_TAB_RADIUS),
            );
            if index > 0
                && let Some(&line) = source
                    .frame_tabs
                    .get(frame_index)
                    .and_then(|lines| lines.get(index))
            {
                canvas.source_box(line, SourceKind::Group, tab_shape);
            }
            canvas.shape(tab_shape, Some(Tone::Accent), None);
            let mid = tab.y + tab.h * 0.5;
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(tab.word_x, mid),
                    tab.word.as_str(),
                    tab.word_size,
                    ON_FILL,
                )
                .bold()
                .start(0.0),
            );
            if !tab.label.is_empty() {
                canvas.label(
                    Label::new(
                        masonry::kurbo::Point::new(tab.label_x, mid),
                        tab.label.as_str(),
                        tab.label_size,
                        ON_FILL,
                    )
                    .start(0.0),
                );
            }
        }
    }
    for (index, activation) in sequence.activations.iter().enumerate() {
        let hue = quadrant_hue(activation.hue);
        let shape = masonry::kurbo::RoundedRect::from_rect(
            box_rect(activation.x, activation.y, activation.w, activation.h),
            style::radius(style::SEQ_ACTIVATION_RADIUS),
        );
        if let Some(lines) = source.activations.get(index) {
            for &line in lines {
                canvas.source_box(line, SourceKind::Node, shape);
            }
        }
        canvas.shape(
            shape,
            Some(Tone::Panel(hue)),
            Some(Pen::border(Tone::Ink(hue))),
        );
    }
    for (index, message) in sequence.messages.iter().enumerate() {
        if message.points.len() < 2 {
            continue;
        }
        let source_line = source.edges.get(index).copied();
        if let Some(line) = source_line {
            canvas.source_line(line, SourceKind::Edge, &message.points);
        }
        let from_hue = quadrant_hue(message.from_hue);
        let to_hue = quadrant_hue(message.to_hue);
        let width = style::edge_width(style::SEQ_MESSAGE);
        let pen = if message.dotted {
            Pen::new(Tone::Ink(from_hue), width).dashed()
        } else {
            Pen::new(Tone::Ink(from_hue), width).softened()
        }
        .towards(Some(to_hue));
        let path = polygon(&canvas_points(&message.points), false);
        canvas.shape(path, None, Some(pen));
        let last = message.points.len() - 1;
        let tip = message.points[last];
        let before = message.points[last - 1];
        match message.arrow {
            milly_mermaid::SequenceArrow::Arrow => {
                arrowhead(canvas, tip, before, to_hue, false)
            }
            milly_mermaid::SequenceArrow::Open => {
                arrowhead(canvas, tip, before, to_hue, true)
            }
            milly_mermaid::SequenceArrow::Cross => {
                cross_marker(
                    canvas,
                    masonry::kurbo::Point::new(tip.x, tip.y),
                    Pen::new(Tone::Ink(to_hue), width),
                    None,
                );
            }
        }
        if let Some(number) = &message.number {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(message.number_x, message.number_y),
                    message.number_radius,
                ),
                Some(Tone::Solid(Hue::Accent)),
                None,
            );
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(message.number_x, message.number_y),
                    number.as_str(),
                    message.number_radius * 1.15,
                    ON_FILL,
                )
                .bold(),
            );
        }
        for line in &message.label {
            paint_sequence_text(
                canvas,
                line,
                TEXT,
                false,
                true,
                source_line.map(|line| (line, SourceKind::Edge)),
            );
        }
    }
    for (index, note) in sequence.notes.iter().enumerate() {
        let hue = quadrant_hue(note.hue);
        let rect = box_rect(note.x, note.y, note.w, note.h);
        if let Some(&line) = source.notes.get(index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
            Some(Tone::Panel(Hue::Warning)),
            Some(Pen::new(Tone::Ink(hue), style::BORDER).softened()),
        );
        for line in &note.lines {
            paint_sequence_text(canvas, line, ink(Hue::Warning), false, false, None);
        }
    }
    for participant in &sequence.participants {
        let hue = quadrant_hue(participant.hue);
        let rect = box_rect(participant.x, participant.y, participant.w, participant.h);
        if let Some(&line) = source.nodes.get(&participant.id) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::SEQ_HEAD_RADIUS)),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                rect,
                style::radius(style::SEQ_HEAD_RADIUS),
            ),
            Some(Tone::Panel(hue)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        for line in &participant.lines {
            paint_sequence_text(canvas, line, ink(hue), true, false, None);
        }
    }
}

fn paint_mindmap(canvas: &mut Canvas, mindmap: &MindmapLayout, source: &milly_mermaid::SourceMap) {
    for (index, edge) in mindmap.edges.iter().enumerate() {
        if edge.points.len() < 2 {
            continue;
        }
        if let Some(&line) = source.edges.get(index) {
            canvas.source_line(line, SourceKind::Edge, &edge.points);
        }
        let path = connector_bezier(&edge.points);
        let hue = quadrant_hue(edge.hue);
        canvas.shape(
            path,
            None,
            Some(
                Pen::new(Tone::Ink(hue), style::edge_width(style::MINDMAP_EDGE))
                    .softened(),
            ),
        );
    }
    for (index, node) in mindmap.nodes.iter().enumerate() {
        let hue = quadrant_hue(node.hue);
        let rect = box_rect(node.x, node.y, node.w, node.h);
        if let Some(&line) = source.mindmap.get(index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(
                    rect.inflate(size::GAP_XS, size::GAP_XS),
                    style::radius(style::NODE_RADIUS),
                ),
            );
        }
        paint_node_shape(
            canvas,
            rect,
            mindmap_shape(node.shape),
            hue,
            Some(Pen::new(Tone::Ink(hue), style::BORDER)),
        );
        for line in &node.lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    ink(hue),
                )
                .bold(),
            );
        }
        if let Some(icon) = &node.icon {
            paint_tree_icon(
                canvas,
                node.icon_x - node.icon_size / 2.0,
                node.icon_y - node.icon_size / 2.0,
                node.icon_size,
                icon,
            );
        }
    }
}

fn card_title(canvas: &mut Canvas, left: f64, y: f64, name: &str, size: f64) {
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(left, y + size * 0.65),
            name,
            size,
            TEXT,
        )
        .bold()
        .start(0.0),
    );
}

fn card_divider(
    canvas: &mut Canvas,
    rect: masonry::kurbo::Rect,
    y: f64,
    font: f64,
) -> f64 {
    canvas.shape(
        masonry::kurbo::Line::new(
            masonry::kurbo::Point::new(rect.x0, y + font * 0.22),
            masonry::kurbo::Point::new(rect.x1, y + font * 0.22),
        ),
        None,
        Some(Pen::border(Tone::Grid)),
    );
    y + font * 0.45
}

fn paint_er_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let font = BODY;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let name_size = font * 1.05;
    let row_size = font * 0.82;
    let line_h = font * 1.35;
    let rect = paint_placed_sheet(canvas, placed, hue, hue, style::ER_CARD_RADIUS);
    let left = rect.x0 + pad_x;
    let mut y = rect.y0 + pad_y;
    let name = placed
        .metadata
        .get("er_name")
        .map_or(placed.label.as_str(), String::as_str);
    card_title(canvas, left, y, name, name_size);
    y += name_size * 1.35;
    let rows: Vec<(&str, &str)> = placed
        .metadata
        .get("er_rows")
        .map_or("", String::as_str)
        .lines()
        .filter(|line| !line.is_empty())
        .map(|line| line.split_once('\t').unwrap_or((line, "")))
        .collect();
    if rows.is_empty() {
        return;
    }
    y = card_divider(canvas, rect, y, font);
    let kind_width = rows
        .iter()
        .map(|(kind, _)| super::canvas::width(kind, font))
        .fold(0.0, f64::max);
    for (kind, attr) in rows {
        let line_y = y + line_h * 0.5;
        if !kind.is_empty() {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(left, line_y),
                    kind,
                    row_size,
                    ink(hue),
                )
                .start(0.0),
            );
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(left + kind_width + font * 0.5, line_y),
                attr,
                row_size,
                TEXT,
            )
            .start(0.0),
        );
        y += line_h;
    }
}

fn paint_state_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let kind = placed
        .metadata
        .get("st_kind")
        .map_or("state", String::as_str);
    let stroke_hue = placed
        .metadata
        .get("st_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue, quadrant_hue);
    let rect = placed_rect(placed);
    let center = rect.center();
    match kind {
        "start" => {
            canvas.shape(
                masonry::kurbo::Circle::new(center, placed.w.min(placed.h) * 0.5),
                Some(Tone::Solid(hue)),
                None,
            );
        }
        "end" => {
            let radius = placed.w.min(placed.h) * 0.5;
            canvas.shape(
                masonry::kurbo::Circle::new(center, radius),
                Some(Tone::Editor),
                Some(Pen::new(Tone::Ink(hue), style::STATE_RING)),
            );
            canvas.shape(
                masonry::kurbo::Circle::new(center, radius * 0.45),
                Some(Tone::Solid(hue)),
                None,
            );
        }
        "choice" => {
            let points = [
                masonry::kurbo::Point::new(center.x, rect.y0),
                masonry::kurbo::Point::new(rect.x1, center.y),
                masonry::kurbo::Point::new(center.x, rect.y1),
                masonry::kurbo::Point::new(rect.x0, center.y),
            ];
            canvas.shape(
                polygon(&points, true),
                Some(Tone::Role(hue, Look::Sheet)),
                Some(Pen::new(Tone::Ink(stroke_hue), style::BORDER)),
            );
        }
        "fork" | "join" => {
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    rect,
                    style::radius(style::STATE_BAR_RADIUS),
                ),
                Some(Tone::Solid(Hue::Accent)),
                None,
            );
        }
        "note" => {
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    rect,
                    style::radius(style::NOTE_RADIUS),
                ),
                Some(Tone::Panel(Hue::Warning)),
                None,
            );
            canvas.label(
                Label::new(center, placed.label.as_str(), BODY, ink(Hue::Warning)).medium(),
            );
        }
        _ => {
            node_shadow(canvas, rect, style::radius(style::STATE_NODE_RADIUS));
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    rect,
                    style::radius(style::STATE_NODE_RADIUS),
                ),
                Some(Tone::Role(hue, Look::Sheet)),
                Some(Pen::new(Tone::Ink(stroke_hue), style::BORDER)),
            );
            canvas.label(
                Label::new(center, placed.label.as_str(), BODY, ink(hue)).bold(),
            );
        }
    }
}

fn paint_class_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let font = BODY;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let name_size = font * 1.05;
    let kind_size = font * 0.75;
    let row_size = font * 0.82;
    let line_h = font * 1.35;
    let stroke_hue = placed
        .metadata
        .get("cls_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue, quadrant_hue);
    let rect = paint_placed_sheet(
        canvas,
        placed,
        hue,
        stroke_hue,
        style::CLASS_CARD_RADIUS,
    );
    let left = rect.x0 + pad_x;
    let mut y = rect.y0 + pad_y;
    if let Some(stereotype) = placed.metadata.get("cls_stereotype") {
        let text = format!("<<{stereotype}>>");
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(left, y + kind_size * 0.6),
                text,
                kind_size,
                ink(hue),
            )
            .medium()
            .start(0.0),
        );
        y += kind_size * 1.35;
    }
    let name = placed
        .metadata
        .get("cls_name")
        .map_or(placed.label.as_str(), String::as_str);
    card_title(canvas, left, y, name, name_size);
    y += name_size * 1.35;
    for key in ["cls_attrs", "cls_methods"] {
        let Some(text) = placed.metadata.get(key) else {
            continue;
        };
        let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        y = card_divider(canvas, rect, y, font);
        for line in lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(left, y + line_h * 0.5),
                    line,
                    row_size,
                    TEXT,
                )
                .start(0.0),
            );
            y += line_h;
        }
        y += pad_y * 0.5;
    }
}

fn paint_c4_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let font = BODY;
    let stereo_size = font * 0.72;
    let name_size = font * 1.05;
    let meta_size = font * 0.82;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let stroke_hue = placed
        .metadata
        .get("c4_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue, quadrant_hue);
    let rect = paint_placed_sheet(
        canvas,
        placed,
        hue,
        stroke_hue,
        style::C4_CARD_RADIUS,
    );
    let left = rect.x0 + pad_x;
    let mut y = rect.y0 + pad_y;
    let stereotype = placed
        .metadata
        .get("c4_stereotype")
        .map(String::as_str)
        .unwrap_or("");
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(left, y + stereo_size * 0.6),
            stereotype,
            stereo_size,
            ink(hue),
        )
        .bold()
        .start(0.0),
    );
    y += stereo_size * 1.45;
    let name = placed
        .metadata
        .get("c4_name")
        .map_or(placed.label.as_str(), String::as_str);
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(left, y + name_size * 0.55),
            name,
            name_size,
            TEXT,
        )
        .bold()
        .start(0.0),
    );
    y += name_size * 1.35;
    if let Some(tech) = placed.metadata.get("c4_tech") {
        y += font * 0.28;
        let text = format!("[{tech}]");
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(left, y + meta_size * 0.55),
                text,
                meta_size,
                SECONDARY,
            )
            .medium()
            .start(0.0),
        );
        y += meta_size * 1.25;
    }
    if let Some(descr) = placed.metadata.get("c4_descr") {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(left, y + font * 0.25),
                masonry::kurbo::Point::new(rect.x1 - pad_x, y + font * 0.25),
            ),
            None,
            Some(Pen::border(Tone::Grid)),
        );
        y += font * 0.7;
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(left, y + meta_size * 0.6),
                descr.as_str(),
                meta_size,
                TEXT,
            )
            .start(0.0),
        );
    }
}

fn paint_arch_icon(
    canvas: &mut Canvas,
    kind: &str,
    center: masonry::kurbo::Point,
    size: f64,
    hue: Hue,
) {
    let at = center;
    let scale = size / 20.0;
    let p = |x: f64, y: f64| masonry::kurbo::Point::new(at.x + x * scale, at.y + y * scale);
    let pen = Pen::new(Tone::Ink(hue), style::BORDER * 1.4).softened();
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(
            masonry::kurbo::Rect::from_center_size(at, (size, size)),
            style::radius(size * 0.3),
        ),
        Some(Tone::Role(hue, Look::Chip)),
        Some(Pen::border(Tone::Ink(hue))),
    );
    match kind {
        "database" => {
            let r = masonry::kurbo::Rect::from_center_size(at, (13.0 * scale, 13.0 * scale));
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(r, 4.0 * scale),
                None,
                Some(pen),
            );
            canvas.shape(
                masonry::kurbo::Line::new(
                    p(-4.5, -1.5),
                    p(4.5, -1.5),
                ),
                None,
                Some(pen),
            );
            canvas.shape(
                masonry::kurbo::Line::new(
                    p(-4.5, 2.0),
                    p(4.5, 2.0),
                ),
                None,
                Some(pen),
            );
        }
        "disk" => {
            let r = masonry::kurbo::Rect::from_center_size(
                p(0.0, 1.0),
                (14.0 * scale, 10.0 * scale),
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(r, 5.0 * scale),
                None,
                Some(pen),
            );
            canvas.shape(
                masonry::kurbo::Circle::new(p(0.0, 1.0), 1.4 * scale),
                Some(Tone::Ink(hue)),
                None,
            );
        }
        "cloud" => {
            let mut cloud = masonry::kurbo::BezPath::new();
            cloud.move_to(p(-6.0, 3.5));
            cloud.curve_to(p(-8.0, -1.5), p(-3.0, -4.0), p(-1.0, -2.5));
            cloud.curve_to(p(1.0, -6.0), p(6.0, -4.0), p(5.0, -0.5));
            cloud.curve_to(p(8.5, -0.5), p(7.5, 3.5), p(4.5, 3.5));
            cloud.line_to(p(-6.0, 3.5));
            canvas.shape(cloud, None, Some(pen));
        }
        "internet" => {
            canvas.shape(
                masonry::kurbo::Circle::new(at, 7.0 * scale),
                None,
                Some(pen),
            );
            canvas.shape(
                masonry::kurbo::Line::new(p(-7.0, 0.0), p(7.0, 0.0)),
                None,
                Some(pen),
            );
            let mut meridian = masonry::kurbo::BezPath::new();
            meridian.move_to(p(0.0, -7.0));
            meridian.curve_to(p(-4.5, -2.0), p(-4.5, 2.0), p(0.0, 7.0));
            meridian.curve_to(p(4.5, 2.0), p(4.5, -2.0), p(0.0, -7.0));
            canvas.shape(meridian, None, Some(pen));
        }
        "server" => {
            let r = masonry::kurbo::Rect::from_center_size(
                at,
                (14.0 * scale, 14.0 * scale),
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(r, 3.0 * scale),
                None,
                Some(pen),
            );
            for y in [-2.5, 2.5] {
                canvas.shape(
                    masonry::kurbo::Circle::new(p(-4.0, y), 1.0 * scale),
                    Some(Tone::Ink(hue)),
                    None,
                );
                canvas.shape(
                    masonry::kurbo::Line::new(p(-1.0, y), p(5.0, y)),
                    None,
                    Some(pen),
                );
            }
        }
        _ => {
            let r = masonry::kurbo::Rect::from_center_size(at, (12.0 * scale, 12.0 * scale));
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(r, 3.0 * scale),
                None,
                Some(pen),
            );
        }
    }
}

fn paint_routed_edge(
    canvas: &mut Canvas,
    points: &[ModelPoint],
    from: Hue,
    to: Hue,
    width: f64,
    arrow_start: bool,
    arrow_end: bool,
    dashed: bool,
) {
    if points.len() < 2 {
        return;
    }
    let path = connector_bezier(points);
    let pen = Pen::new(Tone::Ink(from), width).towards(Some(to));
    let pen = if dashed { pen.dashed() } else { pen.softened() };
    canvas.shape(path, None, Some(pen));
    if arrow_end {
        let last = points[points.len() - 1];
        let before = points[points.len() - 2];
        arrowhead(canvas, last, before, to, false);
    }
    if arrow_start {
        let first = points[0];
        let after = points[1];
        arrowhead(canvas, first, after, from, false);
    }
}

fn paint_architecture(canvas: &mut Canvas, architecture: &ArchitectureLayout, source: &milly_mermaid::SourceMap) {
    for group in &architecture.groups {
        if let Some(&line) = source.groups.get(&group.id).and_then(|lines| lines.first()) {
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(
                    box_rect(group.x, group.y, group.w, group.h),
                    style::radius(style::ARCH_GROUP_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                box_rect(group.x, group.y, group.w, group.h),
                style::radius(style::ARCH_GROUP_RADIUS),
            ),
            Some(Tone::SurfaceSubtle),
            Some(Pen::border(Tone::Border)),
        );
        if let Some(icon) = &group.icon {
            paint_arch_icon(
                canvas,
                icon,
                masonry::kurbo::Point::new(group.icon_x, group.icon_y),
                group.icon_size,
                Hue::Accent,
            );
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(group.title_x, group.title_y),
                group.label.as_str(),
                group.title_size,
                TEXT,
            )
            .bold()
            .start(0.0),
        );
    }
    for (index, edge) in architecture.edges.iter().enumerate() {
        if let Some(&line) = source.edges.get(index) {
            canvas.source_line(line, SourceKind::Edge, &edge.points);
        }
        paint_routed_edge(
            canvas,
            &edge.points,
            quadrant_hue(edge.from_hue),
            quadrant_hue(edge.to_hue),
            style::edge_width(style::ARCH_EDGE),
            edge.arrow_start,
            edge.arrow_end,
            false,
        );
    }
    for node in &architecture.nodes {
        let hue = quadrant_hue(node.hue);
        if let Some(&line) = source.nodes.get(&node.id) {
            let rect = if node.junction {
                let r = node.w.min(node.h) * 0.5;
                masonry::kurbo::Rect::from_center_size(
                    masonry::kurbo::Point::new(node.x + node.w * 0.5, node.y + node.h * 0.5),
                    (r * 2.0, r * 2.0),
                )
            } else {
                box_rect(node.x, node.y, node.w, node.h)
            }
            .inflate(size::GAP_XS, size::GAP_XS);
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::ARCH_NODE_RADIUS)),
            );
        }
        if node.junction {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(
                        node.x + node.w * 0.5,
                        node.y + node.h * 0.5,
                    ),
                    node.w.min(node.h) * 0.5,
                ),
                Some(Tone::Solid(hue)),
                None,
            );
            continue;
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                box_rect(node.x, node.y, node.w, node.h),
                style::radius(style::ARCH_NODE_RADIUS),
            ),
            Some(Tone::Role(hue, Look::Sheet)),
            Some(Pen::new(Tone::Ink(hue), style::BORDER)),
        );
        if let Some(icon) = &node.icon {
            paint_arch_icon(
                canvas,
                icon,
                masonry::kurbo::Point::new(node.icon_x, node.icon_y),
                node.icon_size,
                hue,
            );
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(node.label_x, node.label_y),
                node.label.as_str(),
                node.label_size,
                ink(hue),
            )
            .bold(),
        );
    }
}

fn paint_block(canvas: &mut Canvas, block: &BlockLayout, source: &milly_mermaid::SourceMap) {
    for group in &block.groups {
        if let Some(&line) = source.groups.get(&group.id).and_then(|lines| lines.first()) {
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(
                        group.x,
                        group.y,
                        group.x + group.w,
                        group.y + group.h,
                    ),
                    style::radius(style::BLOCK_GROUP_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                masonry::kurbo::Rect::new(
                    group.x,
                    group.y,
                    group.x + group.w,
                    group.y + group.h,
                ),
                style::radius(style::BLOCK_GROUP_RADIUS),
            ),
            None,
            Some(Pen::border(Tone::Border)),
        );
        if let Some(title) = &group.title {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(title.x, title.y),
                    title.text.as_str(),
                    title.size,
                    SECONDARY,
                )
                .bold()
                .start(0.0),
            );
        }
    }
    for (index, edge) in block.edges.iter().enumerate() {
        if let Some(&line) = source.edges.get(index) {
            canvas.source_line(line, SourceKind::Edge, &edge.points);
        }
        paint_routed_edge(
            canvas,
            &edge.points,
            quadrant_hue(edge.from_hue),
            quadrant_hue(edge.to_hue),
            style::edge_width(if edge.thick {
                style::BLOCK_EDGE * 1.6
            } else {
                style::BLOCK_EDGE
            }),
            false,
            edge.arrow,
            edge.dashed,
        );
    }
    for node in &block.nodes {
        let hue = quadrant_hue(node.hue);
        let stroke_hue = quadrant_hue(node.stroke_hue.unwrap_or(node.hue));
        let rect = box_rect(node.x, node.y, node.w, node.h);
        if let Some(&line) = source.nodes.get(&node.id) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(
                    rect.inflate(size::GAP_XS, size::GAP_XS),
                    style::radius(size::RADIUS_XL),
                ),
            );
        }
        if let Some(arrow) = node.arrow {
            let head = (node.label.size * 2.0).min(node.w.min(node.h) * 0.45);
            let (x0, y0, x1, y1) = (node.x, node.y, node.x + node.w, node.y + node.h);
            let (cx, cy) = (x0 + node.w * 0.5, y0 + node.h * 0.5);
            let points: Vec<masonry::kurbo::Point> = match arrow {
                milly_mermaid::BlockArrow::Right => vec![
                    (x0, y0),
                    (x1 - head, y0),
                    (x1, cy),
                    (x1 - head, y1),
                    (x0, y1),
                ],
                milly_mermaid::BlockArrow::Left => vec![
                    (x1, y0),
                    (x0 + head, y0),
                    (x0, cy),
                    (x0 + head, y1),
                    (x1, y1),
                ],
                milly_mermaid::BlockArrow::Up => vec![
                    (x0, y1),
                    (x0, y0 + head),
                    (cx, y0),
                    (x1, y0 + head),
                    (x1, y1),
                ],
                milly_mermaid::BlockArrow::Down => vec![
                    (x0, y0),
                    (x1, y0),
                    (x1, y1 - head),
                    (cx, y1),
                    (x0, y1 - head),
                ],
            }
            .into_iter()
            .map(|(x, y)| masonry::kurbo::Point::new(x, y))
            .collect();
            canvas.shape(
                polygon(&points, true),
                Some(Tone::Panel(hue)),
                Some(Pen::new(Tone::Ink(stroke_hue), style::BORDER)),
            );
        } else {
            paint_node_shape(
                canvas,
                rect,
                node.shape,
                hue,
                Some(Pen::new(Tone::Ink(stroke_hue), style::BORDER)),
            );
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(node.label.x, node.label.y),
                node.label.text.as_str(),
                node.label.size,
                ink(hue),
            )
            .bold(),
        );
    }
    for edge in &block.edges {
        if let Some(label) = &edge.label {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(label.x, label.y),
                    label.text.as_str(),
                    label.size,
                    SECONDARY,
                )
                .medium()
                .backed(),
            );
        }
    }
}

fn paint_git_label(canvas: &mut Canvas, label: &milly_mermaid::layout::LaidGitLabel) {
    let brush = match label.hue {
        Some(hue) => ink(quadrant_hue(hue)),
        None => SECONDARY,
    };
    let mut text = Label::new(
        masonry::kurbo::Point::new(label.x, label.y),
        label.text.as_str(),
        label.size,
        brush,
    );
    if label.bold {
        text = text.bold();
    }
    text = match label.anchor {
        XYAnchor::Start => text.start(0.0),
        XYAnchor::Middle => text,
        XYAnchor::End => text.beside(-1.0),
    };
    if label.backed {
        text = text.backed();
    }
    if label.rotation.abs() > f64::EPSILON {
        text = text.rotated(label.rotation);
    }
    canvas.label(text);
}

fn git_ring(
    canvas: &mut Canvas,
    center: masonry::kurbo::Point,
    radius: f64,
    hue: Hue,
) {
    canvas.shape(
        masonry::kurbo::Circle::new(center, radius),
        Some(Tone::Editor),
        Some(Pen::new(Tone::Ink(hue), style::GIT_EDGE)),
    );
}

fn paint_gitgraph(canvas: &mut Canvas, git: &GitGraphLayout, source: &milly_mermaid::SourceMap) {
    for branch in &git.branches {
        let hue = quadrant_hue(branch.hue);
        if let Some(&line) = source.nodes.get(&branch.name) {
            canvas.source_line(line, SourceKind::Group, &[branch.line_from, branch.line_to]);
        }
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(branch.line_from.x, branch.line_from.y),
                masonry::kurbo::Point::new(branch.line_to.x, branch.line_to.y),
            ),
            None,
            Some(Pen::new(Tone::Role(hue, Look::Faint), style::GIT_BRANCH_LINE)),
        );
        paint_git_label(canvas, &branch.label);
    }
    for edge in &git.edges {
        let hue = quadrant_hue(edge.hue);
        let mut path = masonry::kurbo::BezPath::new();
        path.move_to((edge.from.x, edge.from.y));
        path.curve_to(
            (edge.c1.x, edge.c1.y),
            (edge.c2.x, edge.c2.y),
            (edge.to.x, edge.to.y),
        );
        let pen = Pen::new(Tone::Ink(hue), style::GIT_EDGE);
        let pen = if edge.dashed {
            pen.dashed()
        } else {
            pen.softened()
        };
        canvas.shape(path, None, Some(pen));
    }
    for (index, commit) in git.commits.iter().enumerate() {
        let hue = quadrant_hue(commit.hue);
        let center = masonry::kurbo::Point::new(commit.x, commit.y);
        let radius = commit.radius;
        if let Some(&line) = source.items.get(index) {
            let rect = masonry::kurbo::Rect::from_center_size(
                center,
                (
                    (radius + size::GAP_XS) * 2.0,
                    (radius + size::GAP_XS) * 2.0,
                ),
            );
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_FULL)),
            );
        }
        match commit.mark {
            GitMark::Normal => {
                canvas.shape(
                    masonry::kurbo::Circle::new(center, radius),
                    Some(Tone::Solid(hue)),
                    None,
                );
            }
            GitMark::Highlight => {
                canvas.shape(
                    masonry::kurbo::RoundedRect::from_rect(
                        masonry::kurbo::Rect::new(
                            commit.x - radius,
                            commit.y - radius,
                            commit.x + radius,
                            commit.y + radius,
                        ),
                        style::radius(style::GIT_HIGHLIGHT_RADIUS),
                    ),
                    Some(Tone::Solid(hue)),
                    None,
                );
            }
            GitMark::Merge | GitMark::Pick => {
                git_ring(canvas, center, radius, hue);
                canvas.shape(
                    masonry::kurbo::Circle::new(center, radius / 2.5),
                    Some(Tone::Solid(hue)),
                    None,
                );
            }
            GitMark::Reverse => {
                git_ring(canvas, center, radius, hue);
                let d = radius * 0.5;
                let pen = Some(Pen::new(Tone::Ink(hue), style::GIT_EDGE));
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(commit.x - d, commit.y - d),
                        masonry::kurbo::Point::new(commit.x + d, commit.y + d),
                    ),
                    None,
                    pen,
                );
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(commit.x - d, commit.y + d),
                        masonry::kurbo::Point::new(commit.x + d, commit.y - d),
                    ),
                    None,
                    pen,
                );
            }
        }
        if let Some(label) = &commit.label {
            paint_git_label(canvas, label);
        }
        if let Some(tag) = &commit.tag {
            let tag_hue = quadrant_hue(tag.hue);
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(tag.x, tag.y, tag.x + tag.w, tag.y + tag.h),
                    style::radius(style::GIT_TAG_RADIUS),
                ),
                Some(Tone::Role(tag_hue, Look::Chip)),
                None,
            );
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(tag.text_x, tag.text_y),
                    tag.text.as_str(),
                    tag.text_size,
                    ink(tag_hue),
                )
                .bold(),
            );
        }
    }
}

fn sankey_band_path(link: &milly_mermaid::layout::LaidSankeyLink) -> masonry::kurbo::BezPath {
    use masonry::kurbo::BezPath;
    let mid = (link.from_x + link.to_x) * 0.5;
    let inset = if link.thickness > size::SPACE_4 { size::BORDER_1 } else { 0.0 };
    let thickness = (link.thickness - inset * 2.0).max(0.1);
    let from_y = link.from_y + inset;
    let to_y = link.to_y + inset;
    let mut path = BezPath::new();
    path.move_to((link.from_x, from_y));
    path.curve_to((mid, from_y), (mid, to_y), (link.to_x, to_y));
    path.line_to((link.to_x, to_y + thickness));
    path.curve_to(
        (mid, to_y + thickness),
        (mid, from_y + thickness),
        (link.from_x, from_y + thickness),
    );
    path.close_path();
    path
}

fn paint_sankey(canvas: &mut Canvas, sankey: &SankeyLayout, source_map: &milly_mermaid::SourceMap) {
    for link in &sankey.links {
        let path = sankey_band_path(link);
        if let Some(&line) = source_map.edges.get(link.index) {
            let top = link.from_y.min(link.to_y);
            let bottom = (link.from_y + link.thickness).max(link.to_y + link.thickness);
            let rect = masonry::kurbo::Rect::new(
                link.from_x.min(link.to_x),
                top,
                link.from_x.max(link.to_x),
                bottom,
            );
            canvas.source_box(
                line,
                SourceKind::Edge,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
            );
        }
        let source = quadrant_hue(link.source_hue);
        let target = quadrant_hue(link.target_hue);
        match link.color {
            milly_mermaid::SankeyLinkColor::Source => canvas.wash(path, source, None),
            milly_mermaid::SankeyLinkColor::Target => canvas.wash(path, target, None),
            milly_mermaid::SankeyLinkColor::Hue(hue) => {
                canvas.wash(path, quadrant_hue(hue), None)
            }
            milly_mermaid::SankeyLinkColor::Gradient => {
                if style::appearance().gradients && source != target {
                    canvas.wash(path, source, Some(target));
                } else {
                    canvas.wash(path, source, None);
                }
            }
        }
    }
    for node in &sankey.nodes {
        let hue = quadrant_hue(node.hue);
        let rect = masonry::kurbo::Rect::new(
            node.x,
            node.y,
            node.x + node.w.max(0.1),
            node.y + node.h.max(0.1),
        );
        if let Some(&line) = source_map.nodes.get(&node.name) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(
                    rect.inflate(size::GAP_XS, size::GAP_XS),
                    style::radius(style::SANKEY_NODE_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::SANKEY_NODE_RADIUS)),
            Some(Tone::Role(hue, Look::Bar)),
            None,
        );
        let mut label = Label::new(
            masonry::kurbo::Point::new(node.label.x, node.label.y),
            node.label.text.as_str(),
            node.label.size,
            TEXT,
        )
        .medium();
        label = match node.label.anchor {
            XYAnchor::Start => label.start(0.0),
            XYAnchor::Middle => label,
            XYAnchor::End => label.beside(-1.0),
        };
        if node.label.inside {
            label = label.backed();
        }
        canvas.label(label);
    }
}

fn paint_gantt_label(
    canvas: &mut Canvas,
    label: &str,
    x: f64,
    y: f64,
    size: f64,
    weight_bold: bool,
    backed: bool,
) {
    let mut text = Label::new(
        masonry::kurbo::Point::new(x, y),
        label,
        size,
        TEXT,
    )
    .start(0.0);
    if weight_bold {
        text = text.bold();
    } else {
        text = text.medium();
    }
    if backed {
        text = text.backed();
    }
    canvas.label(text);
}

fn paint_gantt(canvas: &mut Canvas, gantt: &GanttLayout, source: &milly_mermaid::SourceMap) {
    for band in &gantt.excluded {
        canvas.shape(
            masonry::kurbo::Rect::new(
                band.x0,
                gantt.grid_top,
                band.x1,
                gantt.grid_bottom,
            ),
            Some(Tone::SurfaceSubtle),
            None,
        );
    }
    for tick in &gantt.ticks {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(tick.x, tick.grid_top),
                masonry::kurbo::Point::new(tick.x, tick.grid_bottom),
            ),
            None,
            Some(Pen::new(Tone::Grid, style::BORDER)),
        );
        if let Some(label) = &tick.label {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(tick.label_x, tick.label_y),
                    label.as_str(),
                    tick.label_size,
                    SECONDARY,
                )
                .medium()
                .start(0.0),
            );
        }
    }
    canvas.shape(
        masonry::kurbo::Line::new(
            masonry::kurbo::Point::new(gantt.chart_right, gantt.grid_top),
            masonry::kurbo::Point::new(gantt.chart_right, gantt.grid_bottom),
        ),
        None,
        Some(Pen::new(Tone::Grid, style::BORDER)),
    );
    if let Some(x) = gantt.today_x {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(x, gantt.grid_top),
                masonry::kurbo::Point::new(x, gantt.grid_bottom),
            ),
            None,
            Some(
                Pen::new(
                    Tone::Ink(Hue::Success),
                    style::edge_width(style::GANTT_MARKER),
                )
                .dashed(),
            ),
        );
    }
    for (index, section) in gantt.sections.iter().enumerate() {
        let hue = quadrant_hue(section.hue);
        if let Some(&line) = source.sections.get(index) {
            let width = super::canvas::width(&section.label, section.size) + size::GAP_LG;
            let rect = masonry::kurbo::Rect::new(
                section.x - size::GAP_XS,
                section.y - section.size * 0.8,
                section.x + width,
                section.y + section.size * 0.6,
            );
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
            );
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(section.x, section.y),
                section.label.as_str(),
                section.size,
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
    }
    for (index, task) in gantt.tasks.iter().enumerate() {
        let hue = quadrant_hue(task.hue);
        if let Some(&line) = source.items.get(index) {
            let rect = masonry::kurbo::Rect::new(
                task.x0,
                task.y - task.h * 0.5,
                task.x1,
                task.y + task.h * 0.5,
            )
            .union(masonry::kurbo::Rect::new(
                task.x0.min((task.x0 + task.x1) * 0.5),
                task.y - task.h.max(task.marker_half),
                task.x1.max((task.x0 + task.x1) * 0.5),
                task.y + task.h.max(task.marker_half),
            ))
            .inflate(size::GAP_XS, size::GAP_XS);
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::GANTT_BAR_RADIUS)),
            );
        }
        if task.milestone {
            let center = (task.x0 + task.x1) * 0.5;
            let reach = task.marker_half * std::f64::consts::SQRT_2;
            let points = [
                masonry::kurbo::Point::new(center, task.y - reach),
                masonry::kurbo::Point::new(center + reach, task.y),
                masonry::kurbo::Point::new(center, task.y + reach),
                masonry::kurbo::Point::new(center - reach, task.y),
            ];
            canvas.shape(
                polygon(&points, true),
                Some(Tone::Role(hue, Look::Flat)),
                None,
            );
            paint_gantt_label(
                canvas,
                &task.label,
                task.label_x,
                task.label_y,
                task.label_size,
                true,
                true,
            );
            continue;
        }
        let rect = masonry::kurbo::Rect::new(
            task.x0,
            task.y - task.h * 0.5,
            task.x1,
            task.y + task.h * 0.5,
        );
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                rect,
                style::radius(style::GANTT_BAR_RADIUS),
            ),
            Some(Tone::Role(
                hue,
                if task.active { Look::Head } else { Look::Solid },
            )),
            task.active
                .then(|| Pen::new(Tone::Editor, style::GANTT_BAR_RING)),
        );
        if let Some(progress) = &task.progress {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(progress.x, progress.y),
                    progress.text.as_str(),
                    progress.size,
                    ON_FILL,
                )
                .bold()
                .start(0.0),
            );
        }
        paint_gantt_label(
            canvas,
            &task.label,
            task.label_x,
            task.label_y,
            task.label_size,
            false,
            task.label_backed,
        );
    }
    for (index, marker) in gantt.markers.iter().enumerate() {
        let hue = quadrant_hue(marker.hue);
        if let Some(&line) = source.markers.get(index) {
            let rect = masonry::kurbo::Rect::new(
                marker.pill_x,
                marker.pill_y - marker.pill_h * 0.5,
                marker.pill_x + marker.pill_w,
                marker.pill_y + marker.pill_h * 0.5,
            )
            .union(masonry::kurbo::Rect::new(
                marker.x - size::GAP_XS,
                marker.y_top,
                marker.x + size::GAP_XS,
                marker.y_bottom,
            ));
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::GANTT_BAR_RADIUS)),
            );
        }
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(marker.x, marker.y_top),
                masonry::kurbo::Point::new(marker.x, marker.y_bottom),
            ),
            None,
            Some(
                Pen::new(
                    Tone::Ink(hue),
                    style::edge_width(style::GANTT_MARKER),
                )
                .dashed(),
            ),
        );
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                masonry::kurbo::Rect::new(
                    marker.pill_x,
                    marker.pill_y - marker.pill_h * 0.5,
                    marker.pill_x + marker.pill_w,
                    marker.pill_y + marker.pill_h * 0.5,
                ),
                style::radius(style::GANTT_BAR_RADIUS),
            ),
            Some(Tone::Role(hue, Look::Flat)),
            None,
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(
                    marker.pill_x + marker.pill_w * 0.5,
                    marker.pill_y,
                ),
                marker.label.as_str(),
                marker.text_size,
                ON_FILL,
            )
            .bold(),
        );
    }
}

fn paint_xy_text(canvas: &mut Canvas, text: &milly_mermaid::layout::LaidXYText) {
    let brush = match text.hue {
        Some(_) if text.inside => ON_FILL,
        Some(hue) => ink(quadrant_hue(hue)),
        None => SECONDARY,
    };
    let mut label = Label::new(
        masonry::kurbo::Point::new(text.x, text.y),
        text.text.as_str(),
        text.size,
        brush,
    );
    if text.hue.is_some() {
        label = label.bold();
    }
    label = match text.anchor {
        XYAnchor::Start => label.start(0.0),
        XYAnchor::Middle => label,
        XYAnchor::End => label.beside(-1.0),
    };
    if text.rotation.abs() > f64::EPSILON {
        label = label.rotated(text.rotation);
    }
    canvas.label(label);
}

fn paint_xy_segment(
    canvas: &mut Canvas,
    segment: &milly_mermaid::layout::LaidXYSegment,
    tone: Tone,
    width: f64,
) {
    canvas.shape(
        masonry::kurbo::Line::new(
            masonry::kurbo::Point::new(segment.x1, segment.y1),
            masonry::kurbo::Point::new(segment.x2, segment.y2),
        ),
        None,
        Some(Pen::new(tone, width)),
    );
}

fn paint_xychart(canvas: &mut Canvas, chart: &XYChartLayout, source: &milly_mermaid::SourceMap) {
    for line in &chart.grid {
        paint_xy_segment(canvas, line, Tone::Grid, chart.grid_width);
    }
    for mark in &chart.tick_marks {
        paint_xy_segment(canvas, mark, Tone::Border, chart.tick_width);
    }
    for line in &chart.axis_lines {
        paint_xy_segment(canvas, line, Tone::Border, chart.axis_width);
    }
    for label in &chart.value_labels {
        paint_xy_text(canvas, label);
    }
    for label in &chart.category_labels {
        paint_xy_text(canvas, label);
    }
    for label in chart.x_title.iter().chain(chart.y_title.iter()) {
        paint_xy_text(canvas, label);
    }
    for line in &chart.lines {
        if !line.emphasized || line.points.len() < 2 {
            continue;
        }
        let hue = quadrant_hue(line.hue);
        let first = line.points[0];
        let last = line.points[line.points.len() - 1];
        let mut area = line.points.clone();
        if chart.horizontal {
            area.push(ModelPoint::new(chart.value_baseline, last.y));
            area.push(ModelPoint::new(chart.value_baseline, first.y));
        } else {
            area.push(ModelPoint::new(last.x, chart.value_baseline));
            area.push(ModelPoint::new(first.x, chart.value_baseline));
        }
        let points = canvas_points(&area);
        canvas.shape(polygon(&points, true), Some(Tone::Fade(hue)), None);
    }
    for bar in &chart.bars {
        let hue = quadrant_hue(bar.hue);
        let rect = masonry::kurbo::Rect::new(
            bar.x,
            bar.y,
            bar.x + bar.w.max(0.1),
            bar.y + bar.h.max(0.1),
        );
        if let Some(&line) = source.items.get(bar.series) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(
                    rect.inflate(size::GAP_XS, size::GAP_XS),
                    style::radius(style::XY_BAR_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                rect,
                style::radius(style::XY_BAR_RADIUS),
            ),
            Some(if bar.emphasized {
                Tone::Solid(hue)
            } else {
                Tone::Faint(hue)
            }),
            None,
        );
        if let Some(label) = &bar.label {
            paint_xy_text(canvas, label);
        }
    }
    for line in &chart.lines {
        let hue = quadrant_hue(line.hue);
        if let Some(&source_line) = source.items.get(line.series) {
            canvas.source_line(source_line, SourceKind::Edge, &line.points);
        }
        if line.points.len() >= 2 {
            let points = canvas_points(&line.points);
            let width = style::edge_width(if line.emphasized {
                style::XY_LINE_THICK
            } else {
                style::XY_LINE
            });
            canvas.shape(
                polygon(&points, false),
                None,
                Some(Pen::new(Tone::Ink(hue), width).softened()),
            );
        }
        for point in &line.points {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(point.x, point.y),
                    line.dot_radius,
                ),
                Some(Tone::Solid(hue)),
                None,
            );
        }
        for label in &line.labels {
            paint_xy_text(canvas, label);
        }
    }
    for item in &chart.legend {
        paint_legend_item(
            canvas,
            quadrant_hue(item.hue),
            item.marker_x,
            item.marker_y,
            item.marker_radius,
            item.text_x,
            item.text_y,
            item.text_size,
            &item.label,
        );
    }
}

fn box_rect(x: f64, y: f64, w: f64, h: f64) -> masonry::kurbo::Rect {
    masonry::kurbo::Rect::new(x, y, x + w, y + h)
}

fn paint_kanban_chip(canvas: &mut Canvas, chip: &milly_mermaid::layout::LaidKanbanChip) {
    let hue = quadrant_hue(chip.hue);
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(
            masonry::kurbo::Rect::new(chip.x, chip.y, chip.x + chip.w, chip.y + chip.h),
            style::radius(style::KANBAN_CHIP_RADIUS),
        ),
        Some(Tone::Role(hue, Look::Chip)),
        None,
    );
    canvas.label(
        Label::new(
            masonry::kurbo::Point::new(chip.text_x, chip.text_y),
            chip.text.as_str(),
            chip.text_size,
            ink(hue),
        )
        .bold(),
    );
}

fn paint_kanban(canvas: &mut Canvas, kanban: &KanbanLayout, source: &milly_mermaid::SourceMap) {
    for (column_index, column) in kanban.columns.iter().enumerate() {
        let hue = quadrant_hue(column.hue);
        if let Some(&line) = source.columns.get(column_index) {
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(
                    box_rect(column.x, column.y, column.w, column.h),
                    style::radius(style::KANBAN_COLUMN_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                masonry::kurbo::Rect::new(
                    column.x,
                    column.y,
                    column.x + column.w,
                    column.y + column.h,
                ),
                style::radius(style::KANBAN_COLUMN_RADIUS),
            ),
            Some(Tone::Role(hue, Look::Group)),
            None,
        );
        canvas.shape(
            masonry::kurbo::Circle::new(
                masonry::kurbo::Point::new(column.dot_x, column.dot_y),
                column.dot_radius,
            ),
            Some(Tone::Solid(hue)),
            None,
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(column.title_x, column.title_y),
                column.title.as_str(),
                column.title_size,
                TEXT,
            )
            .bold()
            .start(0.0),
        );
        paint_kanban_chip(canvas, &column.count);
        for (card_index, card) in column.cards.iter().enumerate() {
            let rect = box_rect(card.x, card.y, card.w, card.h);
            let radius = style::radius(style::KANBAN_CARD_RADIUS);
            if let Some(&line) = source.cards.get(column_index).and_then(|cards| cards.get(card_index)) {
                canvas.source_box(line, SourceKind::Node, masonry::kurbo::RoundedRect::from_rect(rect, radius));
            }
            node_shadow(canvas, rect, radius);
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
                Some(Tone::Role(hue, Look::Sheet)),
                None,
            );
            for line in &card.lines {
                canvas.label(
                    Label::new(
                        masonry::kurbo::Point::new(line.x, line.y),
                        line.text.as_str(),
                        line.size,
                        TEXT,
                    )
                    .bold()
                    .start(0.0),
                );
            }
            for chip in &card.chips {
                paint_kanban_chip(canvas, chip);
            }
            for bar in &card.bars {
                let bar_hue = quadrant_hue(bar.hue);
                canvas.shape(
                    masonry::kurbo::RoundedRect::from_rect(
                        masonry::kurbo::Rect::new(
                            bar.x,
                            bar.y,
                            bar.x + bar.w,
                            bar.y + bar.h,
                        ),
                        style::radius(style::KANBAN_BAR_RADIUS),
                    ),
                    Some(if bar.lit {
                        Tone::Solid(bar_hue)
                    } else {
                        Tone::Border
                    }),
                    None,
                );
            }
        }
    }
}

fn pie_slice_path(
    cx: f64,
    cy: f64,
    radius: f64,
    hole: f64,
    start: f64,
    end: f64,
) -> masonry::kurbo::BezPath {
    use masonry::kurbo::{Arc, BezPath, Point};
    use std::f64::consts::TAU;
    let center = Point::new(cx, cy);
    let mut path = BezPath::new();
    let sweep = end - start;
    if sweep >= TAU - 1e-6 {
        path.move_to(Point::new(cx + radius, cy));
        path.extend(Arc::new(center, (radius, radius), 0.0, TAU, 0.0).append_iter(0.1));
        path.close_path();
        if hole > 0.0 {
            path.move_to(Point::new(cx + hole, cy));
            path.extend(Arc::new(center, (hole, hole), 0.0, -TAU, 0.0).append_iter(0.1));
            path.close_path();
        }
        return path;
    }
    let at = |r: f64, angle: f64| {
        Point::new(cx + angle.cos() * r, cy + angle.sin() * r)
    };
    if hole <= 0.0 {
        path.move_to(center);
        path.line_to(at(radius, start));
        path.extend(Arc::new(center, (radius, radius), start, sweep, 0.0).append_iter(0.1));
        path.close_path();
    } else {
        path.move_to(at(radius, start));
        path.extend(Arc::new(center, (radius, radius), start, sweep, 0.0).append_iter(0.1));
        path.line_to(at(hole, end));
        path.extend(Arc::new(center, (hole, hole), end, -sweep, 0.0).append_iter(0.1));
        path.close_path();
    }
    path
}

fn paint_pie(canvas: &mut Canvas, pie: &PieLayout, source: &milly_mermaid::SourceMap) {
    for (index, slice) in pie.slices.iter().enumerate() {
        if !slice.drawn {
            continue;
        }
        let cx = pie.center.x + slice.mid.cos() * slice.pull;
        let cy = pie.center.y + slice.mid.sin() * slice.pull;
        let hue = quadrant_hue(slice.hue);
        if let Some(&line) = source.items.get(index) {
            let steps = (((slice.end - slice.start).abs() / 0.2).ceil() as usize).max(2);
            let mut points = Vec::new();
            for step in 0..=steps {
                let angle = slice.start + (slice.end - slice.start) * step as f64 / steps as f64;
                points.push(masonry::kurbo::Point::new(
                    cx + angle.cos() * pie.radius,
                    cy + angle.sin() * pie.radius,
                ));
            }
            if pie.hole > 0.0 {
                for step in (0..=steps).rev() {
                    let angle = slice.start + (slice.end - slice.start) * step as f64 / steps as f64;
                    points.push(masonry::kurbo::Point::new(
                        cx + angle.cos() * pie.hole,
                        cy + angle.sin() * pie.hole,
                    ));
                }
            } else {
                points.push(masonry::kurbo::Point::new(cx, cy));
            }
            canvas.source_poly(line, SourceKind::Node, &points);
        }
        let path = pie_slice_path(cx, cy, pie.radius, pie.hole, slice.start, slice.end);
        canvas.shape(
            path,
            Some(Tone::Solid(hue)),
            Some(Pen::new(
                if slice.pulled { Tone::Ink(hue) } else { Tone::Editor },
                style::PIE_SEAM,
            )),
        );
    }
    for slice in &pie.slices {
        if !slice.drawn {
            continue;
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(slice.label_x, slice.label_y),
                slice.label_text.as_str(),
                slice.label_size,
                ON_FILL,
            )
            .bold(),
        );
    }
    if pie.hole > 0.0 && pie.total > 0.0 {
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(pie.center.x, pie.center.y),
                super::number(pie.total),
                style::PIE_TOTAL,
                TEXT,
            )
            .bold(),
        );
    }
    for item in &pie.legend {
        let hue = quadrant_hue(item.hue);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                masonry::kurbo::Rect::new(
                    item.marker_x,
                    item.marker_y,
                    item.marker_x + item.marker_size,
                    item.marker_y + item.marker_size,
                ),
                style::radius(style::PIE_SWATCH_RADIUS),
            ),
            Some(Tone::Solid(hue)),
            None,
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(item.text_x, item.text_y),
                item.label.as_str(),
                item.text_size,
                TEXT,
            )
            .medium()
            .start(0.0),
        );
        if let Some(detail) = &item.detail {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(item.detail_x, item.text_y),
                    detail.as_str(),
                    item.text_size,
                    SECONDARY,
                )
                .start(0.0),
            );
        }
    }
}

fn paint_treemap(canvas: &mut Canvas, treemap: &TreemapLayout, source: &milly_mermaid::SourceMap) {
    for cell in &treemap.cells {
        let (hue, rect) = indexed_cell(cell.hue, cell.x, cell.y, cell.w, cell.h);
        let radius = if cell.has_children {
            style::radius(style::TREEMAP_PARENT_RADIUS)
        } else {
            style::radius(style::TREEMAP_LEAF_RADIUS)
        };
        if let Some(&line) = source.items.get(cell.item) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
            );
        }
        node_shadow(canvas, rect, radius);
        let border = cell
            .stroke_hue
            .map(|stroke| {
                Pen::new(
                    Tone::Ink(quadrant_hue(stroke)),
                    treemap.border_width.max(1.0),
                )
            })
            .or_else(|| {
                cell.has_children.then(|| {
                    Pen::new(Tone::Ink(hue), style::BORDER).softened()
                })
            });
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, radius),
            Some(if cell.has_children {
                Tone::Role(hue, Look::Zone)
            } else {
                Tone::Role(hue, Look::Solid)
            }),
            border,
        );
        if let Some(line) = &cell.name {
            let (brush, weight_bold) = if cell.has_children {
                (ink(hue), true)
            } else {
                (ON_FILL, true)
            };
            let mut label = Label::new(
                masonry::kurbo::Point::new(line.x, line.y),
                line.text.as_str(),
                line.size,
                brush,
            )
            .start(0.0);
            if weight_bold {
                label = label.bold();
            }
            canvas.label(label);
        }
        if let Some(line) = &cell.value {
            let brush = if cell.has_children { ink(hue) } else { ON_FILL };
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    brush,
                )
                .medium()
                .start(0.0),
            );
        }
    }
}

fn paint_radar(canvas: &mut Canvas, radar: &RadarLayout, source: &milly_mermaid::SourceMap) {
    if radar.radius <= 0.0 {
        return;
    }
    let grid = Pen::new(Tone::Border, style::RADAR_GRATICULE);
    if let Some(outer) = radar.rings.last() {
        canvas.shape(polygon(&canvas_points(outer), true), Some(Tone::Plot), None);
    }
    for ring in &radar.rings {
        canvas.shape(
            polygon(&canvas_points(ring), true),
            None,
            Some(grid),
        );
    }
    for axis in &radar.axes {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(radar.center.x, radar.center.y),
                masonry::kurbo::Point::new(axis.end.x, axis.end.y),
            ),
            None,
            Some(grid),
        );
        for line in &axis.label_lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    SECONDARY,
                )
                .start(0.0),
            );
        }
    }
    for (index, curve) in radar.curves.iter().enumerate() {
        let hue = super::hue(curve.hue);
        if let Some(&line) = source.items.get(index) {
            canvas.source_line(line, SourceKind::Edge, &curve.points);
        }
        let ops = milly_mermaid::rounded_closed_path(&curve.points, curve.tension);
        let path = path_ops_bezier(&ops);
        canvas.shape(
            path,
            Some(Tone::Fade(hue)),
            Some(Pen::new(Tone::Solid(hue), style::RADAR_CURVE_STROKE).softened()),
        );
        for point in &curve.points {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(point.x, point.y),
                    style::RADAR_POINT_RADIUS,
                ),
                Some(Tone::Role(hue, Look::Ring)),
                None,
            );
        }
    }
    for item in &radar.legend {
        paint_legend_item(
            canvas,
            super::hue(item.hue),
            item.dot_x,
            item.dot_y,
            item.dot_radius,
            item.text.x,
            item.text.y,
            item.text.size,
            &item.label,
        );
    }
}

fn diamond_marker(canvas: &mut Canvas, tip: ModelPoint, from: ModelPoint, hue: Hue) {
    let (ux, uy) = unit_toward(tip, from);
    let size = style::ARROW_HEAD * 1.5;
    let half = style::MARKER_RADIUS * 1.2;
    let back = (tip.x - ux * size, tip.y - uy * size);
    let mid = (tip.x - ux * size * 0.5, tip.y - uy * size * 0.5);
    let (px, py) = (-uy, ux);
    let points = [
        masonry::kurbo::Point::new(tip.x, tip.y),
        masonry::kurbo::Point::new(mid.0 + px * half, mid.1 + py * half),
        masonry::kurbo::Point::new(back.0, back.1),
        masonry::kurbo::Point::new(mid.0 - px * half, mid.1 - py * half),
    ];
    canvas.shape(polygon(&points, true), Some(Tone::Role(hue, Look::Tip)), None);
}

fn cross_marker(
    canvas: &mut Canvas,
    center: masonry::kurbo::Point,
    pen: Pen,
    fill: Option<Tone>,
) {
    let mark = style::MARKER_RADIUS;
    let p = |x: f64, y: f64| masonry::kurbo::Point::new(x, y);
    let mut line = |a: masonry::kurbo::Point, b: masonry::kurbo::Point| {
        canvas.shape(masonry::kurbo::Line::new(a, b), fill, Some(pen));
    };
    line(p(center.x - mark, center.y - mark), p(center.x + mark, center.y + mark));
    line(p(center.x - mark, center.y + mark), p(center.x + mark, center.y - mark));
}

fn er_cardinality_marker(
    canvas: &mut Canvas,
    tip: ModelPoint,
    toward: ModelPoint,
    token: &str,
    pen: Pen,
) {
    let (dx, dy) = (toward.x - tip.x, toward.y - tip.y);
    let length = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let (px, py) = (-uy, ux);
    let step = style::MARKER_RADIUS;
    let at = |along: f64, side: f64| {
        masonry::kurbo::Point::new(
            tip.x + ux * along + px * side,
            tip.y + uy * along + py * side,
        )
    };
    let bars = token.chars().filter(|ch| *ch == '|').count();
    for index in 0..bars {
        let along = step * (1.4 + index as f64 * 0.9);
        canvas.shape(
            masonry::kurbo::Line::new(at(along, -step), at(along, step)),
            None,
            Some(pen),
        );
    }
    if token.contains('o') {
        canvas.shape(
            masonry::kurbo::Circle::new(at(step * 1.4, 0.0), step * 0.55),
            Some(Tone::Editor),
            Some(pen),
        );
    }
    if token.contains('{') || token.contains('}') {
        let base = at(step * 2.4, 0.0);
        for side in [-step * 1.2, 0.0, step * 1.2] {
            canvas.shape(
                masonry::kurbo::Line::new(base, at(0.0, side)),
                None,
                Some(pen),
            );
        }
    }
}

fn edge(canvas: &mut Canvas, edge: &milly_mermaid::layout::RoutedEdge, from_hue: Hue, to_hue: Option<Hue>) {
    if edge.points.len() < 2 || edge.style == EdgeStyle::Invisible {
        return;
    }
    let line_override = edge
        .metadata
        .get("c4_line_hue")
        .or_else(|| edge.metadata.get("line_hue"))
        .and_then(|value| value.parse::<usize>().ok())
        .map(quadrant_hue);
    let stroke_hue = line_override.unwrap_or(from_hue);
    let points = canvas_points(&edge.points);
    let tone = Tone::Ink(stroke_hue);
    let pen = match edge.style {
        EdgeStyle::Dotted => Pen::new(tone, LINK).dashed(),
        EdgeStyle::Thick => Pen::new(tone, style::LINK_THICK),
        EdgeStyle::Solid | EdgeStyle::Invisible => Pen::new(tone, LINK),
    }
    .edge()
    .towards(if line_override.is_some() { None } else { to_hue });
    canvas.shape(connector_bezier(&edge.points), None, Some(pen.softened()));
    let end = *points.last().unwrap();
    match edge.end {
        End::Arrow => arrowhead(canvas, edge.points[edge.points.len() - 1], edge.points[edge.points.len() - 2], stroke_hue, false),
        End::Triangle => arrowhead(canvas, edge.points[edge.points.len() - 1], edge.points[edge.points.len() - 2], stroke_hue, true),
        End::Circle => canvas.shape(masonry::kurbo::Circle::new(end, style::MARKER_RADIUS), Some(Tone::Editor), Some(pen)),
        End::Cross => cross_marker(canvas, end, pen, None),
        End::Diamond => diamond_marker(
            canvas,
            edge.points[edge.points.len() - 1],
            edge.points[edge.points.len() - 2],
            stroke_hue,
        ),
        End::None => {}
    }
    match edge.start {
        End::Arrow => arrowhead(canvas, edge.points[0], edge.points[1], stroke_hue, false),
        End::Triangle => arrowhead(canvas, edge.points[0], edge.points[1], stroke_hue, true),
        End::Circle => {
            canvas.shape(
                masonry::kurbo::Circle::new(points[0], style::MARKER_RADIUS),
                Some(Tone::Editor),
                Some(pen),
            );
        }
        End::Cross => cross_marker(
            canvas,
            masonry::kurbo::Point::new(edge.points[0].x, edge.points[0].y),
            pen,
            Some(Tone::Editor),
        ),
        End::Diamond => diamond_marker(canvas, edge.points[0], edge.points[1], stroke_hue),
        End::None => {}
    }
    if let Some(token) = edge.metadata.get("er_from") {
        er_cardinality_marker(canvas, edge.points[0], edge.points[1], token, pen);
    }
    if let Some(token) = edge.metadata.get("er_to") {
        let last = edge.points.len() - 1;
        er_cardinality_marker(
            canvas,
            edge.points[last],
            edge.points[last - 1],
            token,
            pen,
        );
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        let text = single(label);
        let (first, last) = (edge.points[0], *edge.points.last().unwrap());
        let lift = if (last.x - first.x).abs() >= (last.y - first.y).abs() { style::CHIP * 1.4 } else { 0.0 };
        let label_hue = edge
            .metadata
            .get("c4_text_hue")
            .and_then(|value| value.parse::<usize>().ok())
            .map(quadrant_hue)
            .unwrap_or(from_hue);
        canvas.chip(masonry::kurbo::Point::new(at.x, at.y - lift), &text, label_hue);
    }
}

fn paint_tree_icon(canvas: &mut Canvas, x: f64, y: f64, size: f64, icon: &str) {
    let glyph = milly_mermaid::icon_glyph(icon);
    let hue = match glyph {
        IconGlyph::Folder | IconGlyph::Star | IconGlyph::Lock => Hue::Warning,
        IconGlyph::File | IconGlyph::User | IconGlyph::Git | IconGlyph::Cloud | IconGlyph::Mail => {
            Hue::Info
        }
        IconGlyph::Data => Hue::Idea,
        _ => Hue::Accent,
    };
    paint_icon_glyph(canvas, glyph, x, y, size, hue);
}

fn paint_icon_glyph(canvas: &mut Canvas, glyph: IconGlyph, x: f64, y: f64, size: f64, hue: Hue) {
    let s = size;
    let rect = masonry::kurbo::Rect::new(x, y, x + s, y + s);
    let pen = Pen::border(Tone::Ink(hue));
    let p = |fx: f64, fy: f64| masonry::kurbo::Point::new(x + fx * s, y + fy * s);
    let line = |canvas: &mut Canvas, a: (f64, f64), b: (f64, f64)| {
        canvas.shape(
            masonry::kurbo::Line::new(p(a.0, a.1), p(b.0, b.1)),
            None,
            Some(pen),
        );
    };
    let frame = |canvas: &mut Canvas, fill: Tone| {
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
            Some(fill),
            Some(pen),
        );
    };
    match glyph {
        IconGlyph::Folder => {
            let tab = masonry::kurbo::Rect::new(x, y + s * 0.12, x + s * 0.45, y + s * 0.34);
            let body = masonry::kurbo::Rect::new(x, y + s * 0.24, x + s, y + s);
            let fill = Some(Tone::Role(hue, Look::Tip));
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(body, style::radius(size::RADIUS_SM)),
                fill,
                None,
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(tab, style::radius(size::RADIUS_SM)),
                fill,
                None,
            );
        }
        IconGlyph::File => {
            frame(canvas, Tone::Faint(hue));
            line(canvas, (0.3, 0.58), (0.72, 0.58));
        }
        IconGlyph::Code => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.38, 0.36), (0.24, 0.5));
            line(canvas, (0.24, 0.5), (0.38, 0.64));
            line(canvas, (0.62, 0.36), (0.76, 0.5));
            line(canvas, (0.76, 0.5), (0.62, 0.64));
        }
        IconGlyph::Book => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.3, 0.14), (0.3, 0.86));
            line(canvas, (0.42, 0.38), (0.74, 0.38));
            line(canvas, (0.42, 0.58), (0.68, 0.58));
        }
        IconGlyph::Image => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            canvas.shape(
                masonry::kurbo::Circle::new(p(0.32, 0.32), s * 0.08),
                Some(Tone::Ink(hue)),
                None,
            );
            line(canvas, (0.12, 0.84), (0.36, 0.58));
            line(canvas, (0.36, 0.58), (0.56, 0.72));
            line(canvas, (0.56, 0.72), (0.86, 0.46));
        }
        IconGlyph::Data => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.16, 0.42), (0.84, 0.42));
            line(canvas, (0.16, 0.66), (0.84, 0.66));
        }
        IconGlyph::Config => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.22, 0.34), (0.54, 0.34));
            line(canvas, (0.5, 0.52), (0.8, 0.52));
            line(canvas, (0.22, 0.7), (0.68, 0.7));
        }
        IconGlyph::User => {
            canvas.shape(
                masonry::kurbo::Circle::new(p(0.5, 0.34), s * 0.16),
                Some(Tone::Ink(hue)),
                None,
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(x + s * 0.24, y + s * 0.56, x + s * 0.76, y + s * 0.88),
                    style::radius(s * 0.18),
                ),
                Some(Tone::Ink(hue)),
                None,
            );
        }
        IconGlyph::Git => {
            line(canvas, (0.3, 0.25), (0.3, 0.75));
            line(canvas, (0.3, 0.5), (0.7, 0.38));
            for (fx, fy) in [(0.3, 0.25), (0.3, 0.75), (0.7, 0.38)] {
                canvas.shape(
                    masonry::kurbo::Circle::new(p(fx, fy), s * 0.11),
                    Some(Tone::Ink(hue)),
                    None,
                );
            }
        }
        IconGlyph::Terminal => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.24, 0.34), (0.4, 0.48));
            line(canvas, (0.4, 0.48), (0.24, 0.62));
            line(canvas, (0.54, 0.68), (0.78, 0.68));
        }
        IconGlyph::Star => {
            let points: Vec<_> = (0..8)
                .map(|step| {
                    let angle = -std::f64::consts::FRAC_PI_2
                        + step as f64 * std::f64::consts::TAU / 8.0;
                    let radius = if step % 2 == 0 { s * 0.5 } else { s * 0.2 };
                    masonry::kurbo::Point::new(
                        x + s / 2.0 + angle.cos() * radius,
                        y + s / 2.0 + angle.sin() * radius,
                    )
                })
                .collect();
            canvas.shape(polygon(&points, true), Some(Tone::Solid(hue)), None);
        }
        IconGlyph::Cloud => {
            let fill = Some(Tone::Ink(hue));
            for (fx, fy, radius) in [
                (0.34, 0.58, 0.18),
                (0.54, 0.44, 0.24),
                (0.72, 0.58, 0.16),
            ] {
                canvas.shape(
                    masonry::kurbo::Circle::new(p(fx, fy), s * radius),
                    fill,
                    None,
                );
            }
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(
                        x + s * 0.2,
                        y + s * 0.54,
                        x + s * 0.82,
                        y + s * 0.76,
                    ),
                    style::radius(s * 0.1),
                ),
                fill,
                None,
            );
        }
        IconGlyph::Lock => {
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(
                        x + s * 0.34,
                        y + s * 0.14,
                        x + s * 0.66,
                        y + s * 0.56,
                    ),
                    style::radius(s * 0.16),
                ),
                None,
                Some(pen),
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(
                        x + s * 0.24,
                        y + s * 0.46,
                        x + s * 0.76,
                        y + s * 0.88,
                    ),
                    style::radius(size::RADIUS_SM),
                ),
                Some(Tone::Ink(hue)),
                None,
            );
        }
        IconGlyph::Mail => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.16, 0.32), (0.5, 0.56));
            line(canvas, (0.5, 0.56), (0.84, 0.32));
        }
        IconGlyph::Calendar => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            line(canvas, (0.16, 0.38), (0.84, 0.38));
            line(canvas, (0.36, 0.14), (0.36, 0.28));
            line(canvas, (0.64, 0.14), (0.64, 0.28));
            canvas.shape(
                masonry::kurbo::Circle::new(p(0.4, 0.62), s * 0.06),
                Some(Tone::Ink(hue)),
                None,
            );
        }
        IconGlyph::Unknown => {
            frame(canvas, Tone::Role(hue, Look::Chip));
            canvas.shape(
                masonry::kurbo::Circle::new(p(0.5, 0.5), s * 0.13),
                Some(Tone::Ink(hue)),
                None,
            );
        }
    }
}

fn usecase_hue(node: &PlacedNode) -> Hue {
    if let Some(hue) = node
        .metadata
        .get("uc_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
    {
        return quadrant_hue(hue);
    }
    match node.metadata.get("uc_kind").map(String::as_str) {
        Some("actor") => Hue::Info,
        Some("note") => Hue::Warning,
        Some("json") => Hue::Idea,
        _ => Hue::Accent,
    }
}

fn paint_usecase_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let rect = masonry::kurbo::Rect::new(placed.x, placed.y, placed.x + placed.w, placed.y + placed.h);
    let center = rect.center();
    let kind = placed.metadata.get("uc_kind").map(String::as_str).unwrap_or("usecase");
    let stroke_hue = placed
        .metadata
        .get("uc_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue, quadrant_hue);
    let stereotype = placed.metadata.get("uc_stereotype");
    let business = placed.metadata.get("uc_business").is_some_and(|value| value == "true");
    match kind {
        "actor" => {
            let stereo_h = if stereotype.is_some() { style::BODY * 1.2 } else { 0.0 };
            let label_h = style::BODY * 1.4 + stereo_h;
            let glyph_h = (placed.h - label_h - style::NODE_PAD_Y * 0.4).max(16.0);
            let cx = center.x;
            let actor_type = placed
                .metadata
                .get("uc_actor")
                .map(String::as_str)
                .unwrap_or_else(|| {
                    if placed.metadata.contains_key("uc_icon") {
                        "icon"
                    } else {
                        "normal"
                    }
                });
            let pen = Pen::new(Tone::Ink(stroke_hue), LINK);
            match actor_type {
                "icon" => {
                    let frame = glyph_h * 0.45;
                    let top = placed.y + (glyph_h - frame) / 2.0;
                    canvas.shape(
                        masonry::kurbo::RoundedRect::from_rect(
                            masonry::kurbo::Rect::new(
                                cx - frame / 2.0,
                                top,
                                cx + frame / 2.0,
                                top + frame,
                            ),
                            style::radius(size::RADIUS_SM),
                        ),
                        Some(Tone::Role(hue, Look::Chip)),
                        Some(Pen::border(Tone::Ink(stroke_hue))),
                    );
                    if let Some(icon) = placed.metadata.get("uc_icon") {
                        let glyph = milly_mermaid::icon_glyph(icon);
                        if glyph != IconGlyph::Unknown {
                            let inner = frame * 0.62;
                            paint_icon_glyph(
                                canvas,
                                glyph,
                                cx - inner / 2.0,
                                top + (frame - inner) / 2.0,
                                inner,
                                stroke_hue,
                            );
                        }
                    }
                }
                "awesome" => {
                    let scale = glyph_h / 64.0;
                    let top = placed.y;
                    let map = |x: f64, y: f64| {
                        masonry::kurbo::Point::new(cx + x * scale, top + (y + 34.0) * scale)
                    };
                    let fill = Some(Tone::Role(hue, Look::Tip));
                    canvas.shape(
                        masonry::kurbo::Circle::new(map(0.0, -21.0), 13.0 * scale),
                        fill,
                        None,
                    );
                    let mut body = masonry::kurbo::BezPath::new();
                    body.move_to(map(-24.0, 25.0));
                    body.curve_to(map(-24.0, 7.0), map(-14.0, -3.0), map(0.0, -3.0));
                    body.curve_to(map(14.0, -3.0), map(24.0, 7.0), map(24.0, 25.0));
                    body.curve_to(map(24.0, 28.0), map(21.0, 30.0), map(18.0, 30.0));
                    body.line_to(map(-18.0, 30.0));
                    body.curve_to(map(-21.0, 30.0), map(-24.0, 28.0), map(-24.0, 25.0));
                    body.close_path();
                    canvas.shape(body, fill, None);
                }
                "hollow" => {
                    let scale = glyph_h / 60.0;
                    let map = |x: f64, y: f64| {
                        masonry::kurbo::Point::new(cx + x * scale, placed.y + (y + 32.0) * scale)
                    };
                    canvas.shape(
                        masonry::kurbo::Circle::new(map(0.0, -23.0), 9.0 * scale),
                        Some(Tone::Editor),
                        Some(pen),
                    );
                    let points = [
                        map(-22.0, -10.0),
                        map(22.0, -10.0),
                        map(22.0, 0.0),
                        map(6.0, 0.0),
                        map(22.0, 17.0),
                        map(13.0, 28.0),
                        map(0.0, 13.0),
                        map(-13.0, 28.0),
                        map(-22.0, 17.0),
                        map(-6.0, 0.0),
                        map(-22.0, 0.0),
                    ];
                    canvas.shape(polygon(&points, true), Some(Tone::Editor), Some(pen));
                }
                _ => {
                    let head_r = glyph_h * 0.13;
                    let head_y = placed.y + glyph_h * 0.22;
                    canvas.shape(
                        masonry::kurbo::Circle::new(masonry::kurbo::Point::new(cx, head_y), head_r),
                        Some(Tone::Ink(hue)),
                        None,
                    );
                    let line = |canvas: &mut Canvas, a: (f64, f64), b: (f64, f64)| {
                        canvas.shape(
                            masonry::kurbo::Line::new(
                                masonry::kurbo::Point::new(a.0, a.1),
                                masonry::kurbo::Point::new(b.0, b.1),
                            ),
                            None,
                            Some(pen),
                        );
                    };
                    let body_top = placed.y + glyph_h * 0.35;
                    let body_bottom = placed.y + glyph_h * 0.68;
                    line(canvas, (cx, body_top), (cx, body_bottom));
                    let arm_y = placed.y + glyph_h * 0.47;
                    line(canvas, (cx - glyph_h * 0.25, arm_y), (cx + glyph_h * 0.25, arm_y));
                    line(canvas, (cx, body_bottom), (cx - glyph_h * 0.20, placed.y + glyph_h * 0.98));
                    line(canvas, (cx, body_bottom), (cx + glyph_h * 0.20, placed.y + glyph_h * 0.98));
                }
            }
            if business {
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(cx - glyph_h * 0.28, placed.y + glyph_h * 0.85),
                        masonry::kurbo::Point::new(cx + glyph_h * 0.28, placed.y + glyph_h * 0.15),
                    ),
                    None,
                    Some(Pen::new(Tone::Ink(stroke_hue), LINK)),
                );
            }
            let bottom = rect.y1 - style::NODE_PAD_Y * 0.4;
            if let Some(text) = stereotype {
                canvas.label(
                    Label::new(
                        masonry::kurbo::Point::new(cx, bottom - label_h + stereo_h / 2.0),
                        format!("<<{text}>>"),
                        SMALL,
                        SECONDARY,
                    )
                    .medium(),
                );
            }
            canvas.label(Label::new(masonry::kurbo::Point::new(cx, bottom - (style::BODY * 1.4) / 2.0), label_text(&placed.label), BODY, ink(hue)).bold());
        }
        "note" => warning_box(canvas, rect, &placed.label, false),
        "json" => {
            let fill = if placed.metadata.contains_key("uc_hue") {
                Some(Tone::Panel(hue))
            } else {
                Some(Tone::SurfaceSubtle)
            };
            let border = placed
                .metadata
                .contains_key("uc_stroke_hue")
                .then(|| Pen::border(Tone::Ink(stroke_hue)));
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
                fill,
                border,
            );
            let row_h = style::BODY * 1.5;
            let left = rect.x0 + size::GAP_XL;
            canvas.label(Label::new(masonry::kurbo::Point::new(left, rect.y0 + row_h / 2.0), label_text(&placed.label), BODY, ink(hue)).bold().start(0.0));
            canvas.shape(
                masonry::kurbo::Line::new(
                    masonry::kurbo::Point::new(rect.x0, rect.y0 + row_h),
                    masonry::kurbo::Point::new(rect.x1, rect.y0 + row_h),
                ),
                None,
                border.or_else(|| Some(Pen::border(Tone::Border))),
            );
            if let Some(rows) = placed.metadata.get("uc_rows") {
                for (index, row) in rows.lines().enumerate() {
                    let (key, value) = row.split_once('\t').unwrap_or((row, ""));
                    let y = rect.y0 + row_h * (index as f64 + 1.5);
                    canvas.label(Label::new(masonry::kurbo::Point::new(left, y), key, SMALL, SECONDARY).start(0.0));
                    canvas.label(Label::new(masonry::kurbo::Point::new(rect.x0 + rect.width() * 0.48, y), value, SMALL, TEXT).start(0.0));
                }
            }
        }
        _ => {
            let border = Some(Pen::border(Tone::Ink(stroke_hue)));
            if placed.shape == ModelShape::Ellipse {
                canvas.shape(
                    masonry::kurbo::Ellipse::new(center, (rect.width() / 2.0, rect.height() / 2.0), 0.0),
                    Some(Tone::Panel(hue)),
                    border,
                );
            } else if let Some(outline) = (Node { rect, shape: NodeShape::Rectangle }).outline() {
                canvas.shape(outline, Some(Tone::Panel(hue)), border);
            }
            if let Some(text) = stereotype {
                canvas.label(
                    Label::new(
                        masonry::kurbo::Point::new(center.x, center.y - style::BODY * 0.75),
                        format!("<<{text}>>"),
                        SMALL,
                        SECONDARY,
                    )
                    .medium(),
                );
            }
            let label_y = if stereotype.is_some() {
                center.y + style::BODY * 0.5
            } else {
                center.y
            };
            canvas.label(
                Label::new(masonry::kurbo::Point::new(center.x, label_y), label_text(&placed.label), BODY, ink(hue)).bold(),
            );
            if business {
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(rect.x0 + rect.width() * 0.15, rect.y0 + rect.height() * 0.85),
                        masonry::kurbo::Point::new(rect.x0 + rect.width() * 0.85, rect.y0 + rect.height() * 0.15),
                    ),
                    None,
                    Some(Pen::new(Tone::Ink(stroke_hue), LINK)),
                );
            }
        }
    }
}

fn cynefin_hue(domain: CynefinDomain) -> Hue {
    match domain {
        CynefinDomain::Complex => Hue::Idea,
        CynefinDomain::Complicated => Hue::Accent,
        CynefinDomain::Clear => Hue::Success,
        CynefinDomain::Chaotic => Hue::Danger,
        CynefinDomain::Confusion => Hue::Warning,
    }
}

fn cynefin_domain_rect(
    domain: &milly_mermaid::layout::LaidCynefinDomain,
) -> (Hue, masonry::kurbo::Rect) {
    (
        cynefin_hue(domain.domain),
        masonry::kurbo::Rect::new(
            domain.x,
            domain.y,
            domain.x + domain.w,
            domain.y + domain.h,
        ),
    )
}

fn paint_cynefin(canvas: &mut Canvas, cynefin: &CynefinLayout, source: &milly_mermaid::SourceMap) {
    for domain in cynefin.domains.iter().filter(|domain| !domain.ellipse) {
        let (hue, rect) = cynefin_domain_rect(domain);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::GROUP_RADIUS)),
            Some(Tone::Role(hue, Look::Chip)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        let label_x = domain.x + cynefin.inner_pad;
        let top = domain.y + cynefin.inner_pad;
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(label_x, top + style::CYNEFIN_TITLE),
                domain.domain.label(),
                BODY,
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
        if cynefin.show_descriptions {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(
                        label_x,
                        top + style::CYNEFIN_DESCRIPTION,
                    ),
                    domain.domain.description(),
                    SMALL,
                    SECONDARY,
                )
                .start(0.0),
            );
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(label_x, top + style::CYNEFIN_PRACTICE),
                    domain.domain.practice(),
                    SMALL,
                    SECONDARY,
                )
                .start(0.0),
            );
        }
    }
    // Boundaries sit in the corridor between quadrants and pass behind the
    // centre ellipse, so they never slice through the Confusion domain.
    for boundary in &cynefin.boundaries {
        if boundary.points.len() < 2 {
            continue;
        }
        let points = canvas_points(&boundary.points);
        let pen = if boundary.cliff {
            Pen::new(Tone::Ink(Hue::Danger), style::CYNEFIN_CLIFF)
        } else {
            Pen::new(Tone::Edge, style::CYNEFIN_BOUNDARY)
        }
        .softened();
        canvas.shape(polygon(&points, false), None, Some(pen));
    }
    for domain in cynefin.domains.iter().filter(|domain| domain.ellipse) {
        let (hue, rect) = cynefin_domain_rect(domain);
        canvas.shape(
            masonry::kurbo::Ellipse::new(
                rect.center(),
                (domain.w / 2.0, domain.h / 2.0),
                0.0,
            ),
            Some(Tone::Panel(hue)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(
                    rect.center().x,
                    domain.y + style::CYNEFIN_CENTER_TITLE,
                ),
                domain.domain.label(),
                BODY,
                ink(hue),
            )
            .bold(),
        );
    }
    for (index, transition) in cynefin.transitions.iter().enumerate() {
        if transition.points.len() < 2 {
            continue;
        }
        if let Some(&line) = source.edges.get(index) {
            canvas.source_line(line, SourceKind::Edge, &transition.points);
        }
        let points = canvas_points(&transition.points);
        let pen = Pen::new(Tone::Ink(Hue::Accent), style::CYNEFIN_TRANSITION).softened();
        canvas.shape(polygon(&points, false), None, Some(pen));
        let last = transition.points.len() - 1;
        arrowhead(canvas, transition.points[last], transition.points[last - 1], Hue::Accent, false);
        if let (Some(label), Some(at)) = (&transition.label, transition.label_at) {
            let text = single(label);
            canvas.chip(masonry::kurbo::Point::new(at.x, at.y), &text, Hue::Accent);
        }
    }
    for (index, item) in cynefin.items.iter().enumerate() {
        let hue = cynefin_hue(item.domain);
        let rect = masonry::kurbo::Rect::new(item.x, item.y, item.x + item.w, item.y + item.h);
        if let Some(&line) = source.items.get(index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::CHIP_RADIUS)),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::CHIP_RADIUS)),
            Some(Tone::Role(hue, Look::Plate)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        canvas.label(
            Label::new(rect.center(), label_text(&item.label), BODY, ink(hue)).medium(),
        );
    }
}

fn railroad_hue(kind: RailroadBoxKind) -> Hue {
    match kind {
        RailroadBoxKind::Terminal => Hue::Accent,
        RailroadBoxKind::Nonterminal => Hue::Idea,
        RailroadBoxKind::Special => Hue::Warning,
    }
}

fn agentflow_hue(node: &PlacedNode) -> Hue {
    match node.metadata.get("af_kind").map(String::as_str) {
        Some("input") => Hue::Info,
        Some("tool") => Hue::Idea,
        Some("decision") => Hue::Warning,
        Some("refdoc") => Hue::Success,
        Some("action") => Hue::Danger,
        Some("connector") => Hue::Surface,
        Some("collapsed") => Hue::Accent,
        _ => Hue::Accent,
    }
}

fn paint_node_shape(
    canvas: &mut Canvas,
    rect: masonry::kurbo::Rect,
    shape: ModelShape,
    hue: Hue,
    border: Option<Pen>,
) {
    if shape == ModelShape::Text {
        return;
    }
    if shape == ModelShape::Triangle {
        let points = [
            masonry::kurbo::Point::new(rect.center().x, rect.y0),
            masonry::kurbo::Point::new(rect.x1, rect.y1),
            masonry::kurbo::Point::new(rect.x0, rect.y1),
        ];
        canvas.shape(
            polygon(&points, true),
            Some(Tone::Panel(hue)),
            border,
        );
        return;
    }
    if shape == ModelShape::Ellipse {
        canvas.shape(
            masonry::kurbo::Ellipse::new(rect.center(), (rect.width() / 2.0, rect.height() / 2.0), 0.0),
            Some(Tone::Panel(hue)),
            border,
        );
        return;
    }
    let node = Node {
        rect,
        shape: node_shape(shape),
    };
    if let Some(outline) = node.outline() {
        canvas.shape(outline, Some(Tone::Panel(hue)), border);
    }
    if let (Some(details), Some(pen)) = (node.details(), border) {
        canvas.shape(details, None, Some(pen));
    }
}

fn node_shadow(canvas: &mut Canvas, rect: masonry::kurbo::Rect, radius: f64) {
    canvas.shadow(
        masonry::kurbo::RoundedRect::from_rect(rect, radius),
        masonry::kurbo::Vec2::new(0.0, style::AGENTFLOW_SHADOW_Y),
        theme::current().shadow_sm,
        style::AGENTFLOW_SHADOW_BLUR,
    );
}

fn outline_pen(hue: Hue, dashed: bool) -> Pen {
    if dashed {
        Pen::new(Tone::Ink(hue), style::BORDER).dashed()
    } else {
        Pen::border(Tone::Ink(hue))
    }
}

fn sheet_card(canvas: &mut Canvas, rect: masonry::kurbo::Rect, hue: Hue, dashed: bool) {
    let radius = style::radius(style::NOTE_RADIUS);
    node_shadow(canvas, rect, radius);
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(rect, radius),
        Some(Tone::Role(hue, Look::Sheet)),
        Some(outline_pen(hue, dashed)),
    );
}

fn paint_agentflow_node(canvas: &mut Canvas, placed: &PlacedNode, hue: Hue) {
    let rect = placed_rect(placed);
    let radius = style::radius(style::AGENTFLOW_NODE_RADIUS);
    node_shadow(canvas, rect, radius);
    let border = Some(Pen::border(Tone::Ink(hue)));
    let kind = placed.metadata.get("af_kind").map(String::as_str).unwrap_or("task");
    match kind {
        "collapsed" => {
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
                Some(Tone::Role(hue, Look::Group)),
                border,
            );
        }
        "refdoc" => {
            let fold = style::AGENTFLOW_DOC_FOLD
                .min(rect.width() * 0.22)
                .min(rect.height() * 0.28);
            let p = |x: f64, y: f64| masonry::kurbo::Point::new(x, y);
            let points = [
                p(rect.x0, rect.y0),
                p(rect.x1, rect.y0),
                p(rect.x1, rect.y1 - fold),
                p(rect.x1 - fold, rect.y1),
                p(rect.x0, rect.y1),
            ];
            canvas.shape(polygon(&points, true), Some(Tone::Panel(hue)), border);
            let detail = [
                p(rect.x1 - fold, rect.y1),
                p(rect.x1 - fold, rect.y1 - fold),
                p(rect.x1, rect.y1 - fold),
            ];
            canvas.shape(polygon(&detail, false), None, border);
        }
        _ => paint_node_shape(canvas, rect, placed.shape, hue, border),
    }
    canvas.label(
        Label::new(rect.center(), label_text(&placed.label), BODY, ink(hue)).bold(),
    );
}

fn agentflow_edge(
    canvas: &mut Canvas,
    edge: &milly_mermaid::layout::RoutedEdge,
    from_hue: Hue,
    to_hue: Option<Hue>,
) {
    if edge.points.len() < 2 {
        return;
    }
    let points = canvas_points(&edge.points);
    let (width, dashed) = if edge.end == End::Cross {
        (style::AGENTFLOW_FAILURE, false)
    } else if edge.style == EdgeStyle::Dotted {
        (style::AGENTFLOW_REFERENCE, true)
    } else {
        (style::AGENTFLOW_EDGE, false)
    };
    let mut pen = Pen::new(Tone::Ink(from_hue), width)
        .edge()
        .towards(to_hue)
        .softened();
    if dashed {
        pen = pen.dashed();
    }
    canvas.shape(connector_bezier(&edge.points), None, Some(pen));
    let last = edge.points.len() - 1;
    let end = points[last];
    match edge.end {
        End::Arrow => arrowhead(
            canvas,
            edge.points[last],
            edge.points[last - 1],
            from_hue,
            false,
        ),
        End::Triangle => arrowhead(
            canvas,
            edge.points[last],
            edge.points[last - 1],
            from_hue,
            true,
        ),
        End::Circle => canvas.shape(
            masonry::kurbo::Circle::new(end, style::MARKER_RADIUS),
            Some(Tone::Editor),
            Some(pen),
        ),
        End::Cross => {
            let mark = style::MARKER_RADIUS;
            let prev = edge.points[last - 1];
            let (dx, dy) = (end.x - prev.x, end.y - prev.y);
            let length = dx.hypot(dy).max(0.001);
            let gap = mark + style::BORDER * 2.0;
            let center = masonry::kurbo::Point::new(
                end.x - dx / length * gap,
                end.y - dy / length * gap,
            );
            let p = |x: f64, y: f64| masonry::kurbo::Point::new(x, y);
            let cross_pen = Pen::new(Tone::Ink(Hue::Danger), style::AGENTFLOW_EDGE)
                .edge()
                .softened();
            canvas.shape(
                masonry::kurbo::Line::new(
                    p(center.x - mark, center.y - mark),
                    p(center.x + mark, center.y + mark),
                ),
                None,
                Some(cross_pen),
            );
            canvas.shape(
                masonry::kurbo::Line::new(
                    p(center.x - mark, center.y + mark),
                    p(center.x + mark, center.y - mark),
                ),
                None,
                Some(cross_pen),
            );
        }
        End::Diamond => diamond_marker(canvas, edge.points[last], edge.points[last - 1], from_hue),
        End::None => {}
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        let text = single(label);
        canvas.chip(masonry::kurbo::Point::new(at.x, at.y), &text, from_hue);
    }
}

fn event_kind_hue(kind: EventFrameKind) -> Hue {
    match kind {
        EventFrameKind::Ui => Hue::Info,
        EventFrameKind::Processor => Hue::Idea,
        EventFrameKind::Command => Hue::Accent,
        EventFrameKind::ReadModel => Hue::Success,
        EventFrameKind::Event => Hue::Warning,
    }
}

fn paint_event_modeling(canvas: &mut Canvas, model: &EventModelLayout, source: &milly_mermaid::SourceMap) {
    let pad = style::BODY * 0.8;
    for lane in &model.lanes {
        let rect =
            masonry::kurbo::Rect::new(lane.x, lane.y, lane.x + lane.w, lane.y + lane.h);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::GROUP_RADIUS)),
            Some(Tone::SurfaceSubtle),
            Some(Pen::border(Tone::Border)),
        );
        let mut label = Label::new(
            masonry::kurbo::Point::new(lane.label_x, lane.label_y),
            label_text(&lane.label),
            BODY,
            TEXT,
        )
        .bold();
        if lane.label_rotated {
            label = label.rotated(-90.0);
        } else {
            label = label.start(0.0);
        }
        canvas.label(label);
    }
    for edge in &model.edges {
        if edge.points.len() < 2 {
            continue;
        }
        let from_hue = event_kind_hue(model.cards[edge.from_card].kind);
        let to_hue = event_kind_hue(model.cards[edge.to_card].kind);
        let pen = Pen::new(Tone::Ink(from_hue), LINK)
            .edge()
            .towards(Some(to_hue))
            .softened();
        canvas.shape(connector_bezier(&edge.points), None, Some(pen));
        let last = edge.points.len() - 1;
        arrowhead(canvas, edge.points[last], edge.points[last - 1], to_hue, false);
    }
    for card in &model.cards {
        let hue = event_kind_hue(card.kind);
        let rect =
            masonry::kurbo::Rect::new(card.x, card.y, card.x + card.w, card.y + card.h);
        if let Some(&line) = source.items.get(card.frame_index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
            );
        }
        sheet_card(canvas, rect, hue, card.reset);
        let caption = format!("{} · {}", card.number, card.kind.short_label());
        let caption_w = (super::canvas::width(&caption, SMALL) + size::GAP_MD * 2.0).min(card.w - card.pad);
        let badge = masonry::kurbo::Rect::new(
            card.x + card.pad,
            card.y + card.pad,
            card.x + card.pad + caption_w,
            card.y + card.pad + card.caption_h * 0.78,
        );
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(badge, style::radius(style::CHIP_RADIUS)),
            Some(Tone::Role(hue, Look::Chip)),
            None,
        );
        canvas.label(
            Label::new(badge.center(), caption, SMALL, ink(hue)).bold(),
        );
        let title_y = card.y + card.pad + card.caption_h + card.title_h / 2.0;
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(card.x + pad, title_y),
                label_text(&card.name),
                BODY,
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
        for (index, line) in card.data.iter().enumerate() {
            let y = card.y + card.pad + card.caption_h + card.title_h + (index as f64 + 0.5) * style::BODY * 1.35;
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(card.x + pad, y),
                    label_text(line),
                    SMALL,
                    SECONDARY,
                )
                .start(0.0),
            );
        }
    }
}

trait LaidLabelLine {
    fn text(&self) -> &str;
    fn x(&self) -> f64;
    fn y(&self) -> f64;
    fn size(&self) -> f64;
}

impl LaidLabelLine for milly_mermaid::layout::LaidTimelineText {
    fn text(&self) -> &str {
        &self.text
    }
    fn x(&self) -> f64 {
        self.x
    }
    fn y(&self) -> f64 {
        self.y
    }
    fn size(&self) -> f64 {
        self.size
    }
}

impl LaidLabelLine for milly_mermaid::layout::LaidQuadrantText {
    fn text(&self) -> &str {
        &self.text
    }
    fn x(&self) -> f64 {
        self.x
    }
    fn y(&self) -> f64 {
        self.y
    }
    fn size(&self) -> f64 {
        self.size
    }
}

fn paint_label_lines<T: LaidLabelLine>(canvas: &mut Canvas, lines: &[T], hue: Hue) {
    for line in lines {
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(line.x(), line.y()),
                line.text(),
                line.size(),
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
    }
}

fn quadrant_hue(index: usize) -> Hue {
    match index % 6 {
        0 => Hue::Accent,
        1 => Hue::Info,
        2 => Hue::Warning,
        3 => Hue::Success,
        4 => Hue::Idea,
        _ => Hue::Danger,
    }
}

fn paint_quadrant(canvas: &mut Canvas, quadrant: &QuadrantLayout, source: &milly_mermaid::SourceMap) {
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(
            masonry::kurbo::Rect::new(
                quadrant.plot_x,
                quadrant.plot_y,
                quadrant.plot_x + quadrant.plot_w,
                quadrant.plot_y + quadrant.plot_h,
            ),
            style::radius(size::RADIUS_XL),
        ),
        None,
        Some(Pen::border(Tone::Border)),
    );
    for cell in &quadrant.cells {
        let (hue, rect) = indexed_cell(cell.hue, cell.x, cell.y, cell.w, cell.h);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(
                rect,
                style::radius(style::QUADRANT_CELL_RADIUS),
            ),
            Some(Tone::Role(hue, Look::Cell)),
            Some(Pen::border(Tone::Ink(hue)).softened()),
        );
        paint_label_lines(canvas, &cell.label_lines, hue);
    }
    for (index, point) in quadrant.points.iter().enumerate() {
        let hue = quadrant_hue(point.hue);
        if let Some(&line) = source.items.get(index) {
            let rect = masonry::kurbo::Rect::from_center_size(
                masonry::kurbo::Point::new(point.x, point.y),
                (point.radius * 2.0, point.radius * 2.0),
            )
            .inflate(size::GAP_XS, size::GAP_XS);
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_FULL)),
            );
        }
        let stroke_hue = quadrant_hue(point.stroke_hue.unwrap_or(point.hue));
        let stroke_width = if point.stroke_width > 0.0 {
            point.stroke_width
        } else {
            style::edge_width(style::QUADRANT_POINT_STROKE)
        };
        if point.custom_fill {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(point.x, point.y),
                    point.radius,
                ),
                Some(Tone::Ink(hue)),
                (point.stroke_width > 0.0)
                    .then(|| Pen::new(Tone::Ink(stroke_hue), point.stroke_width)),
            );
        } else {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(point.x, point.y),
                    point.radius,
                ),
                Some(Tone::Editor),
                Some(Pen::new(Tone::Ink(stroke_hue), stroke_width)),
            );
        }
        for line in &point.label_lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    SECONDARY,
                )
                .medium()
                .start(0.0),
            );
        }
    }
    for item in quadrant.x_labels.iter().chain(quadrant.y_labels.iter()) {
        let text = Label::new(
            masonry::kurbo::Point::new(item.x, item.y),
            item.text.as_str(),
            item.size,
            SECONDARY,
        )
        .medium();
        canvas.label(if item.centered { text } else { text.start(0.0) });
    }
}

fn paint_packet(canvas: &mut Canvas, packet: &PacketLayout, source: &milly_mermaid::SourceMap) {
    for label in &packet.bit_labels {
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(label.x, label.y),
                label.text.as_str(),
                label.size,
                SECONDARY,
            )
            .mono(),
        );
    }
    for cell in &packet.cells {
        let hue = super::hue(cell.hue);
        let rect = masonry::kurbo::Rect::new(
            cell.x,
            cell.y,
            cell.x + cell.w,
            cell.y + cell.h,
        );
        let radius = style::radius(style::PACKET_CELL_RADIUS);
        if let Some(&line) = source.items.get(cell.field_index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
            );
        }
        node_shadow(canvas, rect, radius);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, radius),
            Some(Tone::Role(hue, Look::Solid)),
            None,
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(cell.name.x, cell.name.y),
                cell.name.text.as_str(),
                cell.name.size,
                ON_FILL,
            )
            .bold()
            .start(0.0),
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(cell.range.x, cell.range.y),
                cell.range.text.as_str(),
                cell.range.size,
                ON_FILL,
            )
            .mono()
            .start(0.0),
        );
    }
}

fn paint_timeline(canvas: &mut Canvas, timeline: &TimelineLayout, source: &milly_mermaid::SourceMap) {
    for segment in &timeline.axis {
        let from = super::hue(segment.from_tone);
        let to = super::hue(segment.to_tone);
        let pen = Pen::new(Tone::Ink(from), style::TIMELINE_AXIS)
            .edge()
            .towards((segment.from_tone != segment.to_tone).then_some(to));
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(segment.from.x, segment.from.y),
                masonry::kurbo::Point::new(segment.to.x, segment.to.y),
            ),
            None,
            Some(pen),
        );
    }
    for (index, chip) in timeline.sections.iter().enumerate() {
        let hue = super::hue(chip.tone);
        let rect = masonry::kurbo::Rect::new(
            chip.x,
            chip.y,
            chip.x + chip.w,
            chip.y + chip.h,
        );
        if let Some(&line) = source.sections.get(index) {
            canvas.source_box(
                line,
                SourceKind::Group,
                masonry::kurbo::RoundedRect::from_rect(
                    rect,
                    style::radius(style::TIMELINE_CHIP_RADIUS),
                ),
            );
        }
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::TIMELINE_CHIP_RADIUS)),
            Some(Tone::Role(hue, Look::Chip)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(chip.text_x, chip.text_y),
                chip.label.as_str(),
                chip.text_size,
                ink(hue),
            )
            .bold()
            .start(0.0),
        );
    }
    for card in &timeline.cards {
        let hue = super::hue(card.tone);
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(card.axis_point.x, card.axis_point.y),
                masonry::kurbo::Point::new(card.stem_end.x, card.stem_end.y),
            ),
            None,
            Some(
                Pen::new(Tone::Role(hue, Look::Faint), style::TIMELINE_STEM)
                    .edge()
                    .softened(),
            ),
        );
    }
    for (index, card) in timeline.cards.iter().enumerate() {
        let hue = super::hue(card.tone);
        let rect = box_rect(card.x, card.y, card.w, card.h);
        let radius = style::radius(style::TIMELINE_CARD_RADIUS);
        if let Some(&line) = source.items.get(index) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
            );
        }
        node_shadow(canvas, rect, radius);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, radius),
            Some(Tone::Role(hue, Look::Plate)),
            Some(Pen::border(Tone::Ink(hue))),
        );
        canvas.shape(
            masonry::kurbo::Circle::new(
                masonry::kurbo::Point::new(card.axis_point.x, card.axis_point.y),
                style::TIMELINE_DOT,
            ),
            Some(Tone::Role(hue, Look::Ring)),
            None,
        );
        paint_label_lines(canvas, &card.period_lines, hue);
        for line in &card.event_lines {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(line.x, line.y),
                    line.text.as_str(),
                    line.size,
                    TEXT,
                )
                .start(0.0),
            );
        }
    }
}

fn paint_data(canvas: &mut Canvas, data: &DataLayout, source: &milly_mermaid::SourceMap) {
    for link in &data.links {
        if link.points.len() < 2 {
            continue;
        }
        let from_hue = super::hue(data.cards[link.from_card].hue);
        let to_hue = super::hue(data.cards[link.to_card].hue);
        let pen = Pen::new(Tone::Ink(from_hue), LINK)
            .edge()
            .towards(Some(to_hue))
            .softened();
        canvas.shape(connector_bezier(&link.points), None, Some(pen));
        let last = link.points.len() - 1;
        arrowhead(canvas, link.points[last], link.points[last - 1], to_hue, false);
    }
    for card in &data.cards {
        let hue = super::hue(card.hue);
        let rect = masonry::kurbo::Rect::new(card.x, card.y, card.x + card.w, card.y + card.h);
        if let Some(&line) = source.nodes.get(&card.path) {
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
            );
        }
        sheet_card(canvas, rect, hue, false);
        let header = masonry::kurbo::Rect::new(
            card.x,
            card.y,
            card.x + card.w,
            card.y + card.header_h,
        );
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(header, style::radius(style::NOTE_RADIUS)),
            Some(Tone::Role(hue, Look::Head)),
            None,
        );
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(card.x + style::NODE_PAD_X * 0.75, card.y + card.header_h / 2.0),
                label_text(&card.title),
                BODY,
                ON_FILL,
            )
            .bold()
            .start(0.0),
        );
        for (index, row) in card.rows.iter().enumerate() {
            let mid = row.y + row.h / 2.0;
            if let Some(&line) = source.nodes.get(&row.path) {
                let row_rect = masonry::kurbo::Rect::new(
                    card.x + size::BORDER_1,
                    row.y,
                    card.x + card.w - size::BORDER_1,
                    row.y + row.h,
                );
                canvas.source_box(
                    line,
                    SourceKind::Node,
                    masonry::kurbo::RoundedRect::from_rect(
                        row_rect,
                        style::radius(size::RADIUS_SM),
                    ),
                );
            }
            if index > 0 {
                canvas.shape(
                    masonry::kurbo::Line::new(
                        masonry::kurbo::Point::new(card.x + 1.0, row.y),
                        masonry::kurbo::Point::new(card.x + card.w - 1.0, row.y),
                    ),
                    None,
                    Some(Pen::border(Tone::Grid)),
                );
            }
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(row.key_x, mid),
                    label_text(&row.key),
                    BODY,
                    ink(hue),
                )
                .medium()
                .start(0.0),
            );
            if !row.value.is_empty() {
                canvas.label(
                    Label::new(
                        masonry::kurbo::Point::new(row.value_x, mid),
                        label_text(&row.value),
                        BODY,
                        TEXT,
                    )
                    .start(0.0),
                );
            }
        }
    }
}

fn paint_railroad(canvas: &mut Canvas, railroad: &RailroadLayout, source: &milly_mermaid::SourceMap) {
    for (index, rule) in railroad.rules.iter().enumerate() {
        if let Some(&line) = source.items.get(index) {
            if rule.boxes.is_empty() {
                let rect = masonry::kurbo::Rect::new(
                    rule.name_at.x - size::GAP_XS,
                    rule.name_at.y - size::GAP_MD,
                    rule.name_at.x + size::SPACE_96,
                    rule.name_at.y + size::GAP_MD,
                );
                canvas.source_box(
                    line,
                    SourceKind::Node,
                    masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
                );
            }
        }
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(rule.name_at.x, rule.name_at.y),
                label_text(&rule.name),
                BODY,
                ACCENT,
            )
            .bold()
            .start(0.0),
        );
        for path in &rule.paths {
            if path.points.len() < 2 {
                continue;
            }
            let points = canvas_points(&path.points);
            let (pen, hue) = if path.arrow {
                (Pen::new(Tone::Ink(Hue::Accent), style::RAILROAD_LINE), Some(Hue::Accent))
            } else {
                (Pen::new(Tone::Edge, style::RAILROAD_LINE), None)
            };
            canvas.shape(polygon(&points, false), None, Some(pen.softened()));
            if let Some(hue) = hue {
                let last = path.points.len() - 1;
                arrowhead(canvas, path.points[last], path.points[last - 1], hue, false);
            }
        }
        for dot in &rule.dots {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(dot.x, dot.y),
                    dot.r,
                ),
                Some(Tone::Ink(Hue::Accent)),
                None,
            );
        }
        for entry in &rule.boxes {
            let hue = railroad_hue(entry.kind);
            let radius = match entry.kind {
                RailroadBoxKind::Terminal => style::radius(style::RAILROAD_TERMINAL_RADIUS),
                RailroadBoxKind::Nonterminal => style::radius(style::RAILROAD_NONTERMINAL_RADIUS),
                RailroadBoxKind::Special => style::radius(style::RAILROAD_TERMINAL_RADIUS),
            };
            let rect = masonry::kurbo::Rect::new(
                entry.x,
                entry.y,
                entry.x + entry.w,
                entry.y + entry.h,
            );
            if let Some(&line) = source.items.get(index) {
                canvas.source_box(
                    line,
                    SourceKind::Node,
                    masonry::kurbo::RoundedRect::from_rect(
                        rect.inflate(size::GAP_XS, size::GAP_XS),
                        radius,
                    ),
                );
            }
            let pen = outline_pen(hue, entry.kind == RailroadBoxKind::Special);
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, radius),
                Some(Tone::Role(hue, Look::Chip)),
                Some(pen),
            );
            canvas.label(
                Label::new(rect.center(), label_text(&entry.label), BODY, ink(hue)).medium(),
            );
        }
        for badge in &rule.badges {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(badge.x, badge.y),
                    label_text(&badge.text),
                    SMALL,
                    SECONDARY,
                )
                .bold(),
            );
        }
    }
}

fn paint_wardley(canvas: &mut Canvas, wardley: &WardleyLayout, source: &milly_mermaid::SourceMap) {
    let map_rect = masonry::kurbo::Rect::new(
        wardley.map_x,
        wardley.map_y,
        wardley.map_x + wardley.map_w,
        wardley.map_y + wardley.map_h,
    );
    canvas.shape(
        masonry::kurbo::RoundedRect::from_rect(map_rect, style::radius(size::RADIUS_XL)),
        Some(Tone::SurfaceSubtle),
        Some(Pen::border(Tone::Border)),
    );
    for step in 1..4 {
        let y = wardley.map_y + wardley.map_h * step as f64 / 4.0;
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(wardley.map_x, y),
                masonry::kurbo::Point::new(wardley.map_x + wardley.map_w, y),
            ),
            None,
            Some(Pen::border(Tone::Grid).dashed()),
        );
    }
    for stage in &wardley.stages {
        let x = wardley.map_x + stage.start * wardley.map_w;
        if stage.start > 0.0 {
            canvas.shape(
                masonry::kurbo::Line::new(
                    masonry::kurbo::Point::new(x, wardley.map_y),
                    masonry::kurbo::Point::new(x, wardley.map_y + wardley.map_h),
                ),
                None,
                Some(Pen::border(Tone::Grid).dashed()),
            );
        }
        let mid = wardley.map_x + (stage.start + stage.end) / 2.0 * wardley.map_w;
        canvas.label(
            Label::new(
                masonry::kurbo::Point::new(mid, wardley.map_y - style::BODY * 1.6),
                stage.label.as_str(),
                SMALL,
                SECONDARY,
            )
            .medium(),
        );
        if let Some(dual) = &stage.dual {
            canvas.label(Label::new(
                masonry::kurbo::Point::new(mid, wardley.map_y - style::BODY * 0.45),
                dual.as_str(),
                SMALL,
                SECONDARY,
            ));
        }
    }
    for (index, link) in wardley.links.iter().enumerate() {
        if link.points.len() < 2 {
            continue;
        }
        if let Some(&line) = source.edges.get(index) {
            canvas.source_line(line, SourceKind::Edge, &link.points);
        }
        let (points, hue, dashed, start, end) = match link.kind {
            WardleyLinkKind::Dependency => (canvas_points(&link.points), Hue::Accent, false, false, false),
            WardleyLinkKind::Dashed => (canvas_points(&link.points), Hue::Accent, true, false, false),
            WardleyLinkKind::Flow => (canvas_points(&link.points), Hue::Success, false, false, true),
            WardleyLinkKind::FlowReverse => (canvas_points(&link.points), Hue::Success, false, true, false),
            WardleyLinkKind::FlowBoth => (canvas_points(&link.points), Hue::Success, false, true, true),
        };
        let pen = Pen::new(Tone::Ink(hue), style::BORDER);
        let pen = if dashed { pen.dashed() } else { pen.softened() };
        canvas.shape(polygon(&points, false), None, Some(pen));
        let last = link.points.len() - 1;
        if end {
            arrowhead(canvas, link.points[last], link.points[last - 1], hue, false);
        }
        if start {
            arrowhead(canvas, link.points[0], link.points[1], hue, false);
        }
        if let (Some(label), Some(at)) = (&link.label, link.label_at) {
            canvas.label(Label::new(masonry::kurbo::Point::new(at.x, at.y - 8.0), label.as_str(), SMALL, SECONDARY).medium().backed());
        }
    }
    for pipeline in &wardley.pipelines {
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(pipeline.x1, pipeline.y),
                masonry::kurbo::Point::new(pipeline.x2, pipeline.y),
            ),
            None,
            Some(Pen::border(Tone::Grid).dashed()),
        );
        for item in &pipeline.items {
            canvas.shape(
                masonry::kurbo::Circle::new(masonry::kurbo::Point::new(item.x, item.y), 3.0),
                Some(Tone::Role(Hue::Accent, Look::Tip)),
                None,
            );
            canvas.label(Label::new(masonry::kurbo::Point::new(item.label_x, item.label_y), item.name.as_str(), SMALL, SECONDARY).start(0.0));
        }
    }
    for evolution in &wardley.evolutions {
        let pen = Pen::new(Tone::Ink(Hue::Danger), LINK).dashed();
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(evolution.points[0].x, evolution.points[0].y),
                masonry::kurbo::Point::new(evolution.points[1].x, evolution.points[1].y),
            ),
            None,
            Some(pen),
        );
        arrowhead(canvas, evolution.points[1], evolution.points[0], Hue::Danger, false);
    }
    for trend in &wardley.trends {
        let pen = Pen::new(Tone::Ink(Hue::Success), LINK).dashed();
        canvas.shape(
            masonry::kurbo::Line::new(
                masonry::kurbo::Point::new(trend.points[0].x, trend.points[0].y),
                masonry::kurbo::Point::new(trend.points[1].x, trend.points[1].y),
            ),
            None,
            Some(pen),
        );
        arrowhead(canvas, trend.points[1], trend.points[0], Hue::Success, false);
    }
    for note in &wardley.notes {
        let rect = masonry::kurbo::Rect::new(note.x, note.y, note.x + note.w, note.y + note.h);
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
            Some(Tone::Faint(Hue::Warning)),
            Some(Pen::border(Tone::Ink(Hue::Warning))),
        );
        canvas.label(Label::new(rect.center(), note.text.as_str(), SMALL, TEXT).medium());
    }
    for force in &wardley.forces {
        let hue = if force.accelerator { Hue::Success } else { Hue::Danger };
        let dir = if force.accelerator { 1.0 } else { -1.0 };
        let pen = Pen::new(Tone::Ink(hue), LINK).softened();
        for offset in [0.0, style::WARDLEY_FORCE_STEP] {
            let x = force.x + dir * offset;
            let points = vec![
                masonry::kurbo::Point::new(x - dir * style::WARDLEY_FORCE, force.y - style::WARDLEY_FORCE_LIFT),
                masonry::kurbo::Point::new(x, force.y),
                masonry::kurbo::Point::new(x - dir * style::WARDLEY_FORCE, force.y + style::WARDLEY_FORCE_LIFT),
            ];
            canvas.shape(polygon(&points, false), None, Some(pen));
        }
        canvas.label(Label::new(masonry::kurbo::Point::new(force.label_x, force.label_y), force.label.as_str(), SMALL, SECONDARY).start(0.0));
    }
    if let Some(annotation_box) = &wardley.annotation_box {
        let rect = masonry::kurbo::Rect::new(
            annotation_box.x,
            annotation_box.y,
            annotation_box.x + annotation_box.w,
            annotation_box.y + annotation_box.h,
        );
        canvas.shape(
            masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
            Some(Tone::SurfaceSubtle),
            Some(Pen::border(Tone::Border)),
        );
        for entry in &annotation_box.entries {
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(entry.x - 4.0, entry.y),
                    entry.number.to_string(),
                    SMALL,
                    ink(Hue::Accent),
                )
                .bold(),
            );
            canvas.label(Label::new(masonry::kurbo::Point::new(entry.x, entry.y), entry.text.as_str(), SMALL, TEXT).start(0.0));
        }
    }
    for marker in &wardley.annotations {
        canvas.shape(
            masonry::kurbo::Circle::new(
                masonry::kurbo::Point::new(marker.x, marker.y),
                style::WARDLEY_ANNOTATION,
            ),
            Some(Tone::Role(Hue::Accent, Look::Tip)),
            None,
        );
        canvas.label(Label::new(
            masonry::kurbo::Point::new(marker.x, marker.y),
            marker.number.to_string(),
            SMALL,
            ON_FILL,
        ).bold());
    }
    for node in &wardley.nodes {
        if let Some(&line) = source.nodes.get(&node.name) {
            let size = style::WARDLEY_MARKER + size::GAP_XS;
            let rect = masonry::kurbo::Rect::new(
                node.x - size,
                node.y - size,
                node.x + size,
                node.y + size,
            );
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_FULL)),
            );
        }
        let decorator = node
            .decorators
            .iter()
            .find(|name| matches!(name.as_str(), "build" | "buy" | "outsource" | "market"))
            .map(String::as_str);
        let inertia = node.decorators.iter().any(|name| name == "inertia");
        let size = style::WARDLEY_MARKER;
        let fill = Some(Tone::Role(Hue::Accent, Look::Tip));
        let at = |dx: f64, dy: f64| masonry::kurbo::Point::new(node.x + dx, node.y + dy);
        match decorator {
            Some("build") => {
                canvas.shape(polygon(&[at(0.0, -size), at(size, size), at(-size, size)], true), fill, None);
            }
            Some("buy") => {
                canvas.shape(
                    polygon(&[at(0.0, -size), at(size, 0.0), at(0.0, size), at(-size, 0.0)], true),
                    fill,
                    None,
                );
            }
            Some("outsource") => canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(node.x - size, node.y - size, node.x + size, node.y + size),
                    style::radius(size::RADIUS_SM),
                ),
                fill,
                None,
            ),
            _ => canvas.shape(
                masonry::kurbo::Circle::new(masonry::kurbo::Point::new(node.x, node.y), size),
                fill,
                None,
            ),
        }
        if node.kind == WardleyNodeKind::Anchor {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(node.x, node.y),
                    style::WARDLEY_INERTIA,
                ),
                None,
                Some(Pen::new(Tone::Ink(Hue::Accent), style::BORDER)),
            );
        }
        if inertia {
            canvas.shape(
                masonry::kurbo::Circle::new(
                    masonry::kurbo::Point::new(node.x, node.y),
                    size * 1.7,
                ),
                None,
                Some(Pen::new(Tone::Ink(Hue::Warning), style::BORDER).dashed()),
            );
        }
        let brush = if node.kind == WardleyNodeKind::Anchor { ink(Hue::Accent) } else { TEXT };
        let label = Label::new(
            masonry::kurbo::Point::new(node.label_x, node.label_y),
            node.name.as_str(),
            BODY,
            brush,
        )
        .start(0.0);
        canvas.label(if node.kind == WardleyNodeKind::Anchor { label.bold() } else { label });
    }
}

fn paint_venn(canvas: &mut Canvas, venn: &VennLayout, source: &milly_mermaid::SourceMap) {
    for circle in &venn.circles {
        let hue = super::hue(circle.hue);
        if let Some(&line) = source.nodes.get(&circle.id) {
            let rect = masonry::kurbo::Rect::from_center_size(
                masonry::kurbo::Point::new(circle.x, circle.y),
                (circle.r * 2.0, circle.r * 2.0),
            )
            .inflate(size::GAP_XS, size::GAP_XS);
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_FULL)),
            );
        }
        canvas.shape(
            masonry::kurbo::Circle::new(masonry::kurbo::Point::new(circle.x, circle.y), circle.r),
            Some(Tone::Faint(hue)),
            Some(Pen::new(Tone::Ink(hue), LINK)),
        );
    }
    for (index, item) in venn.items.iter().enumerate() {
        let hue = super::hue(item.hue);
        let label = Label::new(
            masonry::kurbo::Point::new(item.x, item.y),
            label_text(&item.label),
            BODY,
            match item.kind {
                VennItemKind::SetLabel | VennItemKind::UnionLabel => ink(hue),
                VennItemKind::SetText | VennItemKind::UnionText => TEXT,
            },
        );
        let label = match item.kind {
            VennItemKind::SetLabel | VennItemKind::UnionLabel => label.bold(),
            VennItemKind::SetText | VennItemKind::UnionText => label,
        };
        if let Some(&line) = source.items.get(index) {
            let rect = label.rect().inflate(size::GAP_XS, size::GAP_XS);
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
            );
        }
        canvas.label(label);
    }
}

fn paint_fishbone(canvas: &mut Canvas, fishbone: &FishboneLayout, source: &milly_mermaid::SourceMap) {
    for link in &fishbone.links {
        if link.points.len() < 2 {
            continue;
        }
        let points = canvas_points(&link.points);
        let pen = match link.branch {
            Some(branch) => Pen::new(Tone::Ink(super::hue(branch)), LINK),
            None => Pen::new(Tone::Border, LINK),
        };
        canvas.shape(polygon(&points, false), None, Some(pen.softened()));
    }
    for (index, item) in fishbone.items.iter().enumerate() {
        let line = source.items.get(index).copied();
        match item.kind {
            FishboneKind::Event => {
                let rect = masonry::kurbo::Rect::new(item.x, item.y, item.x + item.w, item.y + item.h);
                if let Some(line) = line {
                    canvas.source_box(
                        line,
                        SourceKind::Node,
                        masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NOTE_RADIUS)),
                    );
                }
                warning_box(canvas, rect, &item.label, true);
            }
            FishboneKind::Category => {
                let label = Label::new(
                    masonry::kurbo::Point::new(item.x, item.y),
                    label_text(&item.label),
                    BODY,
                    ink(super::hue(item.branch)),
                )
                .bold()
                .start(0.0);
                if let Some(line) = line {
                    let rect = label.rect().inflate(size::GAP_XS, size::GAP_XS);
                    canvas.source_box(
                        line,
                        SourceKind::Node,
                        masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
                    );
                }
                canvas.label(label);
            }
            FishboneKind::Cause => {
                let brush = if item.level > 2 { SECONDARY } else { TEXT };
                let label = Label::new(masonry::kurbo::Point::new(item.x, item.y), label_text(&item.label), BODY, brush).start(0.0);
                if let Some(line) = line {
                    let rect = label.rect().inflate(size::GAP_XS, size::GAP_XS);
                    canvas.source_box(
                        line,
                        SourceKind::Node,
                        masonry::kurbo::RoundedRect::from_rect(rect, style::radius(size::RADIUS_SM)),
                    );
                }
                canvas.label(label);
            }
        }
    }
}

fn paint_tree(canvas: &mut Canvas, tree: &TreeLayout, source: &milly_mermaid::SourceMap) {
    for link in &tree.links {
        if link.points.len() < 2 {
            continue;
        }
        let points = canvas_points(&link.points);
        canvas.shape(
            polygon(&points, false),
            None,
            Some(Pen::new(Tone::Border, tree.line_thickness).softened()),
        );
    }
    for (index, item) in tree.items.iter().enumerate() {
        let mid = item.y + item.h / 2.0;
        if let Some(&line) = source.items.get(index) {
            let rect = masonry::kurbo::Rect::new(
                item.x - size::GAP_LG,
                item.y,
                item.x + item.w + size::GAP_LG,
                item.y + item.h,
            );
            canvas.source_box(
                line,
                SourceKind::Node,
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::CHIP_RADIUS)),
            );
        }
        if item.highlight {
            let rect = masonry::kurbo::Rect::new(
                item.x - size::GAP_LG,
                item.y + style::BORDER,
                item.x + item.w + size::GAP_LG,
                item.y + item.h - style::BORDER,
            );
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::CHIP_RADIUS)),
                Some(Tone::Role(Hue::Warning, Look::Chip)),
                Some(Pen::border(Tone::Ink(Hue::Warning))),
            );
        }
        if let (Some(icon), Some(icon_x)) = (&item.icon, item.icon_x) {
            paint_tree_icon(canvas, icon_x, item.y + (item.h - item.icon_size) / 2.0, item.icon_size, icon);
        }
        let label = Label::new(masonry::kurbo::Point::new(item.label_x, mid), item.label.as_str(), BODY, if item.directory { ink(Hue::Accent) } else { TEXT }).start(0.0);
        canvas.label(if item.directory { label.bold() } else { label });
        if let (Some(description), Some(description_x)) = (&item.description, item.description_x) {
            canvas.label(Label::new(masonry::kurbo::Point::new(description_x, mid), description.as_str(), BODY, SECONDARY).start(0.0));
        }
    }
}

const VERTICAL_WIDTH: f64 = 480.0;

/// Rewrites horizontal flowchart directions to top-down on narrow screens.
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
    if changed {
        std::borrow::Cow::Owned(out)
    } else {
        std::borrow::Cow::Borrowed(source)
    }
}

fn vertical_line(line: &str) -> Option<String> {
    let indent = line.len() - line.trim_start().len();
    let rest = &line[indent..];
    let first_end = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let first = rest[..first_end].to_ascii_lowercase();
    if !matches!(
        first.as_str(),
        "flowchart" | "flowchart-elk" | "graph" | "direction"
    ) {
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

pub(super) fn render(source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    use std::sync::Once;
    static FONTS: Once = Once::new();
    FONTS.call_once(|| mermaid_rs_renderer::use_fonts(&crate::ui::theme::inter_upright()));
    let vertical = (!print && available < VERTICAL_WIDTH).then(|| vertical_source(source));
    let normalized = vertical.as_deref().unwrap_or(source);
    let (scene, source_map) = milly_mermaid::parse_with_source(normalized)?;
    let font_size = BODY.round() as u8;
    let mut measure = |text: &str, _size: f64| {
        let layout = make(&Spec::plain(text, Font::Ui(font_size), TEXT));
        (f64::from(layout.width()).max(1.0), f64::from(layout.height()).max(BODY * 1.4))
    };
    let density = style::density();
    let laid = layout::layout(
        &scene,
        &mut measure,
        Options {
            font_size: BODY,
            node_pad_x: style::NODE_PAD_X * density,
            node_pad_y: style::NODE_PAD_Y * density,
            min_node_width: style::MIN_NODE_WIDTH,
            node_gap: style::NODE_GAP * density,
            rank_gap: style::RANK_GAP * density,
            group_pad: style::GROUP_PAD * density,
            margin: style::DIAGRAM_MARGIN * density,
            tree_indent: style::TREE_INDENT * density,
            tree_row_pad_y: style::TREE_ROW_PAD_Y * density,
            tree_icon_size: style::TREE_ICON_SIZE,
            tree_icon_gap: style::TREE_ICON_GAP * density,
            ..Options::default()
        },
    );
    drop(measure);
    let mut canvas = Canvas::new(available - super::super::panel::PAD * 2.0);
    if let Some(model) = &laid.model {
        match model {
            FamilyLayout::Tree(tree) => paint_tree(&mut canvas, tree, &source_map),
            FamilyLayout::Fishbone(fishbone) => paint_fishbone(&mut canvas, fishbone, &source_map),
            FamilyLayout::Venn(venn) => paint_venn(&mut canvas, venn, &source_map),
            FamilyLayout::Wardley(wardley) => paint_wardley(&mut canvas, wardley, &source_map),
            FamilyLayout::Cynefin(cynefin) => paint_cynefin(&mut canvas, cynefin, &source_map),
            FamilyLayout::Railroad(railroad) => paint_railroad(&mut canvas, railroad, &source_map),
            FamilyLayout::Data(data) => paint_data(&mut canvas, data, &source_map),
            FamilyLayout::EventModeling(model) => paint_event_modeling(&mut canvas, model, &source_map),
            FamilyLayout::Timeline(timeline) => paint_timeline(&mut canvas, timeline, &source_map),
            FamilyLayout::Packet(packet) => paint_packet(&mut canvas, packet, &source_map),
            FamilyLayout::Quadrant(quadrant) => paint_quadrant(&mut canvas, quadrant, &source_map),
            FamilyLayout::Radar(radar) => paint_radar(&mut canvas, radar, &source_map),
            FamilyLayout::Treemap(treemap) => paint_treemap(&mut canvas, treemap, &source_map),
            FamilyLayout::Journey(journey) => paint_journey(&mut canvas, journey, &source_map),
            FamilyLayout::Pie(pie) => paint_pie(&mut canvas, pie, &source_map),
            FamilyLayout::Kanban(kanban) => paint_kanban(&mut canvas, kanban, &source_map),
            FamilyLayout::XYChart(chart) => paint_xychart(&mut canvas, chart, &source_map),
            FamilyLayout::Gantt(gantt) => paint_gantt(&mut canvas, gantt, &source_map),
            FamilyLayout::Sankey(sankey) => paint_sankey(&mut canvas, sankey, &source_map),
            FamilyLayout::GitGraph(git) => paint_gitgraph(&mut canvas, git, &source_map),
            FamilyLayout::Block(block) => paint_block(&mut canvas, block, &source_map),
            FamilyLayout::Architecture(architecture) => {
                paint_architecture(&mut canvas, architecture, &source_map)
            }
            FamilyLayout::Mindmap(mindmap) => paint_mindmap(&mut canvas, mindmap, &source_map),
            FamilyLayout::Sequence(sequence) => paint_sequence(&mut canvas, sequence, &source_map),
        }
        canvas.title(scene.title.as_deref(), Vec::new());
        let mut drawing = canvas.finish(available, print, make)?;
        if !drawing.source.is_empty() {
            drawing.source_lines = source.lines().map(|line| line.trim().to_owned()).collect();
        }
        return Some(drawing);
    }
    let lane_head = style::BODY + size::SIZE_10;
    let agentflow = scene.family == "agentflow";
    for (index, group) in laid.groups.iter().enumerate() {
        let rect = masonry::kurbo::Rect::new(group.x, group.y, group.x + group.w, group.y + group.h);
        let group_radius = if agentflow {
            style::radius(style::AGENTFLOW_CONTAINER_RADIUS)
        } else {
            style::radius(style::GROUP_RADIUS)
        };
        if let Some(&line) = source_map.groups.get(&group.id).and_then(|lines| lines.first()) {
            canvas.source_box(line, SourceKind::Group, masonry::kurbo::RoundedRect::from_rect(rect, group_radius));
        }
        if agentflow {
            canvas.shadow(
                masonry::kurbo::RoundedRect::from_rect(rect, group_radius),
                masonry::kurbo::Vec2::new(0.0, style::AGENTFLOW_SHADOW_Y),
                theme::current().shadow_sm,
                style::AGENTFLOW_SHADOW_BLUR,
            );
        }
        if group.lane {
            canvas.shape(
                masonry::kurbo::RoundedRect::from_rect(rect, group_radius),
                Some(Tone::SurfaceSubtle),
                Some(Pen::border(Tone::Border)),
            );
            canvas.shape(
                masonry::kurbo::Line::new(
                    masonry::kurbo::Point::new(group.x + style::BORDER, group.y + lane_head),
                    masonry::kurbo::Point::new(group.x + group.w - style::BORDER, group.y + lane_head),
                ),
                None,
                Some(Pen::border(Tone::Grid)),
            );
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(group.x + size::GAP_XL, group.y + lane_head / 2.0),
                    label_text(&group.label),
                    BODY,
                    TEXT,
                )
                .bold()
                .start(0.0),
            );
        } else {
            let group_hue = group
                .hue
                .map(quadrant_hue)
                .unwrap_or_else(|| super::hue(index));
            let stroke_hue = group.stroke_hue.map(quadrant_hue);
            let bound = masonry::kurbo::RoundedRect::from_rect(rect, group_radius);
            canvas.shape(
                bound,
                Some(Tone::Role(group_hue, Look::Bound)),
                None,
            );
            if let Some(stroke_hue) = stroke_hue {
                canvas.shape(bound, None, Some(Pen::border(Tone::Ink(stroke_hue))));
            }
            let label_y = if group.package {
                let head_h = style::BODY + size::SIZE_10;
                let tab_w = (super::canvas::width(&group.label, BODY) + size::GAP_LG * 2.0).min(group.w);
                let tab = masonry::kurbo::RoundedRect::from_rect(
                    masonry::kurbo::Rect::new(group.x, group.y, group.x + tab_w, group.y + head_h),
                    style::radius(size::RADIUS_SM),
                );
                canvas.shape(tab, Some(Tone::Role(group_hue, Look::Group)), None);
                canvas.shape(
                    tab,
                    None,
                    Some(Pen::border(Tone::Ink(stroke_hue.unwrap_or(group_hue)))),
                );
                group.y + head_h / 2.0
            } else {
                group.y + BODY
            };
            canvas.label(
                Label::new(
                    masonry::kurbo::Point::new(group.x + size::GAP_XL, label_y),
                    label_text(&group.label),
                    BODY,
                    ink(group_hue),
                )
                .bold()
                .start(0.0),
            );
        }
    }
    let usecase = scene.family == "usecase";
    let requirement = scene.family == "requirement";
    let c4 = scene.family == "c4";
    let class = scene.family == "class";
    let state = scene.family == "state";
    let er = scene.family == "er";
    let hues: Vec<Hue> = laid
        .nodes
        .iter()
        .map(|node| {
            if let Some(hue) = node
                .metadata
                .get("style_hue")
                .and_then(|hue| hue.parse::<usize>().ok())
            {
                quadrant_hue(hue)
            } else if usecase {
                usecase_hue(node)
            } else if requirement {
                requirement_node_hue(node)
            } else if er {
                node.metadata
                    .get("er_hue")
                    .and_then(|hue| hue.parse::<usize>().ok())
                    .map_or_else(|| shape_hue(node.shape), quadrant_hue)
            } else if state {
                node.metadata
                    .get("st_hue")
                    .and_then(|hue| hue.parse::<usize>().ok())
                    .map_or_else(|| shape_hue(node.shape), quadrant_hue)
            } else if class {
                node.metadata
                    .get("cls_hue")
                    .and_then(|hue| hue.parse::<usize>().ok())
                    .map_or_else(|| shape_hue(node.shape), quadrant_hue)
            } else if c4 {
                node.metadata
                    .get("c4_hue")
                    .and_then(|hue| hue.parse::<usize>().ok())
                    .map_or_else(|| shape_hue(node.shape), quadrant_hue)
            } else if agentflow {
                agentflow_hue(node)
            } else {
                shape_hue(node.shape)
            }
        })
        .collect();
    let mut hue_of: HashMap<&str, Hue> = laid.nodes.iter().zip(&hues).map(|(node, &hue)| (node.id.as_str(), hue)).collect();
    if agentflow {
        for (index, group) in laid.groups.iter().enumerate() {
            hue_of.entry(group.id.as_str()).or_insert_with(|| super::hue(index));
        }
    }
    for (index, routed) in laid.edges.iter().enumerate() {
        if let Some(&line) = source_map.edges.get(index)
            && routed.style != EdgeStyle::Invisible
        {
            canvas.source_line(line, SourceKind::Edge, &routed.points);
        }
        let from_hue = hue_of.get(routed.from.as_str()).copied().unwrap_or(Hue::Accent);
        let to_hue = hue_of.get(routed.to.as_str()).copied();
        if agentflow {
            agentflow_edge(&mut canvas, routed, from_hue, to_hue);
        } else {
            edge(&mut canvas, routed, from_hue, to_hue);
        }
    }
    for (index, placed) in laid.nodes.iter().enumerate() {
        let hue = hues[index];
        let rect = masonry::kurbo::Rect::new(placed.x, placed.y, placed.x + placed.w, placed.y + placed.h).inflate(size::GAP_XS, size::GAP_XS);
        let shape = masonry::kurbo::RoundedRect::from_rect(rect, style::radius(style::NODE_RADIUS));
        let lines = source_map
            .nodes
            .get(&placed.id)
            .copied()
            .into_iter()
            .chain(source_map.extra_nodes.get(&placed.id).into_iter().flatten().copied());
        for line in lines {
            canvas.source_box(line, SourceKind::Node, shape);
        }
        if usecase {
            paint_usecase_node(&mut canvas, placed, hue);
            continue;
        }
        if requirement {
            paint_requirement_node(&mut canvas, placed, hue);
            continue;
        }
        if c4 {
            paint_c4_node(&mut canvas, placed, hue);
            continue;
        }
        if class {
            paint_class_node(&mut canvas, placed, hue);
            continue;
        }
        if state {
            paint_state_node(&mut canvas, placed, hue);
            continue;
        }
        if er {
            paint_er_node(&mut canvas, placed, hue);
            continue;
        }
        if agentflow {
            paint_agentflow_node(&mut canvas, placed, hue);
            continue;
        }
        let rect = masonry::kurbo::Rect::new(placed.x, placed.y, placed.x + placed.w, placed.y + placed.h);
        let stroke_hue = placed
            .metadata
            .get("style_stroke_hue")
            .and_then(|hue| hue.parse::<usize>().ok())
            .map_or(hue, quadrant_hue);
        let border = Some(Pen::border(Tone::Ink(stroke_hue)));
        paint_node_shape(&mut canvas, rect, placed.shape, hue, border);
        canvas.label(Label::new(rect.center(), label_text(&placed.label), BODY, ink(hue)).bold());
    }
    canvas.title(scene.title.as_deref(), Vec::new());
    let mut drawing = canvas.finish(available, print, make)?;
    if !drawing.source.is_empty() {
        drawing.source_lines = source.lines().map(|line| line.trim().to_owned()).collect();
    }
    Some(drawing)
}

fn label_text(text: &str) -> String {
    text.replace('\n', " ")
}

//! Minimal SVG renderer for the neutral Next layout.
//! Export adapters supply colors; the editor uses the same layout/scene.

use std::collections::HashMap;
use std::fmt::Write as _;

use crate::layout::{
    ArchitectureLayout, BlockLayout, CynefinLayout, DataLayout, EventModelLayout, FamilyLayout,
    FishboneKind, FishboneLayout, GanttLayout, GitGraphLayout, JourneyLayout, KanbanLayout,
    LaidGroup, Layout, MindmapLayout, PacketLayout, PieLayout, PlacedNode, Point, QuadrantLayout,
    RadarLayout, RailroadBoxKind, RailroadLayout, RoutedEdge, SankeyLayout, SequenceLayout,
    TimelineLayout, TreeLayout, TreemapLayout, VennItemKind, VennLayout, WardleyLayout, XYAnchor,
    XYChartLayout,
};
use crate::{
    Appearance, CynefinDomain, End, EventFrameKind, IconGlyph, PathOp, Scene, Shape,
    WardleyLinkKind, WardleyNodeKind,
};

#[derive(Debug, Clone)]
pub struct SvgTheme {
    pub background: String,
    pub surface: String,
    pub surface_alt: String,
    pub border: String,
    pub text: String,
    pub muted: String,
    pub accent: String,
    pub edge: String,
    pub idea: String,
    pub info: String,
    pub success: String,
    pub warning: String,
    pub danger: String,
    pub font_family: String,
    pub font_size: f64,
    pub on_fill: String,
    pub appearance: Appearance,
}

impl Default for SvgTheme {
    fn default() -> Self {
        Self {
            background: "#ffffff".into(),
            surface: "#f1f5f9".into(),
            surface_alt: "#e0f2fe".into(),
            border: "#94a3b8".into(),
            text: "#0f172a".into(),
            muted: "#64748b".into(),
            accent: "#2563eb".into(),
            edge: "#64748b".into(),
            idea: "#7c3aed".into(),
            info: "#0891b2".into(),
            success: "#16a34a".into(),
            warning: "#d97706".into(),
            danger: "#dc2626".into(),
            font_family: "Inter, system-ui, sans-serif".into(),
            font_size: 14.0,
            on_fill: "#ffffff".into(),
            appearance: Appearance::default(),
        }
    }
}

pub fn to_svg(scene: &Scene, layout: &Layout, theme: &SvgTheme) -> String {
    let title_h = if scene.title.is_some() {
        theme.font_size + 18.0
    } else {
        0.0
    };
    let (w, h) = (layout.width.max(1.0), (layout.height + title_h).max(1.0));
    let mut out = String::new();
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w:.1} {h:.1}\" width=\"{w:.0}\" height=\"{h:.0}\" role=\"img\">"
    );
    let _ = writeln!(
        out,
        "<style>text{{font-family:{};font-size:{}px;}}</style>",
        escape(&theme.font_family),
        theme.font_size
    );
    let _ = writeln!(
        out,
        "<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{}\"/></marker><marker id=\"triangle\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"8\" markerHeight=\"8\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/></marker><filter id=\"mm-shadow\" x=\"-20%\" y=\"-20%\" width=\"140%\" height=\"140%\"><feDropShadow dx=\"0\" dy=\"2\" stdDeviation=\"3\" flood-color=\"{}\" flood-opacity=\"0.35\"/></filter></defs>",
        escape(&theme.edge),
        escape(&theme.background),
        escape(&theme.edge),
        escape(&theme.edge)
    );
    let _ = writeln!(
        out,
        "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>",
        escape(&theme.background)
    );
    if let Some(title) = &scene.title {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
            w / 2.0,
            theme.font_size + 8.0,
            escape(&theme.text),
            escape(title)
        );
    }
    let _ = writeln!(out, "<g transform=\"translate(0 {title_h:.1})\">");
    if let Some(model) = &layout.model {
        match model {
            FamilyLayout::EventModeling(model) => event_modeling_svg(model, theme, &mut out),
            FamilyLayout::Data(data) => data_svg(data, theme, &mut out),
            FamilyLayout::Railroad(railroad) => railroad_svg(railroad, theme, &mut out),
            FamilyLayout::Cynefin(cynefin) => cynefin_svg(cynefin, theme, &mut out),
            FamilyLayout::Wardley(wardley) => wardley_svg(wardley, theme, &mut out),
            FamilyLayout::Venn(venn) => venn_svg(venn, theme, &mut out),
            FamilyLayout::Fishbone(fishbone) => fishbone_svg(fishbone, theme, &mut out),
            FamilyLayout::Tree(tree) => tree_svg(tree, theme, &mut out),
            FamilyLayout::Timeline(timeline) => timeline_svg(timeline, theme, &mut out),
            FamilyLayout::Packet(packet) => packet_svg(packet, theme, &mut out),
            FamilyLayout::Quadrant(quadrant) => quadrant_svg(quadrant, theme, &mut out),
            FamilyLayout::Radar(radar) => radar_svg(radar, theme, &mut out),
            FamilyLayout::Treemap(treemap) => treemap_svg(treemap, theme, &mut out),
            FamilyLayout::Journey(journey) => journey_svg(journey, theme, &mut out),
            FamilyLayout::Pie(pie) => pie_svg(pie, theme, &mut out),
            FamilyLayout::Kanban(kanban) => kanban_svg(kanban, theme, &mut out),
            FamilyLayout::XYChart(chart) => xychart_svg(chart, theme, &mut out),
            FamilyLayout::Gantt(gantt) => gantt_svg(gantt, theme, &mut out),
            FamilyLayout::Sankey(sankey) => sankey_svg(sankey, theme, &mut out),
            FamilyLayout::GitGraph(git) => gitgraph_svg(git, theme, &mut out),
            FamilyLayout::Block(block) => block_svg(block, theme, &mut out),
            FamilyLayout::Architecture(architecture) => {
                architecture_svg(architecture, theme, &mut out)
            }
            FamilyLayout::Mindmap(mindmap) => mindmap_svg(mindmap, theme, &mut out),
            FamilyLayout::Sequence(sequence) => sequence_svg(sequence, theme, &mut out),
        }
    } else {
        let agentflow = scene.family == "agentflow";
        let mut edge_colors: HashMap<&str, &str> = HashMap::new();
        for node in &layout.nodes {
            edge_colors.insert(node.id.as_str(), svg_node_color(node, theme));
        }
        let palette = [
            &theme.accent,
            &theme.info,
            &theme.warning,
            &theme.success,
            &theme.idea,
        ];
        for (index, group) in layout.groups.iter().enumerate() {
            edge_colors
                .entry(group.id.as_str())
                .or_insert(palette[index % palette.len()]);
        }
        for group in &layout.groups {
            group_svg(group, theme, &mut out, agentflow);
        }
        for node in &layout.nodes {
            if agentflow {
                agentflow_node_svg(node, theme, &mut out);
            } else {
                node_svg(node, theme, &mut out);
            }
        }
        for (index, edge) in layout.edges.iter().enumerate() {
            let from = edge_colors
                .get(edge.from.as_str())
                .copied()
                .unwrap_or(&theme.accent);
            let to = edge_colors.get(edge.to.as_str()).copied().unwrap_or(from);
            if agentflow {
                agentflow_edge_svg(edge, theme, &mut out, from, to, index);
            } else {
                edge_svg(edge, theme, &mut out, from, to, index);
            }
        }
    }
    let _ = writeln!(out, "</g></svg>");
    out
}

// Mirror the shared Next Mermaid style tokens (native `mermaid/style.rs` and
// `ui::tokens`) for the pure SVG/export renderer.
const CYNEFIN_TITLE: f64 = 0.9;
const CYNEFIN_CENTER_TITLE: f64 = 1.1;
const CYNEFIN_DESCRIPTION: f64 = 2.15;
const CYNEFIN_PRACTICE: f64 = 3.35;
const CYNEFIN_BOUNDARY: f64 = 2.5;
const CYNEFIN_TRANSITION: f64 = 1.5;
const CYNEFIN_RADIUS: f64 = 16.0;
const CYNEFIN_CHIP_RADIUS: f64 = 6.0;
const CYNEFIN_BORDER: f64 = 1.0;
const CYNEFIN_TINT: f64 = 0.16;
const CYNEFIN_BORDER_OPACITY: f64 = 0.65;

fn cynefin_domain_color(domain: CynefinDomain, theme: &SvgTheme) -> &str {
    match domain {
        CynefinDomain::Complex => &theme.idea,
        CynefinDomain::Complicated => &theme.accent,
        CynefinDomain::Clear => &theme.success,
        CynefinDomain::Chaotic => &theme.danger,
        CynefinDomain::Confusion => &theme.warning,
    }
}

fn cynefin_svg(cynefin: &CynefinLayout, theme: &SvgTheme, out: &mut String) {
    for domain in cynefin.domains.iter().filter(|domain| !domain.ellipse) {
        let color = cynefin_domain_color(domain.domain, theme);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{}\" fill=\"{}\"/>",
            domain.x,
            domain.y,
            domain.w,
            domain.h,
            CYNEFIN_RADIUS,
            escape(&theme.surface)
        );
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{}\" fill=\"{}\" fill-opacity=\"{CYNEFIN_TINT:.2}\" stroke=\"{}\" stroke-opacity=\"{CYNEFIN_BORDER_OPACITY:.2}\" stroke-width=\"{CYNEFIN_BORDER}\"/>",
            domain.x,
            domain.y,
            domain.w,
            domain.h,
            CYNEFIN_RADIUS,
            escape(color),
            escape(color)
        );
        let label_x = domain.x + cynefin.inner_pad;
        let top = domain.y + cynefin.inner_pad;
        let _ = writeln!(
            out,
            "<text x=\"{label_x:.1}\" y=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            top + theme.font_size * CYNEFIN_TITLE,
            escape(&theme.text),
            escape(domain.domain.label())
        );
        if cynefin.show_descriptions {
            let _ = writeln!(
                out,
                "<text x=\"{label_x:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                top + theme.font_size * CYNEFIN_DESCRIPTION,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.muted),
                escape(domain.domain.description())
            );
            let _ = writeln!(
                out,
                "<text x=\"{label_x:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                top + theme.font_size * CYNEFIN_PRACTICE,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.muted),
                escape(domain.domain.practice())
            );
        }
    }
    for boundary in &cynefin.boundaries {
        if boundary.points.len() < 2 {
            continue;
        }
        let points = boundary
            .points
            .iter()
            .map(|point| format!("{:.1},{:.1}", point.x, point.y))
            .collect::<Vec<_>>()
            .join(" ");
        let stroke = if boundary.cliff {
            &theme.danger
        } else {
            &theme.muted
        };
        let _ = writeln!(
            out,
            "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{CYNEFIN_BOUNDARY}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
            escape(stroke)
        );
    }
    for confusion in cynefin.domains.iter().filter(|domain| domain.ellipse) {
        let cx = confusion.x + confusion.w / 2.0;
        let cy = confusion.y + confusion.h / 2.0;
        let rx = confusion.w / 2.0;
        let ry = confusion.h / 2.0;
        let color = cynefin_domain_color(CynefinDomain::Confusion, theme);
        let _ = writeln!(
            out,
            "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"{}\"/>",
            escape(&theme.surface)
        );
        let _ = writeln!(
            out,
            "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"{}\" fill-opacity=\"{CYNEFIN_TINT:.2}\" stroke=\"{}\" stroke-width=\"{CYNEFIN_BOUNDARY}\"/>",
            escape(color),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-weight=\"700\" fill=\"{}\">{}</text>",
            confusion.y + theme.font_size * CYNEFIN_CENTER_TITLE,
            escape(&theme.text),
            escape(CynefinDomain::Confusion.label())
        );
    }
    for transition in &cynefin.transitions {
        if transition.points.len() < 2 {
            continue;
        }
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{CYNEFIN_TRANSITION}\" marker-end=\"url(#arrow)\"/>",
            transition.points[0].x,
            transition.points[0].y,
            transition.points[1].x,
            transition.points[1].y,
            escape(&theme.accent)
        );
        if let (Some(label), Some(at)) = (&transition.label, transition.label_at) {
            let font = (theme.font_size - 1.0).max(8.0);
            let chip_w = (label.chars().count() as f64 * font * 0.62 + theme.font_size * 1.4)
                .max(theme.font_size * 2.2);
            let chip_h = theme.font_size * 1.6;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{chip_w:.1}\" height=\"{chip_h:.1}\" rx=\"{CYNEFIN_CHIP_RADIUS}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"{CYNEFIN_BORDER}\"/>",
                at.x - chip_w / 2.0,
                at.y - chip_h / 2.0,
                escape(&theme.surface),
                escape(&theme.accent)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{font:.1}\" fill=\"{}\">{}</text>",
                at.x,
                at.y,
                escape(&theme.text),
                escape(label)
            );
        }
    }
    for item in &cynefin.items {
        let color = cynefin_domain_color(item.domain, theme);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"{CYNEFIN_BORDER_OPACITY:.2}\" stroke-width=\"{CYNEFIN_BORDER}\"/>",
            item.x,
            item.y,
            item.w,
            item.h,
            CYNEFIN_CHIP_RADIUS,
            escape(&theme.surface),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            item.x + item.w / 2.0,
            item.y + item.h / 2.0,
            (theme.font_size - 1.0).max(8.0),
            escape(&theme.text),
            escape(&item.label)
        );
    }
}

const RAILROAD_TERMINAL_RADIUS: f64 = 6.0;
const RAILROAD_NONTERMINAL_RADIUS: f64 = 4.0;
const RAILROAD_LINE: f64 = 1.5;

fn railroad_box_color(kind: RailroadBoxKind, theme: &SvgTheme) -> &str {
    match kind {
        RailroadBoxKind::Terminal => &theme.accent,
        RailroadBoxKind::Nonterminal => &theme.idea,
        RailroadBoxKind::Special => &theme.warning,
    }
}

fn railroad_svg(railroad: &RailroadLayout, theme: &SvgTheme, out: &mut String) {
    for rule in &railroad.rules {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            rule.name_at.x,
            rule.name_at.y,
            escape(&theme.accent),
            escape(&rule.name)
        );
        for path in &rule.paths {
            if path.points.len() < 2 {
                continue;
            }
            let points = path
                .points
                .iter()
                .map(|point| format!("{:.1},{:.1}", point.x, point.y))
                .collect::<Vec<_>>()
                .join(" ");
            let marker = if path.arrow {
                " marker-end=\"url(#arrow)\""
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{RAILROAD_LINE}\"{marker} stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
                escape(&theme.edge)
            );
        }
        for dot in &rule.dots {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                dot.x,
                dot.y,
                dot.r,
                escape(&theme.accent)
            );
        }
        for entry in &rule.boxes {
            let color = railroad_box_color(entry.kind, theme);
            let radius = match entry.kind {
                RailroadBoxKind::Terminal => RAILROAD_TERMINAL_RADIUS,
                RailroadBoxKind::Nonterminal => RAILROAD_NONTERMINAL_RADIUS,
                RailroadBoxKind::Special => RAILROAD_TERMINAL_RADIUS,
            };
            let dash = if entry.kind == RailroadBoxKind::Special {
                " stroke-dasharray=\"4 3\""
            } else {
                ""
            };
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius}\" fill=\"{}\" stroke=\"none\"/>",
                entry.x,
                entry.y,
                entry.w,
                entry.h,
                escape(&theme.surface)
            );
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.75\" stroke-width=\"1\"{dash}/>",
                entry.x,
                entry.y,
                entry.w,
                entry.h,
                escape(color),
                escape(color)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                entry.x + entry.w / 2.0,
                entry.y + entry.h / 2.0,
                (theme.font_size - 1.0).max(8.0),
                escape(&theme.text),
                escape(&entry.label)
            );
        }
        for badge in &rule.badges {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                badge.x,
                badge.y,
                (theme.font_size - 3.0).max(8.0),
                escape(&theme.muted),
                escape(&badge.text)
            );
        }
    }
}

fn wardley_svg(wardley: &WardleyLayout, theme: &SvgTheme, out: &mut String) {
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"8\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        wardley.map_x,
        wardley.map_y,
        wardley.map_w,
        wardley.map_h,
        escape(&theme.surface),
        escape(&theme.border)
    );
    for step in 1..4 {
        let y = wardley.map_y + wardley.map_h * step as f64 / 4.0;
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{y:.1}\" x2=\"{:.1}\" y2=\"{y:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"3 4\"/>",
            wardley.map_x,
            wardley.map_x + wardley.map_w,
            escape(&theme.border)
        );
    }
    for stage in &wardley.stages {
        let x = wardley.map_x + stage.start * wardley.map_w;
        if stage.start > 0.0 {
            let _ = writeln!(
                out,
                "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"3 4\"/>",
                wardley.map_y,
                wardley.map_y + wardley.map_h,
                escape(&theme.border)
            );
        }
        let mid = wardley.map_x + (stage.start + stage.end) / 2.0 * wardley.map_w;
        let _ = writeln!(
            out,
            "<text x=\"{mid:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-weight=\"600\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            wardley.map_y - theme.font_size * 1.6,
            (theme.font_size - 2.0).max(8.0),
            escape(&theme.muted),
            escape(&stage.label)
        );
        if let Some(dual) = &stage.dual {
            let _ = writeln!(
                out,
                "<text x=\"{mid:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                wardley.map_y - theme.font_size * 0.45,
                (theme.font_size - 3.0).max(8.0),
                escape(&theme.muted),
                escape(dual)
            );
        }
    }
    for link in &wardley.links {
        if link.points.len() < 2 {
            continue;
        }
        let points = link
            .points
            .iter()
            .map(|point| format!("{:.1},{:.1}", point.x, point.y))
            .collect::<Vec<_>>()
            .join(" ");
        let (stroke, dash, start, end) = match link.kind {
            WardleyLinkKind::Dependency => (&theme.muted, "", "", ""),
            WardleyLinkKind::Dashed => (&theme.muted, " stroke-dasharray=\"4 4\"", "", ""),
            WardleyLinkKind::Flow => (&theme.accent, "", "", " marker-end=\"url(#arrow)\""),
            WardleyLinkKind::FlowReverse => {
                (&theme.accent, "", " marker-start=\"url(#arrow)\"", "")
            }
            WardleyLinkKind::FlowBoth => (
                &theme.accent,
                "",
                " marker-start=\"url(#arrow)\"",
                " marker-end=\"url(#arrow)\"",
            ),
        };
        let _ = writeln!(
            out,
            "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\"{dash}{start}{end}/>",
            escape(stroke)
        );
        if let (Some(label), Some(at)) = (&link.label, link.label_at) {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                at.x,
                at.y - 4.0,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.muted),
                escape(label)
            );
        }
    }
    for pipeline in &wardley.pipelines {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"3 3\"/>",
            pipeline.x1,
            pipeline.y,
            pipeline.x2,
            pipeline.y,
            escape(&theme.border)
        );
        for item in &pipeline.items {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"3\" fill=\"{}\"/>",
                item.x,
                item.y,
                escape(&theme.accent)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                item.label_x,
                item.label_y,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.muted),
                escape(&item.name)
            );
        }
    }
    for evolution in &wardley.evolutions {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.5\" stroke-dasharray=\"4 3\" marker-end=\"url(#arrow)\"/>",
            evolution.points[0].x,
            evolution.points[0].y,
            evolution.points[1].x,
            evolution.points[1].y,
            escape(&theme.accent)
        );
    }
    for trend in &wardley.trends {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" data-role=\"trend\" stroke=\"{}\" stroke-width=\"1.5\" stroke-dasharray=\"2 3\" marker-end=\"url(#arrow)\"/>",
            trend.points[0].x,
            trend.points[0].y,
            trend.points[1].x,
            trend.points[1].y,
            escape(&theme.success)
        );
    }
    for note in &wardley.notes {
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            note.x,
            note.y,
            note.w,
            note.h,
            escape(&theme.surface_alt),
            escape(&theme.border)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            note.x + note.w / 2.0,
            note.y + note.h / 2.0,
            (theme.font_size - 1.0).max(8.0),
            escape(&theme.text),
            escape(&note.text)
        );
    }
    for force in &wardley.forces {
        let dir = if force.accelerator { 1.0 } else { -1.0 };
        let stroke = escape(if force.accelerator {
            &theme.accent
        } else {
            &theme.muted
        });
        for offset in [0.0, 5.0] {
            let x = force.x + dir * offset;
            let _ = writeln!(
                out,
                "<polyline points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"2\"/>",
                x - dir * 4.0,
                force.y - 5.0,
                x,
                force.y,
                x - dir * 4.0,
                force.y + 5.0
            );
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            force.label_x,
            force.label_y,
            (theme.font_size - 2.0).max(8.0),
            escape(&theme.muted),
            escape(&force.label)
        );
    }
    if let Some(annotation_box) = &wardley.annotation_box {
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            annotation_box.x,
            annotation_box.y,
            annotation_box.w,
            annotation_box.h,
            escape(&theme.surface_alt),
            escape(&theme.border)
        );
        for entry in &annotation_box.entries {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"700\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                entry.x - 4.0,
                entry.y,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.accent),
                entry.number
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                entry.x,
                entry.y,
                (theme.font_size - 2.0).max(8.0),
                escape(&theme.text),
                escape(&entry.text)
            );
        }
    }
    for marker in &wardley.annotations {
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"7\" fill=\"{}\"/>",
            marker.x,
            marker.y,
            escape(&theme.accent)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-weight=\"700\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            marker.x,
            marker.y,
            (theme.font_size - 3.0).max(8.0),
            escape(&theme.background),
            marker.number
        );
    }
    for node in &wardley.nodes {
        let (fill, stroke, weight) = match node.kind {
            WardleyNodeKind::Anchor => (&theme.accent, &theme.accent, "700"),
            WardleyNodeKind::Component => (&theme.accent, &theme.accent, "400"),
        };
        let decorator = node
            .decorators
            .iter()
            .find(|name| matches!(name.as_str(), "build" | "buy" | "outsource" | "market"))
            .map(String::as_str);
        let inertia = node.decorators.iter().any(|name| name == "inertia");
        let size = 6.0;
        match decorator {
            Some("build") => {
                let points = [
                    (node.x, node.y - size),
                    (node.x + size, node.y + size),
                    (node.x - size, node.y + size),
                ];
                polygon(out, &points, fill, stroke);
            }
            Some("buy") => {
                let points = [
                    (node.x, node.y - size),
                    (node.x + size, node.y),
                    (node.x, node.y + size),
                    (node.x - size, node.y),
                ];
                polygon(out, &points, fill, stroke);
            }
            Some("outsource") => {
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    node.x - size,
                    node.y - size,
                    size * 2.0,
                    size * 2.0,
                    escape(fill),
                    escape(stroke)
                );
            }
            _ => {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{size:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    node.x,
                    node.y,
                    escape(fill),
                    escape(stroke)
                );
            }
        }
        if node.kind == WardleyNodeKind::Anchor {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\"/>",
                node.x,
                node.y,
                size * 1.8,
                escape(&theme.accent)
            );
        }
        if inertia {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\" stroke-dasharray=\"2 2\"/>",
                node.x,
                node.y,
                size * 1.7,
                escape(&theme.muted)
            );
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            node.label_x,
            node.label_y,
            escape(if node.kind == WardleyNodeKind::Anchor {
                &theme.accent
            } else {
                &theme.text
            }),
            escape(&node.name)
        );
    }
}

fn venn_svg(venn: &VennLayout, theme: &SvgTheme, out: &mut String) {
    for circle in &venn.circles {
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.35\" stroke=\"{}\" stroke-width=\"1.5\"/>",
            circle.x,
            circle.y,
            circle.r,
            escape(&theme.surface_alt),
            escape(&theme.accent)
        );
    }
    for item in &venn.items {
        let (fill, weight) = match item.kind {
            VennItemKind::SetLabel | VennItemKind::UnionLabel => (&theme.accent, "700"),
            VennItemKind::SetText | VennItemKind::UnionText => (&theme.text, "400"),
        };
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            item.x,
            item.y,
            escape(fill),
            escape(&item.label)
        );
    }
}

fn fishbone_svg(fishbone: &FishboneLayout, theme: &SvgTheme, out: &mut String) {
    for link in &fishbone.links {
        if link.points.len() < 2 {
            continue;
        }
        let points = link
            .points
            .iter()
            .map(|point| format!("{:.1},{:.1}", point.x, point.y))
            .collect::<Vec<_>>()
            .join(" ");
        let stroke = if link.branch.is_some() {
            &theme.accent
        } else {
            &theme.border
        };
        let _ = writeln!(
            out,
            "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.5\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
            escape(stroke)
        );
    }
    for item in &fishbone.items {
        match item.kind {
            FishboneKind::Event => {
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"10\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    item.x,
                    item.y,
                    item.w,
                    item.h,
                    escape(&theme.surface_alt),
                    escape(&theme.accent)
                );
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-weight=\"700\" fill=\"{}\">{}</text>",
                    item.x + item.w / 2.0,
                    item.y + item.h / 2.0,
                    escape(&theme.accent),
                    escape(&item.label)
                );
            }
            FishboneKind::Category => {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"700\" fill=\"{}\">{}</text>",
                    item.x,
                    item.y,
                    escape(&theme.accent),
                    escape(&item.label)
                );
            }
            FishboneKind::Cause => {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                    item.x,
                    item.y,
                    escape(if item.level > 2 {
                        &theme.muted
                    } else {
                        &theme.text
                    }),
                    escape(&item.label)
                );
            }
        }
    }
}

fn tree_svg(tree: &TreeLayout, theme: &SvgTheme, out: &mut String) {
    for link in &tree.links {
        if link.points.len() < 2 {
            continue;
        }
        let points = link
            .points
            .iter()
            .map(|point| format!("{:.1},{:.1}", point.x, point.y))
            .collect::<Vec<_>>()
            .join(" ");
        let _ = writeln!(
            out,
            "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
            escape(&theme.border),
            tree.line_thickness * theme.appearance.line_scale
        );
    }
    for item in &tree.items {
        let mid = item.y + item.h / 2.0;
        if item.highlight {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                item.x - 8.0,
                item.y + 1.0,
                item.w + 16.0,
                item.h - 2.0,
                escape(&theme.surface_alt),
                escape(&theme.accent)
            );
        }
        if let (Some(icon), Some(icon_x)) = (&item.icon, item.icon_x) {
            tree_icon_svg(
                icon_x,
                item.y + (item.h - item.icon_size) / 2.0,
                item.icon_size,
                icon,
                theme,
                out,
            );
        }
        let label_fill = if item.directory {
            &theme.accent
        } else {
            &theme.text
        };
        let weight = if item.directory { "700" } else { "400" };
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            item.label_x,
            escape(label_fill),
            escape(&item.label)
        );
        if let (Some(description), Some(description_x)) = (&item.description, item.description_x) {
            let _ = writeln!(
                out,
                "<text x=\"{description_x:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                (theme.font_size - 1.0).max(8.0),
                escape(&theme.muted),
                escape(description)
            );
        }
    }
}

fn icon_glyph_svg(glyph: IconGlyph, cx: f64, cy: f64, size: f64, color: &str, out: &mut String) {
    let x = cx - size / 2.0;
    let y = cy - size / 2.0;
    let s = size;
    let c = escape(color);
    match glyph {
        IconGlyph::Folder => {
            let _ = writeln!(
                out,
                "<path d=\"M {x:.1} {:.1} h {:.1} l {:.1} {:.1} h {:.1} v {:.1} h -{s:.1} z\" fill=\"{c}\"/>",
                y + s * 0.2,
                s * 0.36,
                s * 0.14,
                s * 0.14,
                s * 0.5,
                s * 0.8
            );
        }
        IconGlyph::File => {
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} h {:.1} l {:.1} {:.1} v {:.1} h -{s:.1} z M {:.1} {:.1} h {:.1} M {:.1} {:.1} h {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.2,
                y + s * 0.08,
                s * 0.4,
                s * 0.18,
                s * 0.18,
                s * 0.72,
                x + s * 0.32,
                y + s * 0.58,
                s * 0.36,
                x + s * 0.32,
                y + s * 0.76,
                s * 0.26
            );
        }
        IconGlyph::Code => {
            let _ = writeln!(
                out,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{s:.1}\" height=\"{s:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} l -{:.1} {:.1} l {:.1} {:.1} M {:.1} {:.1} l {:.1} {:.1} l -{:.1} {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.36,
                cy - s * 0.14,
                s * 0.12,
                s * 0.14,
                s * 0.12,
                s * 0.14,
                x + s * 0.64,
                cy - s * 0.14,
                s * 0.12,
                s * 0.14,
                s * 0.12,
                s * 0.14
            );
        }
        IconGlyph::Book => {
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} h {:.1} v {:.1} h -{:.1} z M {:.1} {:.1} v {:.1} M {:.1} {:.1} h {:.1} M {:.1} {:.1} h {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.12,
                y + s * 0.14,
                s * 0.76,
                s * 0.72,
                s * 0.76,
                x + s * 0.30,
                y + s * 0.14,
                s * 0.72,
                x + s * 0.40,
                y + s * 0.38,
                s * 0.34,
                x + s * 0.40,
                y + s * 0.58,
                s * 0.26
            );
        }
        IconGlyph::Image => {
            let _ = writeln!(
                out,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{s:.1}\" height=\"{s:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><path d=\"M {:.1} {:.1} l {:.1} -{:.1} l {:.1} {:.1} l {:.1} -{:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.32,
                y + s * 0.32,
                s * 0.08,
                x + s * 0.12,
                y + s * 0.84,
                s * 0.22,
                s * 0.24,
                s * 0.20,
                s * 0.20,
                s * 0.24,
                s * 0.30
            );
        }
        IconGlyph::Data => {
            let _ = writeln!(
                out,
                "<ellipse cx=\"{cx:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} v {:.1} M {:.1} {:.1} v {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                y + s * 0.28,
                s * 0.40,
                s * 0.13,
                x + s * 0.1,
                y + s * 0.28,
                s * 0.44,
                x + s * 0.9,
                y + s * 0.28,
                s * 0.44
            );
        }
        IconGlyph::Config => {
            let _ = writeln!(
                out,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{s:.1}\" height=\"{s:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} h {:.1} M {:.1} {:.1} h {:.1} M {:.1} {:.1} h {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.2,
                y + s * 0.34,
                s * 0.34,
                x + s * 0.5,
                y + s * 0.52,
                s * 0.3,
                x + s * 0.2,
                y + s * 0.70,
                s * 0.46
            );
        }
        IconGlyph::User => {
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"{c}\"/>",
                y + s * 0.34,
                s * 0.16,
                x + s * 0.24,
                y + s * 0.56,
                s * 0.52,
                s * 0.32,
                s * 0.16
            );
        }
        IconGlyph::Git => {
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} v {:.1} M {:.1} {:.1} l {:.1} -{:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.3\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/>",
                x + s * 0.3,
                y + s * 0.25,
                s * 0.5,
                x + s * 0.3,
                y + s * 0.5,
                s * 0.3,
                s * 0.25,
                x + s * 0.3,
                y + s * 0.25,
                s * 0.11,
                x + s * 0.3,
                y + s * 0.75,
                s * 0.11,
                x + s * 0.7,
                y + s * 0.4,
                s * 0.11
            );
        }
        IconGlyph::Terminal => {
            let _ = writeln!(
                out,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{s:.1}\" height=\"{s:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} l {:.1} {:.1} l -{:.1} {:.1} M {:.1} {:.1} h {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.24,
                y + s * 0.34,
                s * 0.16,
                s * 0.14,
                s * 0.16,
                s * 0.14,
                x + s * 0.52,
                y + s * 0.68,
                s * 0.24
            );
        }
        IconGlyph::Star => {
            let points = star_points(cx, cy, size * 0.5, size * 0.2);
            let _ = writeln!(out, "<polygon points=\"{points}\" fill=\"{c}\"/>");
        }
        IconGlyph::Cloud => {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"{c}\"/>",
                x + s * 0.34,
                y + s * 0.58,
                s * 0.18,
                x + s * 0.54,
                y + s * 0.44,
                s * 0.24,
                x + s * 0.72,
                y + s * 0.58,
                s * 0.16,
                x + s * 0.2,
                y + s * 0.54,
                s * 0.62,
                s * 0.22,
                s * 0.1
            );
        }
        IconGlyph::Lock => {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.5\"/><rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{c}\"/>",
                x + s * 0.34,
                y + s * 0.14,
                s * 0.32,
                s * 0.42,
                s * 0.16,
                x + s * 0.24,
                y + s * 0.46,
                s * 0.52,
                s * 0.42
            );
        }
        IconGlyph::Mail => {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} l {:.1} {:.1} l {:.1} -{:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/>",
                x + s * 0.12,
                y + s * 0.24,
                s * 0.76,
                s * 0.52,
                x + s * 0.16,
                y + s * 0.32,
                s * 0.34,
                s * 0.24,
                s * 0.34,
                s * 0.24
            );
        }
        IconGlyph::Calendar => {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><path d=\"M {:.1} {:.1} h {:.1} M {:.1} {:.1} v {:.1} M {:.1} {:.1} v {:.1}\" fill=\"none\" stroke=\"{c}\" stroke-width=\"1.2\"/><circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{c}\"/>",
                x + s * 0.12,
                y + s * 0.2,
                s * 0.76,
                s * 0.68,
                x + s * 0.12,
                y + s * 0.4,
                s * 0.76,
                x + s * 0.36,
                y + s * 0.1,
                s * 0.2,
                x + s * 0.64,
                y + s * 0.1,
                s * 0.2,
                x + s * 0.4,
                y + s * 0.62,
                s * 0.06
            );
        }
        IconGlyph::Unknown => {
            let _ = writeln!(
                out,
                "<rect x=\"{x:.1}\" y=\"{y:.1}\" width=\"{s:.1}\" height=\"{s:.1}\" rx=\"2\" fill=\"{c}\" fill-opacity=\"0.15\" stroke=\"{c}\" stroke-width=\"1.2\"/><circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"{c}\"/>",
                s * 0.13
            );
        }
    }
}

fn star_points(cx: f64, cy: f64, outer: f64, inner: f64) -> String {
    (0..8)
        .map(|step| {
            let angle = -std::f64::consts::FRAC_PI_2 + step as f64 * std::f64::consts::TAU / 8.0;
            let radius = if step % 2 == 0 { outer } else { inner };
            format!(
                "{:.1},{:.1}",
                cx + angle.cos() * radius,
                cy + angle.sin() * radius
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn tree_icon_svg(x: f64, y: f64, size: f64, icon: &str, theme: &SvgTheme, out: &mut String) {
    let glyph = crate::icon_glyph(icon);
    let color = match glyph {
        IconGlyph::Folder | IconGlyph::Config => &theme.accent,
        IconGlyph::File => &theme.border,
        IconGlyph::Data => &theme.idea,
        IconGlyph::Star | IconGlyph::Lock => &theme.warning,
        IconGlyph::User | IconGlyph::Git | IconGlyph::Cloud | IconGlyph::Mail => &theme.info,
        _ => &theme.accent,
    };
    icon_glyph_svg(glyph, x + size / 2.0, y + size / 2.0, size, color, out);
}

const AGENTFLOW_NODE_RADIUS: f64 = 12.0;
const AGENTFLOW_CONTAINER_RADIUS: f64 = 16.0;
const AGENTFLOW_DOC_FOLD: f64 = 8.0;
const AGENTFLOW_EDGE: f64 = 1.5;
const AGENTFLOW_REFERENCE: f64 = 1.5;
const AGENTFLOW_FAILURE: f64 = 1.5;
const AGENTFLOW_ARROW_HEAD: f64 = 8.5;
const AGENTFLOW_ARROW_SIDE: f64 = 0.45;

fn group_svg(group: &LaidGroup, theme: &SvgTheme, out: &mut String, agentflow: bool) {
    let radius = if agentflow {
        AGENTFLOW_CONTAINER_RADIUS
    } else {
        12.0
    } * theme.appearance.corner_scale;
    let stroke_color = group
        .stroke_hue
        .or(group.hue)
        .map(|hue| quadrant_color(hue, theme))
        .unwrap_or(&theme.border);
    let label_color = group
        .hue
        .map(|hue| quadrant_color(hue, theme))
        .unwrap_or(if group.lane {
            &theme.text
        } else {
            &theme.muted
        });
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        group.x,
        group.y,
        group.w,
        group.h,
        escape(&theme.surface),
        escape(stroke_color)
    );
    if group.package {
        let head = theme.font_size + 10.0;
        let tab_w =
            (group.label.chars().count() as f64 * theme.font_size * 0.6 + 24.0).min(group.w);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{tab_w:.1}\" height=\"{head:.1}\" rx=\"4\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            group.x,
            group.y,
            escape(&theme.surface_alt),
            escape(stroke_color)
        );
    }
    if group.lane {
        let head = theme.font_size + 10.0;
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
            group.x + 1.0,
            group.y + head,
            group.x + group.w - 1.0,
            group.y + head,
            escape(stroke_color)
        );
    }
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-weight=\"600\" font-size=\"{:.1}\">{}</text>",
        group.x + 12.0,
        group.y + theme.font_size + 4.0,
        escape(label_color),
        theme.font_size - 2.0,
        escape(&group.label)
    );
}

fn svg_node_color<'a>(node: &PlacedNode, theme: &'a SvgTheme) -> &'a str {
    if let Some(kind) = node.metadata.get("af_kind") {
        return agentflow_color(kind, theme);
    }
    if let Some(hue) = node
        .metadata
        .get("style_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
    {
        return quadrant_color(hue, theme);
    }
    if let Some(kind) = node.metadata.get("uc_kind") {
        if let Some(hue) = node
            .metadata
            .get("uc_hue")
            .and_then(|hue| hue.parse::<usize>().ok())
        {
            return quadrant_color(hue, theme);
        }
        return match kind.as_str() {
            "actor" => &theme.info,
            "note" => &theme.warning,
            "json" => &theme.idea,
            _ => &theme.accent,
        };
    }
    match node.shape {
        Shape::Stadium | Shape::Circle | Shape::DoubleCircle => &theme.info,
        Shape::Diamond | Shape::Hexagon => &theme.warning,
        Shape::Cylinder => &theme.idea,
        _ => &theme.accent,
    }
}

fn path_data(ops: &[PathOp]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for op in ops {
        match op {
            PathOp::Move(point) => {
                let _ = write!(out, "M {:.1} {:.1} ", point.x, point.y);
            }
            PathOp::Line(point) => {
                let _ = write!(out, "L {:.1} {:.1} ", point.x, point.y);
            }
            PathOp::Quad { ctrl, to } => {
                let _ = write!(
                    out,
                    "Q {:.1} {:.1} {:.1} {:.1} ",
                    ctrl.x, ctrl.y, to.x, to.y
                );
            }
        }
    }
    out.trim_end().to_owned()
}

fn connector_svg_path(edge: &RoutedEdge, theme: &SvgTheme) -> String {
    let radius = 8.0 * theme.appearance.corner_scale;
    let ops = crate::connector_path(&edge.points, theme.appearance.smooth_connectors, radius);
    path_data(&ops)
}

fn event_kind_color(kind: EventFrameKind, theme: &SvgTheme) -> &str {
    match kind {
        EventFrameKind::Ui => &theme.info,
        EventFrameKind::Processor => &theme.idea,
        EventFrameKind::Command => &theme.accent,
        EventFrameKind::ReadModel => &theme.success,
        EventFrameKind::Event => &theme.warning,
    }
}

fn event_modeling_svg(model: &EventModelLayout, theme: &SvgTheme, out: &mut String) {
    let pad = theme.font_size * 0.8;
    for lane in &model.lanes {
        let radius = 12.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            lane.x,
            lane.y,
            lane.w,
            lane.h,
            escape(&theme.surface),
            escape(&theme.border)
        );
        let transform = if lane.label_rotated {
            format!(
                " text-anchor=\"middle\" transform=\"rotate(-90 {:.1} {:.1})\"",
                lane.label_x, lane.label_y
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"700\" fill=\"{}\"{transform}>{}</text>",
            lane.label_x,
            lane.label_y,
            escape(&theme.text),
            escape(&lane.label)
        );
    }
    for (index, edge) in model.edges.iter().enumerate() {
        if edge.points.len() < 2 {
            continue;
        }
        let from_color = event_kind_color(model.cards[edge.from_card].kind, theme);
        let to_color = event_kind_color(model.cards[edge.to_card].kind, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        let path = path_data(&crate::connector_path(
            &edge.points,
            theme.appearance.smooth_connectors,
            radius,
        ));
        let stroke = if theme.appearance.gradients {
            let gradient = format!("event-edge-{index}");
            let first = edge.points[0];
            let last = *edge.points.last().unwrap();
            let _ = writeln!(
                out,
                "<defs><linearGradient id=\"{gradient}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
                first.x,
                first.y,
                last.x,
                last.y,
                escape(from_color),
                escape(to_color)
            );
            format!("url(#{gradient})")
        } else {
            escape(from_color)
        };
        let width = 1.5 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
        );
        svg_arrowhead(
            out,
            *edge.points.last().unwrap(),
            edge.points[edge.points.len() - 2],
            to_color,
            false,
            theme,
        );
    }
    for card in &model.cards {
        let color = event_kind_color(card.kind, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let dash = if card.reset {
            " stroke-dasharray=\"4 3\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.7\" stroke-width=\"1\"{dash}/>",
            card.x,
            card.y,
            card.w,
            card.h,
            escape(&theme.surface),
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        let caption = format!("{} · {}", card.number, card.kind.short_label());
        let caption_w = (caption.chars().count() as f64 * theme.font_size * 0.55
            + theme.font_size * 0.9)
            .min(card.w - card.pad * 2.0);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{caption_w:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.18\"/>",
            card.x + card.pad,
            card.y + card.pad,
            card.caption_h * 0.78,
            (6.0 * theme.appearance.corner_scale).max(1.0),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            card.x + card.pad + 5.0,
            card.y + card.pad + card.caption_h * 0.39,
            (theme.font_size - 3.0).max(8.0),
            escape(color),
            escape(&caption)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"700\" fill=\"{}\">{}</text>",
            card.x + pad,
            card.y + card.pad + card.caption_h + card.title_h / 2.0,
            escape(&theme.text),
            escape(&card.name)
        );
        for (index, line) in card.data.iter().enumerate() {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                card.x + pad,
                card.y
                    + card.pad
                    + card.caption_h
                    + card.title_h
                    + (index as f64 + 0.5) * theme.font_size * 1.35,
                (theme.font_size - 3.0).max(8.0),
                escape(&theme.muted),
                escape(line)
            );
        }
    }
}

fn timeline_color(hue: usize, theme: &SvgTheme) -> &str {
    let palette = [
        &theme.accent,
        &theme.info,
        &theme.warning,
        &theme.success,
        &theme.idea,
    ];
    palette[hue % palette.len()]
}

fn timeline_svg(timeline: &TimelineLayout, theme: &SvgTheme, out: &mut String) {
    let line_scale = theme.appearance.line_scale;
    for (index, segment) in timeline.axis.iter().enumerate() {
        let from = timeline_color(segment.from_tone, theme);
        let to = timeline_color(segment.to_tone, theme);
        let stroke = if theme.appearance.gradients && segment.from_tone != segment.to_tone {
            let id = format!("timeline-axis-{index}");
            let _ = writeln!(
                out,
                "<defs><linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
                segment.from.x,
                segment.from.y,
                segment.to.x,
                segment.to.y,
                escape(from),
                escape(to)
            );
            format!("url(#{id})")
        } else {
            escape(from)
        };
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"{:.2}\" stroke-linecap=\"round\"/>",
            segment.from.x,
            segment.from.y,
            segment.to.x,
            segment.to.y,
            2.0 * line_scale
        );
    }
    for chip in &timeline.sections {
        let color = timeline_color(chip.tone, theme);
        let radius = (chip.h * 0.5 * theme.appearance.corner_scale).min(12.0);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.14\" stroke=\"{}\" stroke-opacity=\"0.55\"/>",
            chip.x,
            chip.y,
            chip.w,
            chip.h,
            escape(color),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"600\" fill=\"{}\">{}</text>",
            chip.text_x,
            chip.text_y,
            chip.text_size,
            escape(color),
            escape(&chip.label)
        );
    }
    for card in &timeline.cards {
        let color = timeline_color(card.tone, theme);
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.4\" stroke-width=\"{:.2}\"/>",
            card.axis_point.x,
            card.axis_point.y,
            card.stem_end.x,
            card.stem_end.y,
            escape(color),
            2.0 * line_scale
        );
        let radius = 12.0 * theme.appearance.corner_scale;
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.55\"/>",
            card.x,
            card.y,
            card.w,
            card.h,
            escape(&theme.surface),
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.08\"/>",
            card.x,
            card.y,
            card.w,
            card.h,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
            card.axis_point.x,
            card.axis_point.y,
            5.5 * line_scale,
            escape(&theme.background),
            escape(color),
            2.0 * line_scale
        );
        for line in &card.period_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(color),
                escape(&line.text)
            );
        }
        for line in &card.event_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(&theme.text),
                escape(&line.text)
            );
        }
    }
}

fn journey_face_svg(
    x: f64,
    y: f64,
    radius: f64,
    score: f64,
    color: &str,
    theme: &SvgTheme,
    out: &mut String,
) {
    let _ = writeln!(
        out,
        "<circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
        escape(&theme.surface),
        escape(color),
        style_journey_face_stroke(theme)
    );
    let eye = (radius * 0.13).max(1.0);
    let eye_x = radius * 0.36;
    let eye_y = y - radius * 0.27;
    for side in [-1.0, 1.0] {
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{eye_y:.1}\" r=\"{eye:.1}\" fill=\"{}\"/>",
            x + side * eye_x,
            escape(color)
        );
    }
    let left = (x - radius * 0.41, y + radius * 0.18);
    let right = (x + radius * 0.41, y + radius * 0.18);
    let mouth = if score >= 3.5 {
        format!(
            "M {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}",
            left.0,
            left.1,
            x,
            y + radius * 0.58,
            right.0,
            right.1
        )
    } else if score >= 2.5 {
        format!(
            "M {:.1} {:.1} L {:.1} {:.1}",
            left.0, left.1, right.0, right.1
        )
    } else {
        format!(
            "M {:.1} {:.1} Q {:.1} {:.1} {:.1} {:.1}",
            left.0,
            left.1,
            x,
            y - radius * 0.22,
            right.0,
            right.1
        )
    };
    let _ = writeln!(
        out,
        "<path d=\"{mouth}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{:.2}\" stroke-linecap=\"round\"/>",
        escape(color),
        style_journey_face_stroke(theme)
    );
}

fn style_journey_face_stroke(theme: &SvgTheme) -> f64 {
    1.4 * theme.appearance.line_scale
}

fn journey_svg(journey: &JourneyLayout, theme: &SvgTheme, out: &mut String) {
    for section in &journey.sections {
        let color = quadrant_color(section.hue, theme);
        let radius = 10.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.08\" stroke=\"{}\" stroke-opacity=\"0.3\"/>",
            section.x,
            section.y,
            section.w,
            section.h,
            escape(color),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            section.label.x,
            section.label.y,
            section.label.size,
            escape(color),
            escape(&section.label.text)
        );
    }
    for guide in &journey.guides {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.5\" stroke-width=\"1\" stroke-dasharray=\"4 4\"/>",
            guide.x1,
            guide.y,
            guide.x2,
            guide.y,
            escape(&theme.border)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            guide.label.x,
            guide.label.y,
            guide.label.size,
            escape(&theme.muted),
            escape(&guide.label.text)
        );
    }
    for card in &journey.cards {
        let color = quadrant_color(card.hue, theme);
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.5\" stroke-width=\"1\" stroke-dasharray=\"3 3\"/>",
            card.x + card.w / 2.0,
            card.y + card.h,
            card.face_x,
            card.face_y,
            escape(&theme.border)
        );
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2.00\"/>",
            card.face_x,
            card.face_y,
            card.face_radius,
            escape(&theme.background),
            escape(color)
        );
    }
    let _ = writeln!(
        out,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.50\" stroke-linecap=\"round\"/>",
        journey.axis_start.x,
        journey.axis_start.y,
        journey.axis_end.x,
        journey.axis_end.y,
        escape(&theme.edge)
    );
    let arrow = (journey.axis_end.x + 8.0, journey.axis_end.y);
    let _ = writeln!(
        out,
        "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{}\"/>",
        arrow.0,
        arrow.1,
        journey.axis_end.x - 1.0,
        journey.axis_end.y - 5.0,
        journey.axis_end.x - 1.0,
        journey.axis_end.y + 5.0,
        escape(&theme.edge)
    );
    for card in &journey.cards {
        let color = quadrant_color(card.hue, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.14\" stroke=\"{}\" stroke-opacity=\"0.55\"/>",
            card.x,
            card.y,
            card.w,
            card.h,
            escape(color),
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        for line in &card.name_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"500\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(color),
                escape(&line.text)
            );
        }
        for dot in &card.actor_dots {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                dot.x,
                dot.y,
                dot.radius,
                escape(quadrant_color(dot.hue, theme))
            );
        }
        journey_face_svg(
            card.face_x,
            card.face_y,
            card.face_radius,
            card.score,
            quadrant_color(card.face_hue, theme),
            theme,
            out,
        );
    }
    for item in &journey.legend {
        let color = quadrant_color(item.hue, theme);
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
            item.dot_x,
            item.dot_y,
            item.dot_radius,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            item.text.x,
            item.text.y,
            item.text.size,
            escape(&theme.muted),
            escape(&item.actor)
        );
    }
}

fn treemap_svg(treemap: &TreemapLayout, theme: &SvgTheme, out: &mut String) {
    for cell in &treemap.cells {
        let color = quadrant_color(cell.hue, theme);
        let stroke_color = quadrant_color(cell.stroke_hue.unwrap_or(cell.hue), theme);
        let radius = if cell.has_children {
            16.0 * theme.appearance.corner_scale
        } else {
            12.0 * theme.appearance.corner_scale
        };
        let (fill_opacity, stroke_opacity) = if cell.has_children {
            (0.08, 0.35)
        } else {
            (0.22, 0.7)
        };
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let stroke_width =
            treemap
                .border_width
                .max(if cell.stroke_hue.is_some() { 1.0 } else { 0.0 });
        let stroke = if stroke_width > 0.0 {
            format!(
                "stroke=\"{}\" stroke-opacity=\"{stroke_opacity}\" stroke-width=\"{stroke_width:.2}\"",
                escape(stroke_color)
            )
        } else {
            "stroke=\"none\"".to_owned()
        };
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"{fill_opacity}\" {stroke}/>",
            cell.x,
            cell.y,
            cell.w,
            cell.h,
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        let (name_fill, value_fill) = if cell.has_children {
            (escape(color).to_string(), escape(color).to_string())
        } else {
            (
                escape(&theme.text).to_string(),
                escape(&theme.text).to_string(),
            )
        };
        if let Some(line) = &cell.name {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{name_fill}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(&line.text)
            );
        }
        if let Some(line) = &cell.value {
            let weight = if cell.has_children { "600" } else { "500" };
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{value_fill}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(&line.text)
            );
        }
    }
}

fn closed_polygon_path(points: &[Point]) -> String {
    use std::fmt::Write as _;
    let mut out = String::new();
    for (index, point) in points.iter().enumerate() {
        let command = if index == 0 { "M" } else { "L" };
        let _ = write!(out, "{command} {:.1} {:.1} ", point.x, point.y);
    }
    out.push('Z');
    out
}

fn radar_svg(radar: &RadarLayout, theme: &SvgTheme, out: &mut String) {
    if radar.radius <= 0.0 {
        return;
    }
    if let Some(outer) = radar.rings.last() {
        let _ = writeln!(
            out,
            "<path d=\"{}\" fill=\"{}\" fill-opacity=\"0.55\" stroke=\"none\"/>",
            closed_polygon_path(outer),
            escape(&theme.surface_alt)
        );
    }
    for ring in &radar.rings {
        let _ = writeln!(
            out,
            "<path d=\"{}\" fill=\"none\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>",
            closed_polygon_path(ring),
            escape(&theme.border)
        );
    }
    for axis in &radar.axes {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>",
            radar.center.x,
            radar.center.y,
            axis.end.x,
            axis.end.y,
            escape(&theme.border)
        );
        for line in &axis.label_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(&theme.muted),
                escape(&line.text)
            );
        }
    }
    for curve in &radar.curves {
        let color = timeline_color(curve.hue, theme);
        let ops = crate::rounded_closed_path(&curve.points, curve.tension);
        let mut data = path_data(&ops);
        data.push_str(" Z");
        let _ = writeln!(
            out,
            "<path d=\"{data}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-width=\"2.00\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
            escape(color),
            escape(color)
        );
        for point in &curve.points {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.50\"/>",
                point.x,
                point.y,
                3.0 * theme.appearance.line_scale,
                escape(&theme.background),
                escape(color)
            );
        }
    }
    for item in &radar.legend {
        let color = timeline_color(item.hue, theme);
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
            item.dot_x,
            item.dot_y,
            item.dot_radius,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            item.text.x,
            item.text.y,
            item.text.size,
            escape(&theme.muted),
            escape(&item.label)
        );
    }
}

fn quadrant_color(hue: usize, theme: &SvgTheme) -> &str {
    let palette = [
        &theme.accent,
        &theme.info,
        &theme.warning,
        &theme.success,
        &theme.idea,
        &theme.danger,
    ];
    palette[hue % palette.len()]
}

fn quadrant_svg(quadrant: &QuadrantLayout, theme: &SvgTheme, out: &mut String) {
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\"/>",
        quadrant.plot_x,
        quadrant.plot_y,
        quadrant.plot_w,
        quadrant.plot_h,
        10.0 * theme.appearance.corner_scale,
        escape(&theme.border)
    );
    for cell in &quadrant.cells {
        let color = quadrant_color(cell.hue, theme);
        let radius = 16.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.12\" stroke=\"{}\" stroke-opacity=\"0.35\"/>",
            cell.x,
            cell.y,
            cell.w,
            cell.h,
            escape(color),
            escape(color)
        );
        for line in &cell.label_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(color),
                escape(&line.text)
            );
        }
    }
    for point in &quadrant.points {
        let color = quadrant_color(point.hue, theme);
        let stroke_color = quadrant_color(point.stroke_hue.unwrap_or(point.hue), theme);
        let (fill, stroke, stroke_width) = if point.custom_fill {
            (
                escape(color).to_string(),
                escape(stroke_color).to_string(),
                point
                    .stroke_width
                    .max(if point.stroke_width > 0.0 { 0.0 } else { 1.0 }),
            )
        } else {
            (
                escape(&theme.background).to_string(),
                escape(stroke_color).to_string(),
                if point.stroke_width > 0.0 {
                    point.stroke_width
                } else {
                    1.5 * theme.appearance.line_scale
                },
            )
        };
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{stroke_width:.2}\"/>",
            point.x, point.y, point.radius
        );
        for line in &point.label_lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(&theme.muted),
                escape(&line.text)
            );
        }
    }
    for label in quadrant.x_labels.iter().chain(quadrant.y_labels.iter()) {
        let anchor = if label.centered { "middle" } else { "start" };
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            label.x,
            label.y,
            label.size,
            escape(&theme.muted),
            escape(&label.text)
        );
    }
}

fn packet_svg(packet: &PacketLayout, theme: &SvgTheme, out: &mut String) {
    for label in &packet.bit_labels {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            label.x,
            label.y,
            label.size,
            escape(&theme.muted),
            escape(&label.text)
        );
    }
    for cell in &packet.cells {
        let color = timeline_color(cell.hue, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.22\" stroke=\"{}\" stroke-opacity=\"0.7\"/>",
            cell.x,
            cell.y,
            cell.w,
            cell.h,
            escape(color),
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            cell.name.x,
            cell.name.y,
            cell.name.size,
            escape(&theme.text),
            escape(&cell.name.text)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            cell.range.x,
            cell.range.y,
            cell.range.size,
            escape(&theme.muted),
            escape(&cell.range.text)
        );
    }
}

fn sequence_text_svg(
    line: &crate::layout::LaidSequenceText,
    color: &str,
    weight: &str,
    backed: bool,
    theme: &SvgTheme,
    out: &mut String,
) {
    let anchor = match line.anchor {
        XYAnchor::Start => "start",
        XYAnchor::Middle => "middle",
        XYAnchor::End => "end",
    };
    if backed {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
            line.x,
            line.y,
            line.size,
            escape(color),
            escape(&theme.background),
            escape(&line.text)
        );
    } else {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            line.x,
            line.y,
            line.size,
            escape(color),
            escape(&line.text)
        );
    }
}

fn sequence_svg(sequence: &SequenceLayout, theme: &SvgTheme, out: &mut String) {
    let corner = 10.0 * theme.appearance.corner_scale;
    for group in &sequence.boxes {
        let color = quadrant_color(group.hue, theme);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{corner:.1}\" fill=\"{}\" fill-opacity=\"0.14\"/>",
            group.x,
            group.y,
            group.w,
            group.h,
            escape(color)
        );
        if !group.title.is_empty() {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                group.title_x,
                group.title_y,
                group.title_size,
                escape(color),
                escape(&group.title)
            );
        }
    }
    for frame in &sequence.frames {
        if frame.kind == "rect" {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{corner:.1}\" fill=\"{}\" fill-opacity=\"0.08\"/>",
                frame.x0,
                frame.y0,
                frame.x1 - frame.x0,
                frame.y1 - frame.y0,
                escape(&theme.accent)
            );
        }
    }
    for participant in &sequence.participants {
        let color = quadrant_color(participant.hue, theme);
        let width = 1.5 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"{width:.2}\" stroke-dasharray=\"5 4\"/>",
            participant.center_x,
            participant.lifeline_top,
            participant.center_x,
            participant.lifeline_bottom,
            escape(color)
        );
    }
    for frame in &sequence.frames {
        if frame.kind == "rect" {
            continue;
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{corner:.1}\" fill=\"none\" stroke=\"{}\" stroke-dasharray=\"5 4\"/>",
            frame.x0,
            frame.y0,
            frame.x1 - frame.x0,
            frame.y1 - frame.y0,
            escape(&theme.accent)
        );
        for (index, tab) in frame.tabs.iter().enumerate() {
            if index > 0 {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-dasharray=\"5 4\"/>",
                    frame.x0,
                    tab.y,
                    frame.x1,
                    tab.y,
                    escape(&theme.accent)
                );
            }
            let radius = 4.0 * theme.appearance.corner_scale;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
                tab.x,
                tab.y,
                tab.w,
                tab.h,
                escape(&theme.accent)
            );
            let mid = tab.y + tab.h * 0.5;
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                tab.word_x,
                tab.word_size,
                escape(&theme.on_fill),
                escape(&tab.word)
            );
            if !tab.label.is_empty() {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                    tab.label_x,
                    tab.label_size,
                    escape(&theme.on_fill),
                    escape(&tab.label)
                );
            }
        }
    }
    for activation in &sequence.activations {
        let color = quadrant_color(activation.hue, theme);
        let radius = 3.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.18\" stroke=\"{}\"/>",
            activation.x,
            activation.y,
            activation.w,
            activation.h,
            escape(color),
            escape(color)
        );
    }
    for message in &sequence.messages {
        if message.points.len() < 2 {
            continue;
        }
        let from_color = quadrant_color(message.from_hue, theme);
        let to_color = quadrant_color(message.to_hue, theme);
        let points = message
            .points
            .iter()
            .enumerate()
            .map(|(index, point)| {
                format!(
                    "{} {:.1} {:.1}",
                    if index == 0 { "M" } else { "L" },
                    point.x,
                    point.y
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        let width = 1.5 * theme.appearance.line_scale;
        let dash = if message.dotted {
            " stroke-dasharray=\"5 4\""
        } else {
            ""
        };
        let stroke = from_color.to_owned();
        let _ = writeln!(
            out,
            "<path d=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"{dash}/>",
            escape(&stroke)
        );
        let last = message.points.len() - 1;
        let tip = message.points[last];
        let before = message.points[last - 1];
        let _ = to_color;
        match message.arrow {
            crate::SequenceArrow::Arrow => {
                svg_arrowhead(out, tip, before, from_color, false, theme)
            }
            crate::SequenceArrow::Open => svg_arrowhead(out, tip, before, from_color, true, theme),
            crate::SequenceArrow::Cross => {
                let mark = 4.0 * theme.appearance.line_scale;
                let _ = writeln!(
                    out,
                    "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" stroke=\"{}\" stroke-width=\"{width:.2}\"/>",
                    tip.x - mark,
                    tip.y - mark,
                    tip.x + mark,
                    tip.y + mark,
                    tip.x - mark,
                    tip.y + mark,
                    tip.x + mark,
                    tip.y - mark,
                    escape(to_color)
                );
            }
        }
        if let Some(number) = &message.number {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                message.number_x,
                message.number_y,
                message.number_radius,
                escape(&theme.accent)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                message.number_x,
                message.number_y,
                message.number_radius * 1.15,
                escape(&theme.on_fill),
                escape(number)
            );
        }
        for line in &message.label {
            sequence_text_svg(line, &theme.text, "500", true, theme, out);
        }
    }
    for note in &sequence.notes {
        let color = quadrant_color(note.hue, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.12\" stroke=\"{}\" stroke-opacity=\"0.5\"/>",
            note.x,
            note.y,
            note.w,
            note.h,
            escape(&theme.warning),
            escape(color)
        );
        for line in &note.lines {
            sequence_text_svg(line, &theme.warning, "500", false, theme, out);
        }
    }
    for participant in &sequence.participants {
        let color = quadrant_color(participant.hue, theme);
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{corner:.1}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\"/>",
            participant.x,
            participant.y,
            participant.w,
            participant.h,
            escape(color),
            escape(color)
        );
        for line in &participant.lines {
            sequence_text_svg(line, color, "700", false, theme, out);
        }
    }
}

fn mindmap_icon_svg(x: f64, y: f64, size: f64, icon: &str, theme: &SvgTheme, out: &mut String) {
    let glyph = crate::icon_glyph(icon);
    let color = match glyph {
        IconGlyph::Star | IconGlyph::Lock => &theme.warning,
        IconGlyph::Data => &theme.idea,
        IconGlyph::User | IconGlyph::Cloud | IconGlyph::Mail => &theme.info,
        _ => &theme.accent,
    };
    icon_glyph_svg(glyph, x, y, size, color, out);
}

fn mindmap_svg(mindmap: &MindmapLayout, theme: &SvgTheme, out: &mut String) {
    let corner = 12.0 * theme.appearance.corner_scale;
    for edge in &mindmap.edges {
        if edge.points.len() < 2 {
            continue;
        }
        let ops = crate::connector_path(&edge.points, theme.appearance.smooth_connectors, corner);
        let path = path_data(&ops);
        let color = quadrant_color(edge.hue, theme);
        let width = 1.5 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"/>",
            escape(color)
        );
    }
    for node in &mindmap.nodes {
        let color = quadrant_color(node.hue, theme);
        let radius = 8.0 * theme.appearance.corner_scale;
        match node.shape {
            crate::MindmapShape::Circle | crate::MindmapShape::Cloud => {
                let _ = writeln!(
                    out,
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
                    node.x + node.w * 0.5,
                    node.y + node.h * 0.5,
                    node.w * 0.5,
                    node.h * 0.5,
                    escape(color),
                    escape(color)
                );
            }
            crate::MindmapShape::Hexagon => {
                let inset = (node.h * 0.25).min(node.w * 0.2);
                let points = [
                    (node.x + inset, node.y),
                    (node.x + node.w - inset, node.y),
                    (node.x + node.w, node.y + node.h * 0.5),
                    (node.x + node.w - inset, node.y + node.h),
                    (node.x + inset, node.y + node.h),
                    (node.x, node.y + node.h * 0.5),
                ];
                let text = points
                    .iter()
                    .map(|(x, y)| format!("{x:.1},{y:.1}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = writeln!(
                    out,
                    "<polygon points=\"{text}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
                    escape(color),
                    escape(color)
                );
            }
            crate::MindmapShape::Bang => {
                let points = [
                    (node.x, node.y + node.h * 0.5),
                    (node.x + node.w * 0.12, node.y),
                    (node.x + node.w, node.y),
                    (node.x + node.w, node.y + node.h),
                    (node.x + node.w * 0.12, node.y + node.h),
                ];
                let text = points
                    .iter()
                    .map(|(x, y)| format!("{x:.1},{y:.1}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                let _ = writeln!(
                    out,
                    "<polygon points=\"{text}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
                    escape(color),
                    escape(color)
                );
            }
            _ => {
                let radius = if node.shape == crate::MindmapShape::Square {
                    2.0 * theme.appearance.corner_scale
                } else {
                    radius
                };
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
                    node.x,
                    node.y,
                    node.w,
                    node.h,
                    escape(color),
                    escape(color)
                );
            }
        }
        for line in &node.lines {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"600\" fill=\"{}\">{}</text>",
                line.x,
                line.y,
                line.size,
                escape(color),
                escape(&line.text)
            );
        }
        if let Some(icon) = &node.icon {
            mindmap_icon_svg(node.icon_x, node.icon_y, node.icon_size, icon, theme, out);
        }
    }
}

fn architecture_icon_svg(
    kind: &str,
    cx: f64,
    cy: f64,
    size: f64,
    hue: usize,
    theme: &SvgTheme,
    out: &mut String,
) {
    let color = quadrant_color(hue, theme);
    let radius = size * 0.3;
    let half = size * 0.5;
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\"/>",
        cx - half,
        cy - half,
        size,
        size,
        escape(color),
        escape(color)
    );
    let width = 1.4 * theme.appearance.line_scale;
    let stroke = escape(color);
    match kind {
        "database" | "disk" => {
            let r = (size * 0.3).max(2.0);
            let _ = writeln!(
                out,
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{r:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                r * 0.8
            );
            if kind == "database" {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{cy:.1}\" x2=\"{:.1}\" y2=\"{cy:.1}\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                    cx - r * 0.8,
                    cx + r * 0.8
                );
            }
        }
        "cloud" => {
            let r = half * 0.42;
            for (dx, dy) in [(-0.42, 0.1), (0.0, -0.15), (0.42, 0.1), (0.0, 0.25)] {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                    cx + half * dx,
                    cy + half * dy
                );
            }
        }
        "internet" => {
            let r = half * 0.7;
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>"
            );
            let _ = writeln!(
                out,
                "<line x1=\"{:.1}\" y1=\"{cy:.1}\" x2=\"{:.1}\" y2=\"{cy:.1}\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                cx - r,
                cx + r
            );
            let _ = writeln!(
                out,
                "<ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{:.1}\" ry=\"{r:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                r * 0.45
            );
        }
        "server" => {
            let r = half * 0.7;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                cx - r,
                cy - r,
                r * 2.0,
                r * 2.0,
                r * 0.3
            );
            for offset in [-r * 0.35, r * 0.35] {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                    cx - r * 0.5,
                    cy + offset,
                    cx + r * 0.5,
                    cy + offset
                );
            }
        }
        _ => {
            let r = half * 0.55;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"/>",
                cx - r,
                cy - r,
                r * 2.0,
                r * 2.0,
                r * 0.3
            );
        }
    }
}

fn architecture_svg(architecture: &ArchitectureLayout, theme: &SvgTheme, out: &mut String) {
    for group in &architecture.groups {
        let radius = 10.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.45\" stroke=\"{}\"/>",
            group.x,
            group.y,
            group.w,
            group.h,
            escape(&theme.surface),
            escape(&theme.border)
        );
        if let Some(icon) = &group.icon {
            architecture_icon_svg(
                icon,
                group.icon_x,
                group.icon_y,
                group.icon_size,
                0,
                theme,
                out,
            );
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            group.title_x,
            group.title_y,
            group.title_size,
            escape(&theme.text),
            escape(&group.label)
        );
    }
    for edge in &architecture.edges {
        if edge.points.len() < 2 {
            continue;
        }
        let ops = crate::connector_path(
            &edge.points,
            theme.appearance.smooth_connectors,
            12.0 * theme.appearance.corner_scale,
        );
        let path = path_data(&ops);
        let color = quadrant_color(edge.from_hue, theme);
        let width = 1.5 * theme.appearance.line_scale;
        let start = if edge.arrow_start {
            " marker-start=\"url(#arrow)\""
        } else {
            ""
        };
        let end = if edge.arrow_end {
            " marker-end=\"url(#arrow)\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{start}{end}/>",
            escape(color)
        );
    }
    for node in &architecture.nodes {
        let color = quadrant_color(node.hue, theme);
        if node.junction {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                node.x + node.w * 0.5,
                node.y + node.h * 0.5,
                node.w.min(node.h) * 0.5,
                escape(color)
            );
            continue;
        }
        let radius = 10.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.14\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
            node.x,
            node.y,
            node.w,
            node.h,
            escape(color),
            escape(color)
        );
        if let Some(icon) = &node.icon {
            architecture_icon_svg(
                icon,
                node.icon_x,
                node.icon_y,
                node.icon_size,
                node.hue,
                theme,
                out,
            );
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            node.label_x,
            node.label_y,
            node.label_size,
            escape(color),
            escape(&node.label)
        );
    }
}

fn block_svg(block: &BlockLayout, theme: &SvgTheme, out: &mut String) {
    for group in &block.groups {
        let radius = 10.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"none\" stroke=\"{}\"/>",
            group.x,
            group.y,
            group.w,
            group.h,
            escape(&theme.border)
        );
        if let Some(title) = &group.title {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                title.x,
                title.y,
                title.size,
                escape(&theme.muted),
                escape(&title.text)
            );
        }
    }
    let corner = 12.0 * theme.appearance.corner_scale;
    for edge in &block.edges {
        if edge.points.len() < 2 {
            continue;
        }
        let ops = crate::connector_path(&edge.points, theme.appearance.smooth_connectors, corner);
        let path = path_data(&ops);
        let color = quadrant_color(edge.from_hue, theme);
        let width = (if edge.thick { 2.4 } else { 1.5 }) * theme.appearance.line_scale;
        let marker = if edge.arrow {
            " marker-end=\"url(#arrow)\""
        } else {
            ""
        };
        let dash = if edge.dashed {
            " stroke-dasharray=\"5 4\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\" stroke-linejoin=\"round\"{dash}{marker}/>",
            escape(color)
        );
    }
    for node in &block.nodes {
        let color = quadrant_color(node.hue, theme);
        if let Some(arrow) = node.arrow {
            let head = (node.label.size * 2.0).min(node.w.min(node.h) * 0.45);
            let (x0, y0, x1, y1) = (node.x, node.y, node.x + node.w, node.y + node.h);
            let (cx, cy) = (x0 + node.w * 0.5, y0 + node.h * 0.5);
            let points: Vec<(f64, f64)> = match arrow {
                crate::BlockArrow::Right => vec![
                    (x0, y0),
                    (x1 - head, y0),
                    (x1, cy),
                    (x1 - head, y1),
                    (x0, y1),
                ],
                crate::BlockArrow::Left => vec![
                    (x1, y0),
                    (x0 + head, y0),
                    (x0, cy),
                    (x0 + head, y1),
                    (x1, y1),
                ],
                crate::BlockArrow::Up => vec![
                    (x0, y1),
                    (x0, y0 + head),
                    (cx, y0),
                    (x1, y0 + head),
                    (x1, y1),
                ],
                crate::BlockArrow::Down => vec![
                    (x0, y0),
                    (x1, y0),
                    (x1, y1 - head),
                    (cx, y1),
                    (x0, y1 - head),
                ],
            };
            let point_string = points
                .iter()
                .map(|(x, y)| format!("{x:.1},{y:.1}"))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = writeln!(
                out,
                "<polygon points=\"{point_string}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.8\"/>",
                escape(color),
                escape(color)
            );
        } else {
            let placed = PlacedNode {
                id: node.id.clone(),
                label: String::new(),
                shape: node.shape,
                metadata: std::collections::BTreeMap::new(),
                x: node.x,
                y: node.y,
                w: node.w,
                h: node.h,
            };
            node_svg(&placed, theme, out);
        }
        let label_color = quadrant_color(node.hue, theme);
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            node.label.x,
            node.label.y,
            node.label.size,
            escape(label_color),
            escape(&node.label.text)
        );
    }
    for edge in &block.edges {
        if let Some(label) = &edge.label {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"500\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
                label.x,
                label.y,
                label.size,
                escape(&theme.text),
                escape(&theme.background),
                escape(&label.text)
            );
        }
    }
}

fn git_label_svg(label: &crate::layout::LaidGitLabel, theme: &SvgTheme, out: &mut String) {
    let color = match label.hue {
        Some(hue) => quadrant_color(hue, theme).to_owned(),
        None => theme.muted.clone(),
    };
    let weight = if label.bold { "700" } else { "500" };
    let anchor = match label.anchor {
        XYAnchor::Start => "start",
        XYAnchor::Middle => "middle",
        XYAnchor::End => "end",
    };
    let rotation = if label.rotation.abs() > 1e-9 {
        format!(
            " transform=\"rotate({:.2} {:.1} {:.1})\"",
            label.rotation, label.x, label.y
        )
    } else {
        String::new()
    };
    if label.backed {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\"{rotation} text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
            label.x,
            label.y,
            label.size,
            escape(&color),
            escape(&theme.background),
            escape(&label.text)
        );
    } else {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\"{rotation} text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            label.x,
            label.y,
            label.size,
            escape(&color),
            escape(&label.text)
        );
    }
}

fn gitgraph_svg(git: &GitGraphLayout, theme: &SvgTheme, out: &mut String) {
    for branch in &git.branches {
        let color = quadrant_color(branch.hue, theme);
        let width = 3.0 * theme.appearance.line_scale * 0.75;
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.35\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\"/>",
            branch.line_from.x,
            branch.line_from.y,
            branch.line_to.x,
            branch.line_to.y,
            escape(color)
        );
    }
    for branch in &git.branches {
        git_label_svg(&branch.label, theme, out);
    }
    for edge in &git.edges {
        let color = quadrant_color(edge.hue, theme);
        let width = 1.5 * theme.appearance.line_scale;
        let dash = if edge.dashed {
            " stroke-dasharray=\"5 4\""
        } else {
            ""
        };
        let _ = writeln!(
            out,
            "<path d=\"M {:.2} {:.2} C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linecap=\"round\"{dash}/>",
            edge.from.x,
            edge.from.y,
            edge.c1.x,
            edge.c1.y,
            edge.c2.x,
            edge.c2.y,
            edge.to.x,
            edge.to.y,
            escape(color)
        );
    }
    for commit in &git.commits {
        let color = quadrant_color(commit.hue, theme);
        let r = commit.radius;
        let ring_width = 1.5 * theme.appearance.line_scale;
        match commit.mark {
            crate::GitMark::Normal => {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r:.1}\" fill=\"{}\"/>",
                    commit.x,
                    commit.y,
                    escape(color)
                );
            }
            crate::GitMark::Highlight => {
                let radius = 3.0 * theme.appearance.corner_scale;
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
                    commit.x - r,
                    commit.y - r,
                    r * 2.0,
                    r * 2.0,
                    escape(color)
                );
            }
            crate::GitMark::Merge | crate::GitMark::Pick => {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{ring_width:.2}\"/>",
                    commit.x,
                    commit.y,
                    escape(&theme.background),
                    escape(color)
                );
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                    commit.x,
                    commit.y,
                    r / 2.5,
                    escape(color)
                );
            }
            crate::GitMark::Reverse => {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{r:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{ring_width:.2}\"/>",
                    commit.x,
                    commit.y,
                    escape(&theme.background),
                    escape(color)
                );
                let d = r * 0.5;
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{ring_width:.2}\"/><line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{ring_width:.2}\"/>",
                    commit.x - d,
                    commit.y - d,
                    commit.x + d,
                    commit.y + d,
                    escape(color),
                    commit.x - d,
                    commit.y + d,
                    commit.x + d,
                    commit.y - d,
                    escape(color)
                );
            }
        }
        if let Some(label) = &commit.label {
            git_label_svg(label, theme, out);
        }
        if let Some(tag) = &commit.tag {
            let tag_color = quadrant_color(tag.hue, theme);
            let radius = tag.h * 0.5;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.16\"/>",
                tag.x,
                tag.y,
                tag.w,
                tag.h,
                escape(tag_color)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                tag.text_x,
                tag.text_y,
                tag.text_size,
                escape(tag_color),
                escape(&tag.text)
            );
        }
    }
}

fn sankey_svg(sankey: &SankeyLayout, theme: &SvgTheme, out: &mut String) {
    for (index, link) in sankey.links.iter().enumerate() {
        let mid = (link.from_x + link.to_x) * 0.5;
        let top = link.thickness.max(0.1);
        let path = format!(
            "M {:.2} {:.2} C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} L {:.2} {:.2} C {:.2} {:.2} {:.2} {:.2} {:.2} {:.2} Z",
            link.from_x,
            link.from_y,
            mid,
            link.from_y,
            mid,
            link.to_y,
            link.to_x,
            link.to_y,
            link.to_x,
            link.to_y + top,
            mid,
            link.to_y + top,
            mid,
            link.from_y + top,
            link.from_x,
            link.from_y + top
        );
        let (from_color, to_color) = match link.color {
            crate::SankeyLinkColor::Source => (link.source_hue, link.source_hue),
            crate::SankeyLinkColor::Target => (link.target_hue, link.target_hue),
            crate::SankeyLinkColor::Hue(hue) => (hue, hue),
            crate::SankeyLinkColor::Gradient => {
                if theme.appearance.gradients && link.source_hue != link.target_hue {
                    (link.source_hue, link.target_hue)
                } else {
                    (link.source_hue, link.source_hue)
                }
            }
        };
        let from = quadrant_color(from_color, theme);
        let fill = if from_color != to_color {
            let id = format!("sankey-link-{index}");
            let to = quadrant_color(to_color, theme);
            let _ = writeln!(
                out,
                "<defs><linearGradient id=\"{id}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
                link.from_x,
                link.from_y,
                link.to_x,
                link.to_y,
                escape(from),
                escape(to)
            );
            format!("url(#{id})")
        } else {
            from.to_owned()
        };
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"{}\" fill-opacity=\"0.35\"/>",
            escape(&fill)
        );
    }
    for node in &sankey.nodes {
        let color = quadrant_color(node.hue, theme);
        let radius = 4.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
            node.x,
            node.y,
            node.w.max(0.1),
            node.h.max(0.1),
            escape(color)
        );
        let anchor = match node.label.anchor {
            XYAnchor::Start => "start",
            XYAnchor::Middle => "middle",
            XYAnchor::End => "end",
        };
        if node.label.inside {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"500\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
                node.label.x,
                node.label.y,
                node.label.size,
                escape(&theme.text),
                escape(&theme.background),
                escape(&node.label.text)
            );
        } else {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"{anchor}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"500\" fill=\"{}\">{}</text>",
                node.label.x,
                node.label.y,
                node.label.size,
                escape(&theme.text),
                escape(&node.label.text)
            );
        }
    }
}

fn gantt_task_label_svg(task: &crate::layout::LaidGanttTask, theme: &SvgTheme, out: &mut String) {
    let weight = if task.milestone { "700" } else { "500" };
    if task.label_backed {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"3\" paint-order=\"stroke\">{}</text>",
            task.label_x,
            task.label_y,
            task.label_size,
            escape(&theme.text),
            escape(&theme.background),
            escape(&task.label)
        );
    } else {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
            task.label_x,
            task.label_y,
            task.label_size,
            escape(&theme.text),
            escape(&task.label)
        );
    }
}

fn gantt_svg(gantt: &GanttLayout, theme: &SvgTheme, out: &mut String) {
    for band in &gantt.excluded {
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.55\"/>",
            band.x0,
            gantt.grid_top,
            (band.x1 - band.x0).max(0.1),
            (gantt.grid_bottom - gantt.grid_top).max(0.1),
            escape(&theme.surface_alt)
        );
    }
    for tick in &gantt.ticks {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.4\" stroke-width=\"1\"/>",
            tick.x,
            tick.grid_top,
            tick.x,
            tick.grid_bottom,
            escape(&theme.border)
        );
        if let Some(label) = &tick.label {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"500\" fill=\"{}\">{}</text>",
                tick.label_x,
                tick.label_y,
                tick.label_size,
                escape(&theme.muted),
                escape(label)
            );
        }
    }
    let _ = writeln!(
        out,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.4\" stroke-width=\"1\"/>",
        gantt.chart_right,
        gantt.grid_top,
        gantt.chart_right,
        gantt.grid_bottom,
        escape(&theme.border)
    );
    if let Some(x) = gantt.today_x {
        let width = 2.0 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<line x1=\"{x:.1}\" y1=\"{:.1}\" x2=\"{x:.1}\" y2=\"{:.1}\" data-today=\"true\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-dasharray=\"6 4\"/>",
            gantt.grid_top,
            gantt.grid_bottom,
            escape(&theme.success)
        );
    }
    for section in &gantt.sections {
        let color = quadrant_color(section.hue, theme);
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            section.x,
            section.y,
            section.size,
            escape(color),
            escape(&section.label)
        );
    }
    for task in &gantt.tasks {
        let color = quadrant_color(task.hue, theme);
        if task.milestone {
            let center = (task.x0 + task.x1) * 0.5;
            let reach = task.marker_half * std::f64::consts::SQRT_2;
            let _ = writeln!(
                out,
                "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{}\"/>",
                center,
                task.y - reach,
                center + reach,
                task.y,
                center,
                task.y + reach,
                center - reach,
                task.y,
                escape(color)
            );
            gantt_task_label_svg(task, theme, out);
            continue;
        }
        let width = (task.x1 - task.x0).max(0.1);
        let radius = (task.h * 0.5 * theme.appearance.corner_scale).min(task.h * 0.5);
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let stroke = if task.active {
            format!(
                " stroke=\"{}\" stroke-width=\"2\"",
                escape(&theme.background)
            )
        } else {
            String::new()
        };
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{width:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"{stroke}/>",
            task.x0,
            task.y - task.h * 0.5,
            task.h,
            escape(color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        if let Some(progress) = &task.progress {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                progress.x,
                progress.y,
                progress.size,
                escape(&theme.on_fill),
                escape(&progress.text)
            );
        }
        gantt_task_label_svg(task, theme, out);
    }
    for marker in &gantt.markers {
        let color = quadrant_color(marker.hue, theme);
        let width = 2.0 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-dasharray=\"4 4\"/>",
            marker.x,
            marker.y_top,
            marker.x,
            marker.y_bottom,
            escape(color)
        );
        let pill_radius = marker.pill_h * 0.5;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{pill_radius:.1}\" fill=\"{}\"/>",
            marker.pill_x,
            marker.pill_y - marker.pill_h * 0.5,
            marker.pill_w,
            marker.pill_h,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            marker.pill_x + marker.pill_w * 0.5,
            marker.pill_y,
            marker.text_size,
            escape(&theme.on_fill),
            escape(&marker.label)
        );
    }
}

fn xy_anchor(anchor: XYAnchor) -> &'static str {
    match anchor {
        XYAnchor::Start => "start",
        XYAnchor::Middle => "middle",
        XYAnchor::End => "end",
    }
}

fn xy_text_svg(label: &crate::layout::LaidXYText, theme: &SvgTheme, out: &mut String) {
    let color = match label.hue {
        Some(hue) if !label.inside => quadrant_color(hue, theme).to_owned(),
        Some(_) => theme.on_fill.clone(),
        None => theme.muted.clone(),
    };
    let weight = if label.hue.is_some() { "700" } else { "400" };
    let rotation = if label.rotation.abs() > 1e-9 {
        format!(
            " transform=\"rotate({:.2} {:.1} {:.1})\"",
            label.rotation, label.x, label.y
        )
    } else {
        String::new()
    };
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\"{rotation} text-anchor=\"{}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"{weight}\" fill=\"{}\">{}</text>",
        label.x,
        label.y,
        xy_anchor(label.anchor),
        label.size,
        escape(&color),
        escape(&label.text)
    );
}

fn xychart_svg(chart: &XYChartLayout, theme: &SvgTheme, out: &mut String) {
    for line in &chart.grid {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.35\" stroke-width=\"{:.2}\"/>",
            line.x1,
            line.y1,
            line.x2,
            line.y2,
            escape(&theme.border),
            chart.grid_width
        );
    }
    for mark in &chart.tick_marks {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
            mark.x1,
            mark.y1,
            mark.x2,
            mark.y2,
            escape(&theme.border),
            chart.tick_width
        );
    }
    for line in &chart.axis_lines {
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
            line.x1,
            line.y1,
            line.x2,
            line.y2,
            escape(&theme.border),
            chart.axis_width
        );
    }
    for label in &chart.value_labels {
        xy_text_svg(label, theme, out);
    }
    for label in &chart.category_labels {
        xy_text_svg(label, theme, out);
    }
    for label in chart.x_title.iter().chain(chart.y_title.iter()) {
        xy_text_svg(label, theme, out);
    }
    for (index, line) in chart.lines.iter().enumerate() {
        if line.emphasized && line.points.len() >= 2 {
            let color = quadrant_color(line.hue, theme);
            let mut path = String::new();
            let first = line.points[0];
            let last = line.points[line.points.len() - 1];
            for (point_index, point) in line.points.iter().enumerate() {
                let _ = write!(
                    path,
                    "{} {:.2} {:.2} ",
                    if point_index == 0 { "M" } else { "L" },
                    point.x,
                    point.y
                );
            }
            if chart.horizontal {
                let _ = write!(
                    path,
                    "L {:.2} {:.2} L {:.2} {:.2} Z",
                    chart.value_baseline, last.y, chart.value_baseline, first.y
                );
            } else {
                let _ = write!(
                    path,
                    "L {:.2} {:.2} L {:.2} {:.2} Z",
                    last.x, chart.value_baseline, first.x, chart.value_baseline
                );
            }
            let _ = writeln!(
                out,
                "<path d=\"{path}\" fill=\"{}\" fill-opacity=\"0.14\" data-series=\"{index}\"/>",
                escape(color)
            );
        }
    }
    for bar in &chart.bars {
        let color = quadrant_color(bar.hue, theme);
        let radius = 6.0 * theme.appearance.corner_scale;
        let opacity = if bar.emphasized { "1" } else { "0.45" };
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"{opacity}\"/>",
            bar.x,
            bar.y,
            bar.w.max(0.1),
            bar.h.max(0.1),
            escape(color)
        );
        if let Some(label) = &bar.label {
            xy_text_svg(label, theme, out);
        }
    }
    for line in &chart.lines {
        let color = quadrant_color(line.hue, theme);
        if line.points.len() >= 2 {
            let points = line
                .points
                .iter()
                .map(|point| format!("{:.2},{:.2}", point.x, point.y))
                .collect::<Vec<_>>()
                .join(" ");
            let width = (if line.emphasized { 3.0 } else { 2.0 }) * theme.appearance.line_scale;
            let _ = writeln!(
                out,
                "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width:.2}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>",
                escape(color)
            );
        }
        for point in &line.points {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                point.x,
                point.y,
                line.dot_radius,
                escape(color)
            );
        }
        for label in &line.labels {
            xy_text_svg(label, theme, out);
        }
    }
    for item in &chart.legend {
        let color = quadrant_color(item.hue, theme);
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
            item.marker_x,
            item.marker_y,
            item.marker_radius,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            item.text_x,
            item.text_y,
            item.text_size,
            escape(&theme.muted),
            escape(&item.label)
        );
    }
}

fn kanban_chip_svg(chip: &crate::layout::LaidKanbanChip, theme: &SvgTheme, out: &mut String) {
    let color = quadrant_color(chip.hue, theme);
    let radius = chip.h * 0.5;
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.16\"/>",
        chip.x,
        chip.y,
        chip.w,
        chip.h,
        escape(color)
    );
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        chip.text_x,
        chip.text_y,
        chip.text_size,
        escape(color),
        escape(&chip.text)
    );
}

fn kanban_svg(kanban: &KanbanLayout, theme: &SvgTheme, out: &mut String) {
    for column in &kanban.columns {
        let color = quadrant_color(column.hue, theme);
        let panel_radius = 24.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{panel_radius:.1}\" fill=\"{}\" fill-opacity=\"0.08\" stroke=\"{}\" stroke-opacity=\"0.22\"/>",
            column.x,
            column.y,
            column.w,
            column.h,
            escape(color),
            escape(color)
        );
        let _ = writeln!(
            out,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
            column.dot_x,
            column.dot_y,
            column.dot_radius,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            column.title_x,
            column.title_y,
            column.title_size,
            escape(&theme.text),
            escape(&column.title)
        );
        kanban_chip_svg(&column.count, theme, out);
        for card in &column.cards {
            let card_radius = 12.0 * theme.appearance.corner_scale;
            if theme.appearance.shadows {
                let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
            }
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{card_radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.25\"/>",
                card.x,
                card.y,
                card.w,
                card.h,
                escape(&theme.surface),
                escape(color)
            );
            if theme.appearance.shadows {
                let _ = writeln!(out, "</g>");
            }
            for line in &card.lines {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                    line.x,
                    line.y,
                    line.size,
                    escape(&theme.text),
                    escape(&line.text)
                );
            }
            for chip in &card.chips {
                kanban_chip_svg(chip, theme, out);
            }
            for bar in &card.bars {
                let bar_color = if bar.lit {
                    quadrant_color(bar.hue, theme).to_owned()
                } else {
                    theme.border.clone()
                };
                let radius = bar.w * 0.5;
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
                    bar.x,
                    bar.y,
                    bar.w,
                    bar.h,
                    escape(&bar_color)
                );
            }
        }
    }
}

fn pie_slice_path(cx: f64, cy: f64, radius: f64, hole: f64, start: f64, end: f64) -> String {
    let sweep = end - start;
    if sweep >= std::f64::consts::TAU - 1e-6 {
        if hole <= 0.0 {
            return format!(
                "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} Z",
                cx - radius,
                cy,
                radius,
                radius,
                cx + radius,
                cy,
                radius,
                radius,
                cx - radius,
                cy
            );
        }
        return format!(
            "M {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} A {:.2} {:.2} 0 1 1 {:.2} {:.2} Z M {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} A {:.2} {:.2} 0 1 0 {:.2} {:.2} Z",
            cx - radius,
            cy,
            radius,
            radius,
            cx + radius,
            cy,
            radius,
            radius,
            cx - radius,
            cy,
            cx - hole,
            cy,
            hole,
            hole,
            cx + hole,
            cy,
            hole,
            hole,
            cx - hole,
            cy
        );
    }
    let outer_start = (cx + start.cos() * radius, cy + start.sin() * radius);
    let outer_end = (cx + end.cos() * radius, cy + end.sin() * radius);
    let large = i32::from(sweep > std::f64::consts::PI);
    if hole <= 0.0 {
        return format!(
            "M {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 {large} 1 {:.2} {:.2} Z",
            cx, cy, outer_start.0, outer_start.1, radius, radius, outer_end.0, outer_end.1
        );
    }
    let inner_start = (cx + start.cos() * hole, cy + start.sin() * hole);
    let inner_end = (cx + end.cos() * hole, cy + end.sin() * hole);
    format!(
        "M {:.2} {:.2} A {:.2} {:.2} 0 {large} 1 {:.2} {:.2} L {:.2} {:.2} A {:.2} {:.2} 0 {large} 0 {:.2} {:.2} Z",
        outer_start.0,
        outer_start.1,
        radius,
        radius,
        outer_end.0,
        outer_end.1,
        inner_end.0,
        inner_end.1,
        hole,
        hole,
        inner_start.0,
        inner_start.1
    )
}

fn pie_svg(pie: &PieLayout, theme: &SvgTheme, out: &mut String) {
    for slice in &pie.slices {
        if !slice.drawn {
            continue;
        }
        let cx = pie.center.x + slice.mid.cos() * slice.pull;
        let cy = pie.center.y + slice.mid.sin() * slice.pull;
        let color = quadrant_color(slice.hue, theme);
        let path = pie_slice_path(cx, cy, pie.radius, pie.hole, slice.start, slice.end);
        let stroke = if slice.pulled {
            theme.text.as_str()
        } else {
            theme.background.as_str()
        };
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"2\"/>",
            escape(color),
            escape(stroke)
        );
    }
    for slice in &pie.slices {
        if !slice.drawn {
            continue;
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            slice.label_x,
            slice.label_y,
            slice.label_size,
            escape(&theme.on_fill),
            escape(&slice.label_text)
        );
    }
    if pie.hole > 0.0 && pie.total > 0.0 {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
            pie.center.x,
            pie.center.y,
            theme.font_size * 1.6,
            escape(&theme.text),
            escape(&crate::layout::pie_number(pie.total))
        );
    }
    for item in &pie.legend {
        let color = quadrant_color(item.hue, theme);
        let radius = 3.0 * theme.appearance.corner_scale;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
            item.marker_x,
            item.marker_y,
            item.marker_size,
            item.marker_size,
            escape(color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
            item.text_x,
            item.text_y,
            item.text_size,
            escape(&theme.text),
            escape(&item.label)
        );
        if let Some(detail) = &item.detail {
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                item.detail_x,
                item.text_y,
                item.text_size,
                escape(&theme.muted),
                escape(detail)
            );
        }
    }
}

fn data_svg(data: &DataLayout, theme: &SvgTheme, out: &mut String) {
    let palette = [
        &theme.accent,
        &theme.info,
        &theme.warning,
        &theme.success,
        &theme.idea,
    ];
    let color = |hue: usize| palette[hue % palette.len()];
    for (index, link) in data.links.iter().enumerate() {
        if link.points.len() < 2 {
            continue;
        }
        let from_color = color(data.cards[link.from_card].hue);
        let to_color = color(data.cards[link.to_card].hue);
        let radius = 8.0 * theme.appearance.corner_scale;
        let path = path_data(&crate::connector_path(
            &link.points,
            theme.appearance.smooth_connectors,
            radius,
        ));
        let stroke = if theme.appearance.gradients {
            let gradient = format!("data-edge-{index}");
            let first = link.points[0];
            let last = *link.points.last().unwrap();
            let _ = writeln!(
                out,
                "<defs><linearGradient id=\"{gradient}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
                first.x,
                first.y,
                last.x,
                last.y,
                escape(from_color),
                escape(to_color)
            );
            format!("url(#{gradient})")
        } else {
            escape(from_color)
        };
        let width = 1.5 * theme.appearance.line_scale;
        let _ = writeln!(
            out,
            "<path d=\"{path}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\" stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
        );
        svg_arrowhead(
            out,
            *link.points.last().unwrap(),
            link.points[link.points.len() - 2],
            to_color,
            false,
            theme,
        );
    }
    for card in &data.cards {
        let card_color = color(card.hue);
        let radius = 8.0 * theme.appearance.corner_scale;
        if theme.appearance.shadows {
            let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
        }
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.65\" stroke-width=\"1\"/>",
            card.x,
            card.y,
            card.w,
            card.h,
            escape(&theme.surface),
            escape(card_color)
        );
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.18\" stroke=\"none\"/>",
            card.x,
            card.y,
            card.w,
            card.header_h,
            escape(card_color)
        );
        if theme.appearance.shadows {
            let _ = writeln!(out, "</g>");
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"700\" fill=\"{}\">{}</text>",
            card.x + 10.0 * theme.appearance.corner_scale.max(0.5),
            card.y + card.header_h / 2.0,
            escape(&theme.text),
            escape(&card.title)
        );
        for (index, row) in card.rows.iter().enumerate() {
            let mid = row.y + row.h / 2.0;
            if index > 0 {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    card.x + 1.0,
                    row.y,
                    card.x + card.w - 1.0,
                    row.y,
                    escape(&theme.border)
                );
            }
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                row.key_x,
                escape(&theme.text),
                escape(&row.key)
            );
            if !row.value.is_empty() {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{mid:.1}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                    row.value_x,
                    escape(&theme.muted),
                    escape(&row.value)
                );
            }
        }
    }
}

fn agentflow_color<'a>(kind: &str, theme: &'a SvgTheme) -> &'a str {
    match kind {
        "input" => &theme.info,
        "tool" => &theme.idea,
        "decision" => &theme.warning,
        "refdoc" => &theme.success,
        "action" => &theme.danger,
        "connector" => &theme.edge,
        "collapsed" => &theme.accent,
        _ => &theme.accent,
    }
}

fn agentflow_polygon(out: &mut String, points: &[(f64, f64)], color: &str) {
    let points = points
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        out,
        "<polygon points=\"{points}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{}\" stroke-opacity=\"0.75\" stroke-width=\"1\"/>",
        escape(color),
        escape(color)
    );
}

fn agentflow_node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    let kind = node
        .metadata
        .get("af_kind")
        .map(String::as_str)
        .unwrap_or("task");
    let color = agentflow_color(kind, theme);
    let stroke = escape(color);
    if theme.appearance.shadows {
        let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
    }
    match kind {
        "collapsed" => {
            let radius = AGENTFLOW_NODE_RADIUS * theme.appearance.corner_scale;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius}\" fill=\"{}\" fill-opacity=\"0.12\" stroke=\"{stroke}\" stroke-width=\"1\"/>",
                node.x, node.y, node.w, node.h, stroke
            );
        }
        "refdoc" => {
            let fold = AGENTFLOW_DOC_FOLD.min(node.w * 0.22).min(node.h * 0.28);
            let points = [
                (node.x, node.y),
                (node.x + node.w, node.y),
                (node.x + node.w, node.y + node.h - fold),
                (node.x + node.w - fold, node.y + node.h),
                (node.x, node.y + node.h),
            ];
            agentflow_polygon(out, &points, color);
            let _ = writeln!(
                out,
                "<polyline points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1\" stroke-linejoin=\"round\"/>",
                node.x + node.w - fold,
                node.y + node.h,
                node.x + node.w - fold,
                node.y + node.h - fold,
                node.x + node.w,
                node.y + node.h - fold
            );
        }
        _ => match node.shape {
            Shape::Diamond => {
                let points = [
                    (node.x + node.w / 2.0, node.y),
                    (node.x + node.w, node.y + node.h / 2.0),
                    (node.x + node.w / 2.0, node.y + node.h),
                    (node.x, node.y + node.h / 2.0),
                ];
                agentflow_polygon(out, &points, color);
            }
            Shape::Hexagon => {
                let inset = (node.h * 0.25).min(node.w * 0.2);
                let points = [
                    (node.x + inset, node.y),
                    (node.x + node.w - inset, node.y),
                    (node.x + node.w, node.y + node.h / 2.0),
                    (node.x + node.w - inset, node.y + node.h),
                    (node.x + inset, node.y + node.h),
                    (node.x, node.y + node.h / 2.0),
                ];
                agentflow_polygon(out, &points, color);
            }
            Shape::Parallelogram | Shape::ParallelogramAlt => {
                let skew = (node.h * 0.25).min(node.w * 0.2);
                let points = if node.shape == Shape::Parallelogram {
                    vec![
                        (node.x + skew, node.y),
                        (node.x + node.w, node.y),
                        (node.x + node.w - skew, node.y + node.h),
                        (node.x, node.y + node.h),
                    ]
                } else {
                    vec![
                        (node.x, node.y),
                        (node.x + node.w - skew, node.y),
                        (node.x + node.w, node.y + node.h),
                        (node.x + skew, node.y + node.h),
                    ]
                };
                agentflow_polygon(out, &points, color);
            }
            Shape::Cylinder => {
                let lip = (node.h * 0.16).clamp(5.0, 12.0);
                let _ = writeln!(
                    out,
                    "<path d=\"M {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} L {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} Z\" fill=\"{stroke}\" fill-opacity=\"0.16\" stroke=\"{stroke}\" stroke-opacity=\"0.75\" stroke-width=\"1\"/>",
                    node.x,
                    node.y + lip,
                    node.w / 2.0,
                    lip,
                    node.x + node.w,
                    node.y + lip,
                    node.x + node.w,
                    node.y + node.h - lip,
                    node.w / 2.0,
                    lip,
                    node.x,
                    node.y + node.h - lip
                );
            }
            _ => {
                let radius = (if matches!(
                    node.shape,
                    Shape::RoundRect | Shape::Subroutine | Shape::Rectangle
                ) {
                    AGENTFLOW_NODE_RADIUS
                } else {
                    4.0
                }) * theme.appearance.corner_scale;
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius}\" fill=\"{stroke}\" fill-opacity=\"0.16\" stroke=\"{stroke}\" stroke-opacity=\"0.75\" stroke-width=\"1\"/>",
                    node.x, node.y, node.w, node.h
                );
                if node.shape == Shape::Subroutine {
                    let inset = 8.0;
                    let _ = writeln!(
                        out,
                        "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"1\"/>",
                        node.x + inset,
                        node.y,
                        node.x + inset,
                        node.y + node.h,
                        node.x + node.w - inset,
                        node.y,
                        node.x + node.w - inset,
                        node.y + node.h
                    );
                }
            }
        },
    }
    if theme.appearance.shadows {
        let _ = writeln!(out, "</g>");
    }
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
        node.x + node.w / 2.0,
        node.y + node.h / 2.0,
        escape(&theme.text),
        escape(&node.label.replace('\n', " "))
    );
}

fn agentflow_edge_svg(
    edge: &RoutedEdge,
    theme: &SvgTheme,
    out: &mut String,
    from_color: &str,
    to_color: &str,
    index: usize,
) {
    if edge.points.len() < 2 {
        return;
    }
    let path = connector_svg_path(edge, theme);
    let failure = edge.end == End::Cross;
    let reference = edge.style == crate::EdgeStyle::Dotted;
    let width = (if failure {
        AGENTFLOW_FAILURE
    } else if reference {
        AGENTFLOW_REFERENCE
    } else {
        AGENTFLOW_EDGE
    }) * theme.appearance.line_scale;
    let dash = if reference {
        " stroke-dasharray=\"5 4\""
    } else {
        ""
    };
    let stroke = if theme.appearance.gradients {
        let gradient = format!("af-edge-{index}");
        let first = edge.points[0];
        let last = *edge.points.last().unwrap();
        let _ = writeln!(
            out,
            "<defs><linearGradient id=\"{gradient}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
            first.x,
            first.y,
            last.x,
            last.y,
            escape(from_color),
            escape(to_color)
        );
        format!("url(#{gradient})")
    } else {
        escape(from_color)
    };
    let _ = writeln!(
        out,
        "<path d=\"{path}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"{dash} stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
    );
    let end = *edge.points.last().unwrap();
    match edge.end {
        End::Arrow => {
            let prev = edge.points[edge.points.len() - 2];
            svg_arrowhead(out, end, prev, from_color, false, theme);
        }
        End::Triangle => {
            let prev = edge.points[edge.points.len() - 2];
            svg_arrowhead(out, end, prev, from_color, true, theme);
        }
        End::Circle => {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\"/>",
                end.x,
                end.y,
                4.0 * theme.appearance.line_scale,
                escape(&theme.background),
                escape(from_color)
            );
        }
        End::Cross => {
            let prev = edge.points[edge.points.len() - 2];
            let (dx, dy) = (end.x - prev.x, end.y - prev.y);
            let length = dx.hypot(dy).max(0.001);
            let gap = 6.0;
            let cx = end.x - dx / length * gap;
            let cy = end.y - dy / length * gap;
            let mark = 4.0 * theme.appearance.line_scale;
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
                cx - mark,
                cy - mark,
                cx + mark,
                cy + mark,
                cx - mark,
                cy + mark,
                cx + mark,
                cy - mark,
                escape(&theme.danger),
                AGENTFLOW_EDGE * theme.appearance.line_scale
            );
        }
        End::Diamond => {
            let prev = edge.points[edge.points.len() - 2];
            svg_diamond_marker(out, end, prev, from_color, theme);
        }
        End::None => {}
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        let font = (theme.font_size - 1.0).max(8.0);
        let chip_w = (label.chars().count() as f64 * font * 0.62 + theme.font_size * 1.4)
            .max(theme.font_size * 2.2);
        let chip_h = theme.font_size * 1.6;
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{chip_w:.1}\" height=\"{chip_h:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-opacity=\"0.55\" stroke-width=\"1\"/>",
            at.x - chip_w / 2.0,
            at.y - chip_h / 2.0,
            escape(&theme.surface),
            escape(from_color)
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{font:.1}\" fill=\"{}\">{}</text>",
            at.x,
            at.y,
            escape(&theme.text),
            escape(label)
        );
    }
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

fn requirement_risk_hue(risk: &str) -> usize {
    match risk.trim().to_ascii_lowercase().as_str() {
        "low" => 3,
        "medium" => 2,
        _ => 5,
    }
}

fn requirement_node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    let font = theme.font_size;
    let kind = node
        .metadata
        .get("req_kind")
        .map_or("requirement", String::as_str);
    let hue = node
        .metadata
        .get("req_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or_else(|| requirement_kind_hue(kind));
    let stroke_hue = node
        .metadata
        .get("req_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(hue);
    let color = quadrant_color(hue, theme);
    let stroke = quadrant_color(stroke_hue, theme);
    let kind_size = font * 0.78;
    let field_size = font * 0.82;
    let pad_x = font * 0.8;
    let pad_y = font * 0.65;
    let header_h = kind_size * 1.45;
    let name_h = font * 1.35;
    let line_h = font * 1.25;
    let radius = 12.0 * theme.appearance.corner_scale;
    if theme.appearance.shadows {
        let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
    }
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{stroke}\" stroke-opacity=\"0.7\"/>",
        node.x,
        node.y,
        node.w,
        node.h,
        escape(&theme.surface)
    );
    if theme.appearance.shadows {
        let _ = writeln!(out, "</g>");
    }
    let header = format!("<{kind}>");
    let chip_w = header.chars().count() as f64 * kind_size * 0.6 + font * 0.7;
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{chip_w:.1}\" height=\"{header_h:.1}\" rx=\"{:.1}\" fill=\"{}\" fill-opacity=\"0.16\"/>",
        node.x + pad_x,
        node.y + pad_y,
        (header_h * 0.45 * theme.appearance.corner_scale).max(2.0),
        escape(color)
    );
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{kind_size:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        node.x + pad_x + font * 0.35,
        node.y + pad_y + header_h / 2.0,
        escape(color),
        escape(&header)
    );
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{font:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        node.x + pad_x,
        node.y + pad_y + header_h + name_h / 2.0,
        escape(&theme.text),
        escape(&node.label.replace('\n', " "))
    );
    let fields = node.metadata.get("req_lines").map_or("", String::as_str);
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
        .map(|(key, _)| key.chars().count() as f64 * field_size * 0.6)
        .fold(0.0, f64::max);
    let fields_top = node.y + pad_y + header_h + name_h + font * 0.45;
    let _ = writeln!(
        out,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.6\"/>",
        node.x + pad_x,
        fields_top - font * 0.22,
        node.x + node.w - pad_x,
        fields_top - font * 0.22,
        escape(&theme.border)
    );
    let risk = node.metadata.get("req_risk").map_or("", String::as_str);
    for (index, (key, value)) in lines.iter().enumerate() {
        let y = fields_top + line_h * (index as f64 + 0.5);
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{y:.1}\" dominant-baseline=\"middle\" font-size=\"{field_size:.1}\" fill=\"{}\">{}</text>",
            node.x + pad_x,
            escape(&theme.muted),
            escape(key)
        );
        let value_color = if *key == "risk" {
            quadrant_color(requirement_risk_hue(risk), theme).to_owned()
        } else {
            theme.text.clone()
        };
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{y:.1}\" dominant-baseline=\"middle\" font-size=\"{field_size:.1}\" fill=\"{}\">{}</text>",
            node.x + pad_x + key_w + font * 0.5,
            escape(&value_color),
            escape(value)
        );
    }
}

fn c4_node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    let font = theme.font_size;
    let stereo_size = font * 0.72;
    let name_size = font * 1.05;
    let meta_size = font * 0.82;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let hue = node
        .metadata
        .get("c4_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(0);
    let stroke_hue = node
        .metadata
        .get("c4_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(hue);
    let color = quadrant_color(hue, theme);
    let stroke = quadrant_color(stroke_hue, theme);
    let radius = 12.0 * theme.appearance.corner_scale;
    if theme.appearance.shadows {
        let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
    }
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
        node.x,
        node.y,
        node.w,
        node.h,
        escape(&theme.surface)
    );
    if theme.appearance.shadows {
        let _ = writeln!(out, "</g>");
    }
    let left = node.x + pad_x;
    let mut y = node.y + pad_y;
    let stereotype = node
        .metadata
        .get("c4_stereotype")
        .map_or("", String::as_str);
    let _ = writeln!(
        out,
        "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{stereo_size:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        y + stereo_size * 0.6,
        escape(color),
        escape(stereotype)
    );
    y += stereo_size * 1.45;
    let name = node
        .metadata
        .get("c4_name")
        .map_or(node.label.as_str(), String::as_str);
    let _ = writeln!(
        out,
        "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{name_size:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        y + name_size * 0.55,
        escape(&theme.text),
        escape(name)
    );
    y += name_size * 1.35;
    if let Some(tech) = node.metadata.get("c4_tech") {
        y += font * 0.28;
        let _ = writeln!(
            out,
            "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{meta_size:.1}\" fill=\"{}\">[{}]</text>",
            y + meta_size * 0.55,
            escape(&theme.muted),
            escape(tech)
        );
        y += meta_size * 1.25;
    }
    if let Some(descr) = node.metadata.get("c4_descr") {
        let _ = writeln!(
            out,
            "<line x1=\"{left:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.6\"/>",
            y + font * 0.25,
            node.x + node.w - pad_x,
            y + font * 0.25,
            escape(&theme.border)
        );
        y += font * 0.7;
        let _ = writeln!(
            out,
            "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{meta_size:.1}\" fill=\"{}\">{}</text>",
            y + meta_size * 0.6,
            escape(&theme.text),
            escape(descr)
        );
    }
}

fn class_node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    let font = theme.font_size;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let name_size = font * 1.05;
    let kind_size = font * 0.75;
    let row_size = font * 0.82;
    let line_h = font * 1.35;
    let hue = node
        .metadata
        .get("cls_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(0);
    let stroke_hue = node
        .metadata
        .get("cls_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(hue);
    let color = quadrant_color(hue, theme);
    let stroke = quadrant_color(stroke_hue, theme);
    let radius = 12.0 * theme.appearance.corner_scale;
    if theme.appearance.shadows {
        let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
    }
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
        node.x,
        node.y,
        node.w,
        node.h,
        escape(&theme.surface)
    );
    if theme.appearance.shadows {
        let _ = writeln!(out, "</g>");
    }
    let left = node.x + pad_x;
    let mut y = node.y + pad_y;
    if let Some(stereotype) = node.metadata.get("cls_stereotype") {
        let _ = writeln!(
            out,
            "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{kind_size:.1}\" font-weight=\"500\" fill=\"{}\">&lt;&lt;{}&gt;&gt;</text>",
            y + kind_size * 0.6,
            escape(color),
            escape(stereotype)
        );
        y += kind_size * 1.35;
    }
    let name = node
        .metadata
        .get("cls_name")
        .map_or(node.label.as_str(), String::as_str);
    let _ = writeln!(
        out,
        "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{name_size:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        y + name_size * 0.65,
        escape(&theme.text),
        escape(name)
    );
    y += name_size * 1.35;
    for key in ["cls_attrs", "cls_methods"] {
        let Some(text) = node.metadata.get(key) else {
            continue;
        };
        let lines: Vec<&str> = text.lines().filter(|line| !line.is_empty()).collect();
        if lines.is_empty() {
            continue;
        }
        let _ = writeln!(
            out,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.6\"/>",
            node.x,
            y + font * 0.22,
            node.x + node.w,
            y + font * 0.22,
            escape(&theme.border)
        );
        y += font * 0.45;
        for line in lines {
            let _ = writeln!(
                out,
                "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{row_size:.1}\" fill=\"{}\">{}</text>",
                y + line_h * 0.5,
                escape(&theme.text),
                escape(line)
            );
            y += line_h;
        }
        y += pad_y * 0.5;
    }
}

fn er_node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    let font = theme.font_size;
    let pad_x = font * 0.85;
    let pad_y = font * 0.7;
    let name_size = font * 1.05;
    let row_size = font * 0.82;
    let line_h = font * 1.35;
    let hue = node
        .metadata
        .get("er_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(0);
    let color = quadrant_color(hue, theme);
    let radius = 12.0 * theme.appearance.corner_scale;
    if theme.appearance.shadows {
        let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
    }
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{}\"/>",
        node.x,
        node.y,
        node.w,
        node.h,
        escape(&theme.surface),
        escape(color)
    );
    if theme.appearance.shadows {
        let _ = writeln!(out, "</g>");
    }
    let left = node.x + pad_x;
    let mut y = node.y + pad_y;
    let name = node
        .metadata
        .get("er_name")
        .map_or(node.label.as_str(), String::as_str);
    let _ = writeln!(
        out,
        "<text x=\"{left:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-size=\"{name_size:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
        y + name_size * 0.65,
        escape(&theme.text),
        escape(name)
    );
    y += name_size * 1.35;
    let rows: Vec<(&str, &str)> = node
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
    let _ = writeln!(
        out,
        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-opacity=\"0.6\"/>",
        node.x,
        y + font * 0.22,
        node.x + node.w,
        y + font * 0.22,
        escape(&theme.border)
    );
    y += font * 0.45;
    let kind_width = rows
        .iter()
        .map(|(kind, _)| kind.chars().count() as f64 * row_size * 0.62)
        .fold(0.0, f64::max);
    for (kind, attr) in rows {
        let line_y = y + line_h * 0.5;
        if !kind.is_empty() {
            let _ = writeln!(
                out,
                "<text x=\"{left:.1}\" y=\"{line_y:.1}\" dominant-baseline=\"middle\" font-size=\"{row_size:.1}\" fill=\"{}\">{}</text>",
                escape(color),
                escape(kind)
            );
        }
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{line_y:.1}\" dominant-baseline=\"middle\" font-size=\"{row_size:.1}\" fill=\"{}\">{}</text>",
            left + kind_width + font * 0.5,
            escape(&theme.text),
            escape(attr)
        );
        y += line_h;
    }
}

fn state_node_svg(node: &PlacedNode, kind: &str, theme: &SvgTheme, out: &mut String) {
    let hue = node
        .metadata
        .get("st_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(0);
    let stroke_hue = node
        .metadata
        .get("st_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .unwrap_or(hue);
    let color = quadrant_color(hue, theme);
    let stroke = quadrant_color(stroke_hue, theme);
    let cx = node.x + node.w * 0.5;
    let cy = node.y + node.h * 0.5;
    match kind {
        "start" => {
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                node.w.min(node.h) * 0.5,
                escape(color)
            );
        }
        "end" => {
            let r = node.w.min(node.h) * 0.5;
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{}\" stroke=\"{stroke}\" stroke-width=\"1.8\"/>",
                escape(&theme.background)
            );
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                r * 0.45,
                escape(color)
            );
        }
        "choice" => {
            let points = [
                (cx, node.y),
                (node.x + node.w, cy),
                (cx, node.y + node.h),
                (node.x, cy),
            ]
            .iter()
            .map(|(x, y)| format!("{x:.1},{y:.1}"))
            .collect::<Vec<_>>()
            .join(" ");
            let _ = writeln!(
                out,
                "<polygon points=\"{points}\" fill=\"{}\" fill-opacity=\"0.16\" stroke=\"{stroke}\" stroke-opacity=\"0.85\"/>",
                escape(color)
            );
        }
        "fork" | "join" => {
            let radius = 2.0 * theme.appearance.corner_scale;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\"/>",
                node.x,
                node.y,
                node.w,
                node.h,
                escape(&theme.accent)
            );
        }
        "note" => {
            let radius = 8.0 * theme.appearance.corner_scale;
            let warning = escape(&theme.warning);
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{warning}\" fill-opacity=\"0.12\"/>",
                node.x, node.y, node.w, node.h
            );
            let text = node.label.replace('\n', " ");
            let _ = writeln!(
                out,
                "<text x=\"{cx:.1}\" y=\"{cy:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" fill=\"{}\">{}</text>",
                theme.font_size * 0.92,
                escape(&theme.text),
                escape(&text)
            );
        }
        _ => {
            let radius = 12.0 * theme.appearance.corner_scale;
            if theme.appearance.shadows {
                let _ = writeln!(out, "<g filter=\"url(#mm-shadow)\">");
            }
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" fill-opacity=\"0.14\" stroke=\"{stroke}\"/>",
                node.x,
                node.y,
                node.w,
                node.h,
                escape(color)
            );
            if theme.appearance.shadows {
                let _ = writeln!(out, "</g>");
            }
            let text = node.label.replace('\n', " ");
            let _ = writeln!(
                out,
                "<text x=\"{cx:.1}\" y=\"{cy:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-size=\"{:.1}\" font-weight=\"700\" fill=\"{}\">{}</text>",
                theme.font_size,
                escape(color),
                escape(&text)
            );
        }
    }
}

fn node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    if let Some(kind) = node.metadata.get("uc_kind") {
        usecase_node_svg(node, kind, theme, out);
        return;
    }
    if node.metadata.contains_key("req_kind") {
        requirement_node_svg(node, theme, out);
        return;
    }
    if node.metadata.contains_key("c4_stereotype") {
        c4_node_svg(node, theme, out);
        return;
    }
    if node.metadata.contains_key("cls_kind") {
        class_node_svg(node, theme, out);
        return;
    }
    if let Some(kind) = node.metadata.get("st_kind") {
        state_node_svg(node, kind, theme, out);
        return;
    }
    if node.metadata.contains_key("er_kind") {
        er_node_svg(node, theme, out);
        return;
    }
    let fill = if matches!(node.shape, Shape::Diamond | Shape::Hexagon) {
        &theme.surface_alt
    } else {
        &theme.surface
    };
    let node_color = svg_node_color(node, theme);
    let stroke_color = node
        .metadata
        .get("style_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map(|hue| quadrant_color(hue, theme).to_owned());
    let stroke = escape(stroke_color.as_deref().unwrap_or(node_color));
    match node.shape {
        Shape::Circle | Shape::DoubleCircle => {
            let (cx, cy, r) = (
                node.x + node.w / 2.0,
                node.y + node.h / 2.0,
                node.w.min(node.h) / 2.0,
            );
            let _ = writeln!(
                out,
                "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{r:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
                escape(fill)
            );
            if node.shape == Shape::DoubleCircle {
                let _ = writeln!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{stroke}\"/>",
                    (r - 4.0).max(1.0)
                );
            }
        }
        Shape::Ellipse => {
            let _ = writeln!(
                out,
                "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
                node.x + node.w / 2.0,
                node.y + node.h / 2.0,
                node.w / 2.0,
                node.h / 2.0,
                escape(fill)
            );
        }
        Shape::Diamond => {
            let points = [
                (node.x + node.w / 2.0, node.y),
                (node.x + node.w, node.y + node.h / 2.0),
                (node.x + node.w / 2.0, node.y + node.h),
                (node.x, node.y + node.h / 2.0),
            ];
            polygon(out, &points, fill, &stroke);
        }
        Shape::Hexagon => {
            let inset = (node.h * 0.25).min(node.w * 0.2);
            let points = [
                (node.x + inset, node.y),
                (node.x + node.w - inset, node.y),
                (node.x + node.w, node.y + node.h / 2.0),
                (node.x + node.w - inset, node.y + node.h),
                (node.x + inset, node.y + node.h),
                (node.x, node.y + node.h / 2.0),
            ];
            polygon(out, &points, fill, &stroke);
        }
        Shape::Parallelogram
        | Shape::ParallelogramAlt
        | Shape::Trapezoid
        | Shape::TrapezoidAlt
        | Shape::Asymmetric => {
            let skew = (node.h * 0.25).min(node.w * 0.2);
            let points: Vec<(f64, f64)> = match node.shape {
                Shape::Parallelogram => vec![
                    (node.x + skew, node.y),
                    (node.x + node.w, node.y),
                    (node.x + node.w - skew, node.y + node.h),
                    (node.x, node.y + node.h),
                ],
                Shape::ParallelogramAlt => vec![
                    (node.x, node.y),
                    (node.x + node.w - skew, node.y),
                    (node.x + node.w, node.y + node.h),
                    (node.x + skew, node.y + node.h),
                ],
                Shape::Trapezoid => vec![
                    (node.x + skew, node.y),
                    (node.x + node.w - skew, node.y),
                    (node.x + node.w, node.y + node.h),
                    (node.x, node.y + node.h),
                ],
                Shape::TrapezoidAlt => vec![
                    (node.x, node.y),
                    (node.x + node.w, node.y),
                    (node.x + node.w - skew, node.y + node.h),
                    (node.x + skew, node.y + node.h),
                ],
                _ => vec![
                    (node.x, node.y),
                    (node.x + node.w, node.y),
                    (node.x + node.w, node.y + node.h),
                    (node.x, node.y + node.h),
                    (node.x + skew, node.y + node.h / 2.0),
                ],
            };
            polygon(out, &points, fill, &stroke);
        }
        Shape::Stadium => {
            let r = node.h / 2.0;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{r:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
                node.x,
                node.y,
                node.w,
                node.h,
                escape(fill)
            );
        }
        Shape::Triangle => {
            let points = [
                (node.x + node.w / 2.0, node.y),
                (node.x + node.w, node.y + node.h),
                (node.x, node.y + node.h),
            ];
            polygon(out, &points, fill, &stroke);
        }
        Shape::Text => {}
        Shape::Cylinder => {
            let lip = (node.h * 0.16).clamp(5.0, 12.0);
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} L {:.1} {:.1} A {:.1} {:.1} 0 0 1 {:.1} {:.1} Z\" fill=\"{}\" stroke=\"{stroke}\"/>",
                node.x,
                node.y + lip,
                node.w / 2.0,
                lip,
                node.x + node.w,
                node.y + lip,
                node.x + node.w,
                node.y + node.h - lip,
                node.w / 2.0,
                lip,
                node.x,
                node.y + node.h - lip,
                escape(fill)
            );
        }
        _ => {
            let radius = (if node.shape == Shape::RoundRect || node.shape == Shape::Subroutine {
                8.0
            } else {
                4.0
            }) * theme.appearance.corner_scale;
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"{radius:.1}\" fill=\"{}\" stroke=\"{stroke}\"/>",
                node.x,
                node.y,
                node.w,
                node.h,
                escape(fill)
            );
        }
    }
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
        node.x + node.w / 2.0,
        node.y + node.h / 2.0,
        escape(node_color),
        escape(&node.label.replace('\n', " "))
    );
}

fn polygon(out: &mut String, points: &[(f64, f64)], fill: &str, stroke: &str) {
    let points = points
        .iter()
        .map(|(x, y)| format!("{x:.1},{y:.1}"))
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        out,
        "<polygon points=\"{points}\" fill=\"{}\" stroke=\"{stroke}\"/>",
        escape(fill)
    );
}

fn svg_diamond_marker(out: &mut String, tip: Point, from: Point, color: &str, theme: &SvgTheme) {
    let (dx, dy) = (tip.x - from.x, tip.y - from.y);
    let length = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let (px, py) = (-uy, ux);
    let size = (theme.font_size * 0.85).max(8.0) * theme.appearance.line_scale;
    let half = size * 0.36;
    let back = (tip.x - ux * size, tip.y - uy * size);
    let mid = (tip.x - ux * size * 0.5, tip.y - uy * size * 0.5);
    let left = (mid.0 + px * half, mid.1 + py * half);
    let right = (mid.0 - px * half, mid.1 - py * half);
    let _ = writeln!(
        out,
        "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{}\" data-marker=\"diamond\"/>",
        tip.x,
        tip.y,
        left.0,
        left.1,
        back.0,
        back.1,
        right.0,
        right.1,
        escape(color)
    );
}

fn svg_arrowhead(
    out: &mut String,
    tip: Point,
    from: Point,
    color: &str,
    hollow: bool,
    theme: &SvgTheme,
) {
    let (dx, dy) = (tip.x - from.x, tip.y - from.y);
    let length = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let back = AGENTFLOW_ARROW_HEAD;
    let side = back * if hollow { 0.55 } else { AGENTFLOW_ARROW_SIDE };
    let base_x = tip.x - ux * back;
    let base_y = tip.y - uy * back;
    let a = (base_x - uy * side, base_y + ux * side);
    let b = (base_x + uy * side, base_y - ux * side);
    let _ = writeln!(
        out,
        "<polygon points=\"{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        tip.x,
        tip.y,
        a.0,
        a.1,
        b.0,
        b.1,
        if hollow {
            escape(&theme.background)
        } else {
            escape(color)
        },
        if hollow {
            escape(color)
        } else {
            "none".to_owned()
        }
    );
}

fn er_marker_svg(
    out: &mut String,
    tip: Point,
    toward: Point,
    token: &str,
    color: &str,
    theme: &SvgTheme,
) {
    let (dx, dy) = (toward.x - tip.x, toward.y - tip.y);
    let length = dx.hypot(dy).max(0.001);
    let (ux, uy) = (dx / length, dy / length);
    let (px, py) = (-uy, ux);
    let step = 4.0 * theme.appearance.line_scale;
    let at = |along: f64, side: f64| {
        (
            tip.x + ux * along + px * side,
            tip.y + uy * along + py * side,
        )
    };
    let width = 1.4 * theme.appearance.line_scale;
    let bars = token.chars().filter(|ch| *ch == '|').count();
    for index in 0..bars {
        let along = step * (1.4 + index as f64 * 0.9);
        let (x1, y1) = at(along, -step);
        let (x2, y2) = at(along, step);
        let _ = writeln!(
            out,
            "<line x1=\"{x1:.1}\" y1=\"{y1:.1}\" x2=\"{x2:.1}\" y2=\"{y2:.1}\" stroke=\"{}\" stroke-width=\"{width:.2}\"/>",
            escape(color)
        );
    }
    if token.contains('o') {
        let (cx, cy) = at(step * 1.4, 0.0);
        let _ = writeln!(
            out,
            "<circle cx=\"{cx:.1}\" cy=\"{cy:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{width:.2}\"/>",
            step * 0.55,
            escape(&theme.background),
            escape(color)
        );
    }
    if token.contains('{') || token.contains('}') {
        let (bx, by) = at(step * 2.4, 0.0);
        for side in [-step * 1.2, 0.0, step * 1.2] {
            let (ex, ey) = at(0.0, side);
            let _ = writeln!(
                out,
                "<line x1=\"{bx:.1}\" y1=\"{by:.1}\" x2=\"{ex:.1}\" y2=\"{ey:.1}\" stroke=\"{}\" stroke-width=\"{width:.2}\"/>",
                escape(color)
            );
        }
    }
}

fn edge_svg(
    edge: &RoutedEdge,
    theme: &SvgTheme,
    out: &mut String,
    from_color: &str,
    to_color: &str,
    index: usize,
) {
    if edge.points.len() < 2 || edge.style == crate::EdgeStyle::Invisible {
        return;
    }
    let path = connector_svg_path(edge, theme);
    let dash = if edge.style == crate::EdgeStyle::Dotted {
        " stroke-dasharray=\"5 4\""
    } else {
        ""
    };
    let width = (if edge.style == crate::EdgeStyle::Thick {
        2.5
    } else {
        1.5
    }) * theme.appearance.line_scale;
    let line_override = edge
        .metadata
        .get("c4_line_hue")
        .or_else(|| edge.metadata.get("line_hue"))
        .and_then(|value| value.parse::<usize>().ok())
        .map(|hue| quadrant_color(hue, theme).to_owned());
    let line_color = line_override.as_deref().unwrap_or(from_color);
    let stroke = if line_override.is_none() && theme.appearance.gradients {
        let gradient = format!("edge-{index}");
        let first = edge.points[0];
        let last = *edge.points.last().unwrap();
        let _ = writeln!(
            out,
            "<defs><linearGradient id=\"{gradient}\" gradientUnits=\"userSpaceOnUse\" x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\"><stop offset=\"0\" stop-color=\"{}\"/><stop offset=\"1\" stop-color=\"{}\"/></linearGradient></defs>",
            first.x,
            first.y,
            last.x,
            last.y,
            escape(from_color),
            escape(to_color)
        );
        format!("url(#{gradient})")
    } else {
        escape(line_color)
    };
    let _ = writeln!(
        out,
        "<path d=\"{path}\" fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{width:.2}\"{dash} stroke-linejoin=\"round\" stroke-linecap=\"round\"/>"
    );
    let end = *edge.points.last().unwrap();
    match edge.start {
        End::Arrow => svg_arrowhead(
            out,
            edge.points[0],
            edge.points[1],
            line_color,
            false,
            theme,
        ),
        End::Triangle => {
            svg_arrowhead(out, edge.points[0], edge.points[1], line_color, true, theme)
        }
        End::Circle => {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\"/>",
                edge.points[0].x,
                edge.points[0].y,
                4.0 * theme.appearance.line_scale,
                escape(&theme.background),
                escape(line_color)
            );
        }
        End::Cross => {
            let mark = 4.0 * theme.appearance.line_scale;
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
                edge.points[0].x - mark,
                edge.points[0].y - mark,
                edge.points[0].x + mark,
                edge.points[0].y + mark,
                edge.points[0].x - mark,
                edge.points[0].y + mark,
                edge.points[0].x + mark,
                edge.points[0].y - mark,
                escape(line_color),
                1.5 * theme.appearance.line_scale
            );
        }
        End::Diamond => svg_diamond_marker(out, edge.points[0], edge.points[1], line_color, theme),
        End::None => {}
    }
    match edge.end {
        End::Arrow => svg_arrowhead(
            out,
            end,
            edge.points[edge.points.len() - 2],
            line_color,
            false,
            theme,
        ),
        End::Triangle => svg_arrowhead(
            out,
            end,
            edge.points[edge.points.len() - 2],
            line_color,
            true,
            theme,
        ),
        End::Circle => {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\"/>",
                end.x,
                end.y,
                4.0 * theme.appearance.line_scale,
                escape(&theme.background),
                escape(line_color)
            );
        }
        End::Cross => {
            let mark = 4.0 * theme.appearance.line_scale;
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" stroke=\"{}\" stroke-width=\"{:.2}\"/>",
                end.x - mark,
                end.y - mark,
                end.x + mark,
                end.y + mark,
                end.x - mark,
                end.y + mark,
                end.x + mark,
                end.y - mark,
                escape(line_color),
                1.5 * theme.appearance.line_scale
            );
        }
        End::Diamond => svg_diamond_marker(
            out,
            end,
            edge.points[edge.points.len() - 2],
            line_color,
            theme,
        ),
        End::None => {}
    }
    if let Some(token) = edge.metadata.get("er_from") {
        er_marker_svg(
            out,
            edge.points[0],
            edge.points[1],
            token,
            line_color,
            theme,
        );
    }
    if let Some(token) = edge.metadata.get("er_to") {
        let last = edge.points.len() - 1;
        er_marker_svg(
            out,
            edge.points[last],
            edge.points[last - 1],
            token,
            line_color,
            theme,
        );
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        let label_color = edge
            .metadata
            .get("c4_text_hue")
            .and_then(|value| value.parse::<usize>().ok())
            .map(|hue| quadrant_color(hue, theme).to_owned());
        let label_color = label_color.as_deref().unwrap_or(&theme.muted);
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-size=\"{:.1}\">{}</text>",
            at.x,
            at.y - 6.0,
            escape(label_color),
            theme.font_size - 3.0,
            escape(label)
        );
    }
}

fn usecase_node_svg(node: &PlacedNode, kind: &str, theme: &SvgTheme, out: &mut String) {
    let rect = (node.x, node.y, node.w, node.h);
    let center = (node.x + node.w / 2.0, node.y + node.h / 2.0);
    let hue_color = svg_node_color(node, theme);
    let stroke_color = node
        .metadata
        .get("uc_stroke_hue")
        .and_then(|hue| hue.parse::<usize>().ok())
        .map_or(hue_color, |hue| quadrant_color(hue, theme));
    let stereotype = node.metadata.get("uc_stereotype");
    let business = node
        .metadata
        .get("uc_business")
        .is_some_and(|value| value == "true");
    match kind {
        "actor" => {
            let label_h = theme.font_size * 1.4
                + if stereotype.is_some() {
                    theme.font_size * 1.2
                } else {
                    0.0
                };
            let glyph_h = (node.h - label_h - 4.0).max(16.0);
            let cx = center.0;
            let actor_type = node
                .metadata
                .get("uc_actor")
                .map(String::as_str)
                .unwrap_or_else(|| {
                    if node.metadata.contains_key("uc_icon") {
                        "icon"
                    } else {
                        "normal"
                    }
                });
            match actor_type {
                "icon" => {
                    let frame = glyph_h * 0.45;
                    let fx = cx - frame / 2.0;
                    let fy = node.y + (glyph_h - frame) / 2.0;
                    let _ = writeln!(
                        out,
                        "<rect x=\"{fx:.1}\" y=\"{fy:.1}\" width=\"{frame:.1}\" height=\"{frame:.1}\" rx=\"4\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                        escape(&theme.surface_alt),
                        escape(stroke_color)
                    );
                    if let Some(icon) = node.metadata.get("uc_icon") {
                        let glyph = crate::icon_glyph(icon);
                        if glyph != IconGlyph::Unknown {
                            icon_glyph_svg(
                                glyph,
                                cx,
                                fy + frame / 2.0,
                                frame * 0.62,
                                stroke_color,
                                out,
                            );
                        }
                    }
                }
                "awesome" => {
                    let scale = glyph_h / 64.0;
                    let map = |x: f64, y: f64| (cx + x * scale, node.y + (y + 34.0) * scale);
                    let (head_x, head_y) = map(0.0, -21.0);
                    let _ = writeln!(
                        out,
                        "<circle cx=\"{head_x:.1}\" cy=\"{head_y:.1}\" r=\"{:.1}\" fill=\"{}\"/>",
                        13.0 * scale,
                        escape(hue_color)
                    );
                    let silhouette = [
                        (-24.0, 25.0),
                        (-22.0, 15.0),
                        (-17.0, 7.0),
                        (-11.0, 2.0),
                        (-5.0, -1.0),
                        (0.0, -3.0),
                        (5.0, -1.0),
                        (11.0, 2.0),
                        (17.0, 7.0),
                        (22.0, 15.0),
                        (24.0, 25.0),
                        (24.0, 27.0),
                        (22.0, 30.0),
                        (18.0, 30.0),
                        (-18.0, 30.0),
                        (-22.0, 30.0),
                        (-24.0, 27.0),
                    ]
                    .map(|(x, y)| map(x, y));
                    polygon(out, &silhouette, hue_color, "none");
                }
                "hollow" => {
                    let scale = glyph_h / 60.0;
                    let map = |x: f64, y: f64| (cx + x * scale, node.y + (y + 32.0) * scale);
                    let (head_x, head_y) = map(0.0, -23.0);
                    let _ = writeln!(
                        out,
                        "<circle cx=\"{head_x:.1}\" cy=\"{head_y:.1}\" r=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                        9.0 * scale,
                        escape(&theme.surface),
                        escape(stroke_color)
                    );
                    let body = [
                        (-22.0, -10.0),
                        (22.0, -10.0),
                        (22.0, 0.0),
                        (6.0, 0.0),
                        (22.0, 17.0),
                        (13.0, 28.0),
                        (0.0, 13.0),
                        (-13.0, 28.0),
                        (-22.0, 17.0),
                        (-6.0, 0.0),
                        (-22.0, 0.0),
                    ]
                    .map(|(x, y)| map(x, y));
                    polygon(out, &body, &theme.surface, stroke_color);
                }
                _ => {
                    let head_r = glyph_h * 0.13;
                    let head_y = node.y + glyph_h * 0.22;
                    let _ = writeln!(
                        out,
                        "<circle cx=\"{cx:.1}\" cy=\"{head_y:.1}\" r=\"{head_r:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                        escape(hue_color),
                        escape(stroke_color)
                    );
                    let stroke = escape(stroke_color);
                    let body = (node.y + glyph_h * 0.35, node.y + glyph_h * 0.68);
                    let _ = writeln!(
                        out,
                        "<line x1=\"{cx:.1}\" y1=\"{:.1}\" x2=\"{cx:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.5\"/>",
                        body.0, body.1
                    );
                    let arms = (node.y + glyph_h * 0.47, glyph_h * 0.25);
                    let _ = writeln!(
                        out,
                        "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.5\"/>",
                        cx - arms.1,
                        arms.0,
                        cx + arms.1,
                        arms.0
                    );
                    let _ = writeln!(
                        out,
                        "<line x1=\"{cx:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.5\"/>",
                        body.1,
                        cx - glyph_h * 0.2,
                        node.y + glyph_h * 0.98
                    );
                    let _ = writeln!(
                        out,
                        "<line x1=\"{cx:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{stroke}\" stroke-width=\"1.5\"/>",
                        body.1,
                        cx + glyph_h * 0.2,
                        node.y + glyph_h * 0.98
                    );
                }
            }
            if business {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                    cx - glyph_h * 0.28,
                    node.y + glyph_h * 0.85,
                    cx + glyph_h * 0.28,
                    node.y + glyph_h * 0.15,
                    escape(stroke_color)
                );
            }
            let bottom = node.y + node.h - 4.0;
            let label_h = label_h
                - if stereotype.is_some() {
                    theme.font_size * 1.2
                } else {
                    0.0
                };
            if let Some(text) = stereotype {
                let _ = writeln!(
                    out,
                    "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"{:.1}\" fill=\"{}\">&lt;&lt;{}&gt;&gt;</text>",
                    bottom - label_h - 2.0,
                    (theme.font_size - 2.0).max(8.0),
                    escape(&theme.muted),
                    escape(text)
                );
            }
            let _ = writeln!(
                out,
                "<text x=\"{cx:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
                bottom - label_h / 2.0,
                escape(hue_color),
                escape(&node.label)
            );
        }
        "note" => {
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                escape(&theme.surface_alt),
                escape(&theme.border)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                center.0,
                center.1,
                escape(&theme.text),
                escape(&node.label)
            );
        }
        "json" => {
            let fill = node
                .metadata
                .get("uc_hue")
                .and_then(|hue| hue.parse::<usize>().ok())
                .map_or(theme.surface.as_str(), |hue| quadrant_color(hue, theme));
            let border = node
                .metadata
                .get("uc_stroke_hue")
                .and_then(|hue| hue.parse::<usize>().ok())
                .map_or(theme.border.as_str(), |hue| quadrant_color(hue, theme));
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                escape(fill),
                escape(border)
            );
            let row_h = theme.font_size * 1.5;
            let _ = writeln!(
                out,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
                rect.0,
                rect.1 + row_h,
                rect.0 + rect.2,
                rect.1 + row_h,
                escape(border)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
                rect.0 + 12.0,
                rect.1 + row_h / 2.0,
                escape(hue_color),
                escape(&node.label)
            );
            if let Some(rows) = node.metadata.get("uc_rows") {
                for (index, row) in rows.lines().enumerate() {
                    let (key, value) = row.split_once('\t').unwrap_or((row, ""));
                    let y = rect.1 + row_h * (index as f64 + 1.5);
                    let _ = writeln!(
                        out,
                        "<text x=\"{:.1}\" y=\"{y:.1}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                        rect.0 + 12.0,
                        escape(&theme.muted),
                        escape(key)
                    );
                    let _ = writeln!(
                        out,
                        "<text x=\"{:.1}\" y=\"{y:.1}\" dominant-baseline=\"middle\" fill=\"{}\">{}</text>",
                        rect.0 + rect.2 * 0.48,
                        escape(&theme.text),
                        escape(value)
                    );
                }
            }
        }
        _ => {
            if node.shape == Shape::Ellipse {
                let _ = writeln!(
                    out,
                    "<ellipse cx=\"{:.1}\" cy=\"{:.1}\" rx=\"{:.1}\" ry=\"{:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    center.0,
                    center.1,
                    node.w / 2.0,
                    node.h / 2.0,
                    escape(&theme.surface),
                    escape(stroke_color)
                );
            } else {
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    rect.0,
                    rect.1,
                    rect.2,
                    rect.3,
                    escape(&theme.surface),
                    escape(stroke_color)
                );
            }
            let stereo_h = if stereotype.is_some() {
                theme.font_size * 1.2
            } else {
                0.0
            };
            if let Some(text) = stereotype {
                let _ = writeln!(
                    out,
                    "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" font-size=\"{:.1}\" fill=\"{}\">&lt;&lt;{}&gt;&gt;</text>",
                    center.0,
                    center.1 - theme.font_size * 0.55,
                    (theme.font_size - 2.0).max(8.0),
                    escape(&theme.muted),
                    escape(text)
                );
            }
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" dominant-baseline=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
                center.0,
                center.1 + (stereo_h / 2.0),
                escape(hue_color),
                escape(&node.label)
            );
            if business {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                    rect.0 + rect.2 * 0.15,
                    rect.1 + rect.3 * 0.85,
                    rect.0 + rect.2 * 0.85,
                    rect.1 + rect.3 * 0.15,
                    escape(stroke_color)
                );
            }
        }
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

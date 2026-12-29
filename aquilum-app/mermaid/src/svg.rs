//! Minimal SVG renderer for the neutral Next layout.
//! Export adapters supply colors; the editor uses the same layout/scene.

use std::fmt::Write as _;

use crate::layout::{
    FishboneKind, FishboneLayout, LaidGroup, Layout, PlacedNode, RoutedEdge, TreeLayout,
    VennItemKind, VennLayout,
};
use crate::{End, Scene, Shape};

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
    pub font_family: String,
    pub font_size: f64,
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
            font_family: "Inter, system-ui, sans-serif".into(),
            font_size: 14.0,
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
        "<defs><marker id=\"arrow\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{}\"/></marker><marker id=\"triangle\" viewBox=\"0 0 10 10\" refX=\"9\" refY=\"5\" markerWidth=\"8\" markerHeight=\"8\" orient=\"auto-start-reverse\"><path d=\"M 0 0 L 10 5 L 0 10 z\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/></marker></defs>",
        escape(&theme.edge),
        escape(&theme.background),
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
    if let Some(venn) = &layout.venn {
        venn_svg(venn, theme, &mut out);
    } else if let Some(fishbone) = &layout.fishbone {
        fishbone_svg(fishbone, theme, &mut out);
    } else if let Some(tree) = &layout.tree {
        tree_svg(tree, theme, &mut out);
    } else {
        for group in &layout.groups {
            group_svg(group, theme, &mut out);
        }
        for node in &layout.nodes {
            node_svg(node, theme, &mut out);
        }
        for edge in &layout.edges {
            edge_svg(edge, theme, &mut out);
        }
    }
    let _ = writeln!(out, "</g></svg>");
    out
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
            "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1\"/>",
            escape(&theme.border)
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

fn tree_icon_svg(x: f64, y: f64, size: f64, icon: &str, theme: &SvgTheme, out: &mut String) {
    let folder = icon == "folder";
    let file = icon == "file";
    if folder {
        let _ = writeln!(
            out,
            "<path d=\"M {:.1} {:.1} h {:.1} l {:.1} {:.1} h {:.1} v {:.1} h -{:.1} z\" fill=\"{}\"/>",
            x,
            y + size * 0.2,
            size * 0.36,
            size * 0.14,
            size * 0.14,
            size * 0.50,
            size * 0.80,
            size,
            escape(&theme.accent)
        );
    } else {
        let _ = writeln!(
            out,
            "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"2\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
            x + 1.0,
            y,
            size - 2.0,
            size,
            escape(if file {
                &theme.surface
            } else {
                &theme.surface_alt
            }),
            escape(if file { &theme.border } else { &theme.accent })
        );
        if !file {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"1.5\" fill=\"{}\"/>",
                x + size / 2.0,
                y + size / 2.0,
                escape(&theme.accent)
            );
        }
    }
}

fn group_svg(group: &LaidGroup, theme: &SvgTheme, out: &mut String) {
    let _ = writeln!(
        out,
        "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"12\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
        group.x,
        group.y,
        group.w,
        group.h,
        escape(&theme.surface),
        escape(&theme.border)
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
            escape(&theme.border)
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
            escape(&theme.border)
        );
    }
    let _ = writeln!(
        out,
        "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\" font-weight=\"600\" font-size=\"{:.1}\">{}</text>",
        group.x + 12.0,
        group.y + theme.font_size + 4.0,
        escape(if group.lane {
            &theme.text
        } else {
            &theme.muted
        }),
        theme.font_size - 2.0,
        escape(&group.label)
    );
}

fn node_svg(node: &PlacedNode, theme: &SvgTheme, out: &mut String) {
    if let Some(kind) = node.metadata.get("uc_kind") {
        usecase_node_svg(node, kind, theme, out);
        return;
    }
    let fill = if matches!(node.shape, Shape::Diamond | Shape::Hexagon) {
        &theme.surface_alt
    } else {
        &theme.surface
    };
    let stroke = escape(&theme.border);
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
            let radius = if node.shape == Shape::RoundRect || node.shape == Shape::Subroutine {
                8.0
            } else {
                4.0
            };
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
        escape(&theme.text),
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

fn edge_svg(edge: &RoutedEdge, theme: &SvgTheme, out: &mut String) {
    if edge.points.len() < 2 {
        return;
    }
    let points = edge
        .points
        .iter()
        .map(|p| format!("{:.1},{:.1}", p.x, p.y))
        .collect::<Vec<_>>()
        .join(" ");
    let dash = if edge.style == crate::EdgeStyle::Dotted {
        " stroke-dasharray=\"5 4\""
    } else {
        ""
    };
    let width = if edge.style == crate::EdgeStyle::Thick {
        2.5
    } else {
        1.5
    };
    let marker = |end: End, side: &str| match end {
        End::Arrow => format!(" marker-{side}=\"url(#arrow)\""),
        End::Triangle => format!(" marker-{side}=\"url(#triangle)\""),
        _ => String::new(),
    };
    let start = marker(edge.start, "start");
    let end = marker(edge.end, "end");
    let _ = writeln!(
        out,
        "<polyline points=\"{points}\" fill=\"none\" stroke=\"{}\" stroke-width=\"{width}\"{dash}{start}{end} stroke-linejoin=\"round\"/>",
        escape(&theme.edge)
    );
    let end = *edge.points.last().unwrap();
    match edge.end {
        End::Circle => {
            let _ = writeln!(
                out,
                "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"4\" fill=\"{}\"/>",
                end.x,
                end.y,
                escape(&theme.background)
            );
        }
        End::Cross => {
            let _ = writeln!(
                out,
                "<path d=\"M {:.1} {:.1} L {:.1} {:.1} M {:.1} {:.1} L {:.1} {:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                end.x - 4.0,
                end.y - 4.0,
                end.x + 4.0,
                end.y + 4.0,
                end.x - 4.0,
                end.y + 4.0,
                end.x + 4.0,
                end.y - 4.0,
                escape(&theme.edge)
            );
        }
        _ => {}
    }
    if let (Some(label), Some(at)) = (&edge.label, edge.label_at) {
        let _ = writeln!(
            out,
            "<text x=\"{:.1}\" y=\"{:.1}\" text-anchor=\"middle\" fill=\"{}\" font-size=\"{:.1}\">{}</text>",
            at.x,
            at.y - 6.0,
            escape(&theme.muted),
            theme.font_size - 3.0,
            escape(label)
        );
    }
}

fn usecase_node_svg(node: &PlacedNode, kind: &str, theme: &SvgTheme, out: &mut String) {
    let rect = (node.x, node.y, node.w, node.h);
    let center = (node.x + node.w / 2.0, node.y + node.h / 2.0);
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
                .unwrap_or("normal");
            let head_r = glyph_h * 0.13;
            let head_y = node.y + glyph_h * 0.22;
            if actor_type == "icon" {
                let icon = glyph_h * 0.45;
                let _ = writeln!(
                    out,
                    "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{icon:.1}\" height=\"{icon:.1}\" rx=\"4\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                    cx - icon / 2.0,
                    node.y + (glyph_h - icon) / 2.0,
                    escape(&theme.surface_alt),
                    escape(&theme.accent)
                );
                let _ = writeln!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{:.1}\" r=\"2\" fill=\"{}\"/>",
                    node.y + glyph_h / 2.0,
                    escape(&theme.accent)
                );
            } else {
                let fill = if actor_type == "hollow" {
                    &theme.surface
                } else {
                    &theme.accent
                };
                let _ = writeln!(
                    out,
                    "<circle cx=\"{cx:.1}\" cy=\"{head_y:.1}\" r=\"{head_r:.1}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                    escape(fill),
                    escape(&theme.accent)
                );
                let stroke = escape(&theme.accent);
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
            if business {
                let _ = writeln!(
                    out,
                    "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1.5\"/>",
                    cx - glyph_h * 0.28,
                    node.y + glyph_h * 0.85,
                    cx + glyph_h * 0.28,
                    node.y + glyph_h * 0.15,
                    escape(&theme.accent)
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
                escape(&theme.accent),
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
            let _ = writeln!(
                out,
                "<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\" stroke=\"{}\" stroke-width=\"1\"/>",
                rect.0,
                rect.1,
                rect.2,
                rect.3,
                escape(&theme.surface),
                escape(&theme.border)
            );
            let row_h = theme.font_size * 1.5;
            let _ = writeln!(
                out,
                "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"1\"/>",
                rect.0,
                rect.1 + row_h,
                rect.0 + rect.2,
                rect.1 + row_h,
                escape(&theme.border)
            );
            let _ = writeln!(
                out,
                "<text x=\"{:.1}\" y=\"{:.1}\" dominant-baseline=\"middle\" font-weight=\"600\" fill=\"{}\">{}</text>",
                rect.0 + 12.0,
                rect.1 + row_h / 2.0,
                escape(&theme.accent),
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
                    escape(&theme.accent)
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
                    escape(&theme.accent)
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
                escape(&theme.accent),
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
                    escape(&theme.accent)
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

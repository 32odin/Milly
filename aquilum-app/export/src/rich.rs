//! Rich fenced-block rendering for exports: math and Mermaid to SVG/PNG.

use std::fmt::Write as _;
use std::sync::{Arc, OnceLock};

use ratex_layout::{LayoutOptions, layout, to_display_list};
use ratex_types::{Color as Ink, DisplayItem, MathStyle, PathCommand};
use ttf_parser::OutlineBuilder;

use crate::Colors;

const MATH_SCALE: f64 = 1.21;
const MATH_STROKE: f64 = 0.0375;

/// Converts standalone `$$` fences into fenced `math` blocks so the Markdown
/// exporter can render them with the same pipeline as fenced math blocks.
pub fn normalize_math_fences(body: &str) -> String {
    let mut out = String::with_capacity(body.len() + 16);
    let mut math = false;
    let mut code = false;
    for line in body.split_inclusive('\n') {
        let (text, end) = line
            .strip_suffix('\n')
            .map_or((line, ""), |text| (text, "\n"));
        let (text, end) = text.strip_suffix('\r').map_or((text, end), |text| {
            (text, if end.is_empty() { "\n" } else { end })
        });
        let trimmed = text.trim();
        if !code && trimmed == "$$" {
            out.push_str(if math { "```" } else { "```math" });
            out.push_str(end);
            math = !math;
            continue;
        }
        if !math && (trimmed.starts_with("```") || trimmed.starts_with("~~~")) {
            code = !code;
        }
        out.push_str(text);
        out.push_str(end);
    }
    out
}

pub fn math_svg(source: &str, font_size: f64, color: &str, display: bool) -> Option<String> {
    let style = if display {
        MathStyle::Display
    } else {
        MathStyle::Text
    };
    let nodes = ratex_parser::parser::parse(source).ok()?;
    let list = to_display_list(&layout(
        &nodes,
        &LayoutOptions {
            style,
            ..LayoutOptions::default()
        },
    ));
    if list.items.is_empty()
        || list.width <= 0.0
        || !list.width.is_finite()
        || !list.height.is_finite()
    {
        return None;
    }
    let em = (font_size * MATH_SCALE).max(4.0);
    let pad = if display {
        (font_size * 0.5).max(4.0)
    } else {
        0.0
    };
    let width = list.width * em + pad * 2.0;
    let height = (list.height + list.depth) * em + pad * 2.0;
    let baseline = pad + list.height * em;
    let depth = list.depth * em + pad;
    let mut body = String::new();
    let at = |x: f64, y: f64| (pad + x * em, baseline + y * em);
    for item in &list.items {
        match item {
            DisplayItem::GlyphPath {
                x,
                y,
                scale,
                font,
                char_code,
                color: ink,
            } => {
                let ch = char::from_u32(*char_code)?;
                let bytes = ratex_katex_fonts::ttf_bytes(&format!("KaTeX_{font}.ttf"))?;
                let face = ttf_parser::Face::parse(&bytes, 0).ok()?;
                let glyph = face.glyph_index(ch)?;
                let k = em * scale / f64::from(face.units_per_em());
                let (ox, oy) = at(*x, *y);
                let mut path = Outline {
                    d: String::new(),
                    ox,
                    oy,
                    k,
                };
                face.outline_glyph(glyph, &mut path)?;
                if !path.d.is_empty() {
                    let (paint, opacity) = paint(ink, color);
                    write!(body, r#"<path d="{}" fill="{paint}"{} />"#, path.d, opacity).ok()?;
                }
            }
            DisplayItem::Line {
                x,
                y,
                width,
                thickness,
                color: ink,
                dashed,
            } => {
                let (x0, y0) = at(*x, *y);
                let (x1, _) = at(x + width, *y);
                let (paint, opacity) = paint(ink, color);
                let dash = if *dashed {
                    let d = 3.0 * thickness * em;
                    format!(r#" stroke-dasharray="{d:.2} {d:.2}""#)
                } else {
                    String::new()
                };
                write!(body, r#"<line x1="{x0:.2}" y1="{y0:.2}" x2="{x1:.2}" y2="{y0:.2}" stroke="{paint}"{opacity} stroke-width="{:.2}"{dash} />"#, thickness * em).ok()?;
            }
            DisplayItem::Rect {
                x,
                y,
                width,
                height,
                color: ink,
            } => {
                let (x0, y0) = at(*x, *y);
                let (paint, opacity) = paint(ink, color);
                write!(body, r#"<rect x="{x0:.2}" y="{y0:.2}" width="{:.2}" height="{:.2}" fill="{paint}"{opacity} />"#, width * em, height * em).ok()?;
            }
            DisplayItem::Path {
                x,
                y,
                commands,
                fill,
                color: ink,
            } => {
                let mut d = String::new();
                for command in commands {
                    match *command {
                        PathCommand::MoveTo { x: px, y: py } => {
                            let (px, py) = at(x + px, y + py);
                            write!(d, "M{px:.2} {py:.2} ").ok();
                        }
                        PathCommand::LineTo { x: px, y: py } => {
                            let (px, py) = at(x + px, y + py);
                            write!(d, "L{px:.2} {py:.2} ").ok();
                        }
                        PathCommand::QuadTo {
                            x1,
                            y1,
                            x: px,
                            y: py,
                        } => {
                            let (x1, y1) = at(x + x1, y + y1);
                            let (px, py) = at(x + px, y + py);
                            write!(d, "Q{x1:.2} {y1:.2} {px:.2} {py:.2} ").ok();
                        }
                        PathCommand::CubicTo {
                            x1,
                            y1,
                            x2,
                            y2,
                            x: px,
                            y: py,
                        } => {
                            let (x1, y1) = at(x + x1, y + y1);
                            let (x2, y2) = at(x + x2, y + y2);
                            let (px, py) = at(x + px, y + py);
                            write!(d, "C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {px:.2} {py:.2} ").ok();
                        }
                        PathCommand::Close => {
                            d.push_str("Z ");
                        }
                    }
                }
                if d.is_empty() {
                    continue;
                }
                let (paint, opacity) = paint(ink, color);
                if *fill {
                    write!(body, r#"<path d="{d}" fill="{paint}"{opacity} />"#).ok()?;
                } else {
                    write!(body, r#"<path d="{d}" fill="none" stroke="{paint}"{opacity} stroke-width="{:.2}" />"#, MATH_STROKE * em).ok()?;
                }
            }
        }
    }
    if body.is_empty() {
        return None;
    }
    let align = if display {
        String::new()
    } else {
        format!(r#" style="vertical-align:-{depth:.2}px""#)
    };
    Some(format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width:.2} {height:.2}" width="{width:.2}" height="{height:.2}" role="img" aria-label="Formula"{align}>{body}</svg>"#
    ))
}

fn paint(ink: &Ink, default: &str) -> (String, String) {
    if *ink == Ink::BLACK {
        return (default.to_owned(), String::new());
    }
    let to = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let color = format!("#{:02x}{:02x}{:02x}", to(ink.r), to(ink.g), to(ink.b));
    let opacity = if ink.a < 0.999 {
        format!(
            r#" fill-opacity="{:.2}" stroke-opacity="{:.2}""#,
            ink.a, ink.a
        )
    } else {
        String::new()
    };
    (color, opacity)
}

struct Outline {
    d: String,
    ox: f64,
    oy: f64,
    k: f64,
}

impl Outline {
    fn point(&self, x: f32, y: f32) -> (f64, f64) {
        (
            self.ox + f64::from(x) * self.k,
            self.oy - f64::from(y) * self.k,
        )
    }
}

impl OutlineBuilder for Outline {
    fn move_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        write!(self.d, "M{x:.2} {y:.2} ").ok();
    }
    fn line_to(&mut self, x: f32, y: f32) {
        let (x, y) = self.point(x, y);
        write!(self.d, "L{x:.2} {y:.2} ").ok();
    }
    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x, y) = self.point(x, y);
        write!(self.d, "Q{x1:.2} {y1:.2} {x:.2} {y:.2} ").ok();
    }
    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let (x1, y1) = self.point(x1, y1);
        let (x2, y2) = self.point(x2, y2);
        let (x, y) = self.point(x, y);
        write!(self.d, "C{x1:.2} {y1:.2} {x2:.2} {y2:.2} {x:.2} {y:.2} ").ok();
    }
    fn close(&mut self) {
        self.d.push_str("Z ");
    }
}

fn hex(value: &str) -> String {
    let trimmed = value.trim();
    if trimmed.starts_with('#') {
        trimmed.to_owned()
    } else {
        format!("#{trimmed}")
    }
}

fn mermaid_svg(
    source: &str,
    colors: &Colors,
    font_size: f64,
    appearance: milly_mermaid::Appearance,
) -> Option<String> {
    let scene = milly_mermaid::parse(source)?;
    let font = (font_size * 0.875).clamp(12.0, 22.0);
    let density = appearance.density;
    let mut options = milly_mermaid::layout::Options {
        font_size: font,
        group_pad: 14.0 * density,
        ..milly_mermaid::layout::Options::default()
    };
    options.node_pad_x *= density;
    options.node_pad_y *= density;
    options.node_gap *= density;
    options.rank_gap *= density;
    options.tree_indent *= density;
    options.tree_row_pad_y *= density;
    options.tree_icon_gap *= density;
    options.margin = 8.0 * density;
    let laid = milly_mermaid::layout::layout(&scene, &mut milly_mermaid::layout::approx_measure, options);
    let theme = milly_mermaid::svg::SvgTheme {
        background: hex(&colors.surface),
        surface: hex(&colors.surface_strong),
        surface_alt: hex(&colors.subtle),
        border: hex(&colors.border),
        text: hex(&colors.fg),
        muted: hex(&colors.muted),
        accent: hex(&colors.link),
        edge: hex(&colors.muted),
        idea: hex(&colors.highlight_purple),
        info: hex(&colors.highlight_blue),
        success: hex(&colors.highlight_green),
        warning: hex(&colors.highlight_orange),
        danger: hex(&colors.highlight_red),
        font_family: "Inter, system-ui, -apple-system, \"Segoe UI\", Roboto, \"DejaVu Sans\", sans-serif".into(),
        font_size: font,
        on_fill: "#ffffff".into(),
        appearance,
    };
    Some(milly_mermaid::svg::to_svg(&scene, &laid, &theme))
}

#[cfg(test)]
pub fn mermaid_svg_with(source: &str, colors: &Colors, font_size: f64) -> Option<String> {
    mermaid_svg_with_appearance(
        source,
        colors,
        font_size,
        milly_mermaid::Appearance::default(),
    )
}

pub fn mermaid_svg_with_appearance(
    source: &str,
    colors: &Colors,
    font_size: f64,
    appearance: milly_mermaid::Appearance,
) -> Option<String> {
    mermaid_svg(source, colors, font_size, appearance)
}

static FONTS: OnceLock<Arc<resvg::usvg::fontdb::Database>> = OnceLock::new();

fn fonts() -> Arc<resvg::usvg::fontdb::Database> {
    FONTS
        .get_or_init(|| {
            let mut database = resvg::usvg::fontdb::Database::new();
            database.load_system_fonts();
            Arc::new(database)
        })
        .clone()
}

pub fn rasterize(svg: &str, max_width: f64) -> Option<(Vec<u8>, f64, f64)> {
    let options = resvg::usvg::Options {
        fontdb: fonts(),
        ..resvg::usvg::Options::default()
    };
    let tree = resvg::usvg::Tree::from_str(svg, &options).ok()?;
    let size = tree.size();
    let (width, height) = (f64::from(size.width()), f64::from(size.height()));
    if width <= 0.0 || height <= 0.0 || !width.is_finite() || !height.is_finite() {
        return None;
    }
    let scale = (max_width / width).clamp(0.05, 1.0);
    let pw = (width * scale).ceil().clamp(1.0, 4000.0) as u32;
    let ph = (height * scale).ceil().clamp(1.0, 4000.0) as u32;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(pw, ph)?;
    resvg::render(
        &tree,
        resvg::tiny_skia::Transform::from_scale(scale as f32, scale as f32),
        &mut pixmap.as_mut(),
    );
    let png = pixmap.encode_png().ok()?;
    Some((png, width, height))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn colors() -> Colors {
        Colors {
            bg: "ffffff".into(),
            fg: "111111".into(),
            heading: "111111".into(),
            muted: "666666".into(),
            link: "2563eb".into(),
            border: "cccccc".into(),
            subtle: "f5f5f5".into(),
            surface: "ffffff".into(),
            surface_strong: "f0f0f0".into(),
            surface_stripe: "fafafa".into(),
            code_bg: "f5f5f5".into(),
            quote_border: "cccccc".into(),
            highlight_default: "ffff00".into(),
            highlight_red: "ffcccc".into(),
            highlight_orange: "ffd9b3".into(),
            highlight_yellow: "ffffb3".into(),
            highlight_blue: "cce5ff".into(),
            highlight_green: "ccffcc".into(),
            highlight_purple: "e6ccff".into(),
        }
    }

    #[test]
    fn mermaid_svg_uses_the_next_model_for_every_family() {
        let source = "flowchart LR\n    A[\"`**One**`\"] --> B[Two]\n    classDef hot fill:#f80,stroke:#c33\n    class A hot\n    style B stroke:#16a34a\n    linkStyle 0 stroke:#f80";
        let next = mermaid_svg_with(source, &colors(), 16.0).expect("next svg");
        assert!(
            next.contains("role=\"img\"")
                && next.contains(">One</text>")
                && !next.contains("**One**")
                && next.contains("#ccffcc")
                && next.contains("#ffcccc")
                && next.contains("#ffd9b3"),
            "{next}"
        );

        let swimlane = mermaid_svg_with(
            "swimlane LR\n  subgraph Customer\n    request[Request]\n  end\n  subgraph Support\n    answer[Answer]\n  end\n  request -->|Handoff| answer",
            &colors(),
            16.0,
        )
        .expect("next swimlane svg");
        for expected in ["Customer", "Support", "Request", "Answer", "Handoff", "linearGradient"] {
            assert!(swimlane.contains(expected), "Next swimlane SVG missing {expected:?}: {swimlane}");
        }
        let tree = mermaid_svg_with(
            "---\nconfig:\n  treeView:\n    rowIndent: 80\n    lineThickness: 3\n---\ntreeView\n    src/\n        main.rs :::highlight icon(logos:rust) ## entry point\n    Cargo.toml",
            &colors(),
            16.0,
        )
        .expect("next treeview svg");
        for expected in ["src/", "main.rs", "entry point", "Cargo.toml", "<polyline", "stroke-width=\"3.00\""] {
            assert!(tree.contains(expected), "Next TreeView SVG missing {expected:?}: {tree}");
        }
        let usecase = mermaid_svg_with(
            "usecase\nactor Customer\nsystemBoundary \"Order system\"\n  Checkout(\"`Place **order**`\")\nend\nCustomer --> Checkout\nCheckout ..> : include Payment\nclassDef critical stroke:#c33\nclass Checkout critical\nstyle Customer fill:#f80,stroke:#16a34a\nstyle Order_system fill:#00f,stroke:#f80",
            &colors(),
            16.0,
        )
        .expect("next usecase svg");
        for expected in ["Customer", "Order system", "Place order", "«include»", "<ellipse", "<line", "#ccffcc"] {
            assert!(usecase.contains(expected), "Next UseCase SVG missing {expected:?}: {usecase}");
        }
        let ishikawa = mermaid_svg_with(
            "ishikawa\n    Blurry Photo\n    Process\n        Out of focus\n    Equipment\n        Dirty lens",
            &colors(),
            16.0,
        )
        .expect("next ishikawa svg");
        for expected in ["Blurry Photo", "Process", "Out of focus", "Equipment", "Dirty lens", "<polyline"] {
            assert!(ishikawa.contains(expected), "Next Ishikawa SVG missing {expected:?}: {ishikawa}");
        }
        let venn = mermaid_svg_with(
            "venn\n  set Frontend\n  set Backend\n  union Frontend,Backend[\"APIs\"]",
            &colors(),
            16.0,
        )
        .expect("next venn svg");
        for expected in ["Frontend", "Backend", "APIs", "<circle", "fill-opacity=\"0.35\""] {
            assert!(venn.contains(expected), "Next Venn SVG missing {expected:?}: {venn}");
        }
        let wardley = mermaid_svg_with(
            "wardley\nanchor Customer [0.9, 0.8]\ncomponent API [0.6, 0.5] (build)\nCustomer -> API\nAPI -.- (0.8, 0.65)\nevolve API 0.8\nnote \"Critical\" [0.4, 0.4]",
            &colors(),
            16.0,
        )
        .expect("next wardley svg");
        for expected in ["Customer", "API", "Critical", "Genesis", "Commodity", "data-role=\"trend\"", "<polyline"] {
            assert!(wardley.contains(expected), "Next Wardley SVG missing {expected:?}: {wardley}");
        }
        let cynefin = mermaid_svg_with(
            "cynefin\ntitle Framework\ncomplex\n  \"One\"\ncomplicated\n  \"Two\"\nclear\n  \"Three\"\nchaotic\n  \"Four\"\ncomplex --> complicated : \"Shift\"",
            &colors(),
            16.0,
        )
        .expect("next cynefin svg");
        for expected in ["Framework", "Complex", "Complicated", "Clear", "Chaotic", "One", "Shift", "<ellipse", "marker-end=\"url(#arrow)\""] {
            assert!(cynefin.contains(expected), "Next Cynefin SVG missing {expected:?}: {cynefin}");
        }
        let railroad = mermaid_svg_with(
            "railroad-ebnf\ntitle \"Optional Sign\"\nsign = \"+\" | \"-\" ;\nnumber = sign? digit+ ;\n",
            &colors(),
            16.0,
        )
        .expect("next railroad svg");
        for expected in ["Optional Sign", "sign", "number", "digit", "+", "<rect", "<polyline", "<circle", "marker-end=\"url(#arrow)\""] {
            assert!(railroad.contains(expected), "Next Railroad SVG missing {expected:?}: {railroad}");
        }
        let agentflow = mermaid_svg_with(
            "agentflow TB\nflow reviewer[\"Review Agent\"]\n  changes[\"Gather changes\"]@{ shape: input }\n  analyse[\"Analyse diff\"]@{ shape: task }\n  lint[\"run_linter\"]@{ shape: tool }\n  ok[\"Clean?\"]@{ shape: decision }\n  changes --> analyse --> lint --> ok\nend\ncheck[\"Tests pass?\"]@{ shape: decision }\nfix[\"Fix the build\"]@{ shape: task }\nlogs[\"Build logs\"]@{ shape: refdoc }\ncheck -- no --> fix\nfix --x check\nfix -.- logs\n",
            &colors(),
            16.0,
        )
        .expect("next agentflow svg");
        for expected in ["Review Agent", "Gather changes", "Analyse diff", "run_linter", "Clean?", "Tests pass?", "Fix the build", "Build logs", "no", "linearGradient", "stroke-dasharray=\"5 4\""] {
            assert!(agentflow.contains(expected), "Next Agentflow SVG missing {expected:?}: {agentflow}");
        }
        let source = "flowchart TD\n    A[Start] --> B{Choice}\n    B -->|Yes| C[Left]\n    B -->|No| D[Right]";
        let smooth = mermaid_svg_with_appearance(source, &colors(), 16.0, milly_mermaid::Appearance::default()).unwrap();
        assert!(smooth.contains(" Q "), "default SVG connectors should be smooth: {smooth}");
        let mut straight = milly_mermaid::Appearance::default();
        straight.smooth_connectors = false;
        straight.gradients = false;
        straight.line_scale = 2.0;
        let flat = mermaid_svg_with_appearance(source, &colors(), 16.0, straight).unwrap();
        assert!(!flat.contains(" Q "), "straight connectors should have no rounded corners: {flat}");
        assert!(!flat.contains("linearGradient"), "gradients off should use a flat stroke: {flat}");
        assert!(flat.contains("stroke-width=\"3.00\""), "line scale should widen connector strokes: {flat}");
        let mut compact = milly_mermaid::Appearance::default();
        compact.density = 0.7;
        let compact_svg = mermaid_svg_with_appearance(source, &colors(), 16.0, compact).unwrap();
        assert_ne!(smooth, compact_svg, "density must affect the exported layout");
        let event = mermaid_svg_with_appearance(
            "eventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\ntf 03 evt ItemAdded",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("event modeling svg");
        for expected in ["CartUI", "AddItem", "ItemAdded", "UI / Automation", "linearGradient"] {
            assert!(event.contains(expected), "Next Event Modeling SVG missing {expected:?}: {event}");
        }
        let event_swimlane = mermaid_svg_with_appearance(
            "---\nconfig:\n  layout: swimlane\n---\neventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\ntf 03 evt ItemAdded",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("event modeling swimlane svg");
        for expected in ["CartUI", "AddItem", "ItemAdded", "UI / Automation", "rotate(-90"] {
            assert!(event_swimlane.contains(expected), "Next Event Modeling swimlane SVG missing {expected:?}: {event_swimlane}");
        }
        let structure = mermaid_svg_with_appearance(
            "yaml\ndirection LR\nname: deploy-docs\ndefaults: &runner\n  runs-on: ubuntu-latest\njobs:\n  build: *runner\nbackup: *runner",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("yaml svg");
        for expected in ["deploy-docs", "jobs", "build", "backup", "ubuntu-latest", "linearGradient"] {
            assert!(structure.contains(expected), "Next YAML SVG missing {expected:?}: {structure}");
        }
        let timeline = mermaid_svg_with_appearance(
            "timeline\n    title History\n    section Web\n        2002 : LinkedIn\n    section Social\n        2004 : Facebook : Google\n            : Instagram",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("timeline svg");
        for expected in ["History", "Web", "Social", "2002", "LinkedIn", "2004", "Facebook", "Google", "Instagram", "linearGradient"] {
            assert!(timeline.contains(expected), "Next Timeline SVG missing {expected:?}: {timeline}");
        }
        let packet = mermaid_svg_with_appearance(
            "---\nconfig:\n  packet:\n    bitsPerRow: 16\n    bitOrder: descending\n---\npacket\ntitle TCP Packet\n0-7: \"DATA\"\n8-11: \"TYPE\"\n12: \"EN\"\n13-15: \"RESERVED\"",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("packet svg");
        for expected in ["TCP Packet", "DATA", "TYPE", "EN", "RESERVED", "0-7", "13-15", "0", "15"] {
            assert!(packet.contains(expected), "Next Packet SVG missing {expected:?}: {packet}");
        }
        let quadrant = mermaid_svg_with_appearance(
            "quadrantChart\ntitle Reach and engagement\nx-axis Low Reach --> High Reach\ny-axis Low Engagement --> High Engagement\nquadrant-1 We should expand\nquadrant-2 Need to promote\nquadrant-3 Re-evaluate\nquadrant-4 May be improved\nCampaign A: [0.3, 0.6]\nCampaign B:::warm: [0.7, 0.8]\nclassDef warm color: #ff3300, radius: 12",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("quadrant svg");
        for expected in ["Reach and engagement", "Low Reach", "We should expand", "Campaign A", "Campaign B", "<circle"] {
            assert!(quadrant.contains(expected), "Next Quadrant SVG missing {expected:?}: {quadrant}");
        }
        let radar = mermaid_svg_with_appearance(
            "radar\ntitle Restaurant Comparison\naxis food[\"Food Quality\"], service[\"Service\"], price[\"Price\"]\naxis ambiance[\"Ambiance\"]\ncurve a[\"Restaurant A\"]{4, 3, 2, 4}\ncurve b[\"Restaurant B\"]{3, 4, 3, 3}\ngraticule polygon\nmax 5",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("radar svg");
        for expected in ["Restaurant Comparison", "Food", "Quality", "Restaurant A", "Restaurant B", "<circle", " Q "] {
            assert!(radar.contains(expected), "Next Radar SVG missing {expected:?}: {radar}");
        }
        let treemap = mermaid_svg_with_appearance(
            "---\nconfig:\n  treemap:\n    valueFormat: '$0,0'\n---\ntreemap\n\"Products\"\n    \"Electronics\"\n        \"Phones\": 50\n        \"Computers\": 30\n    \"Clothing\"\n        \"Men's\": 40\n        \"Women's\": 40:::important\nclassDef important fill:#f96",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("treemap svg");
        for expected in ["Products", "Electronics", "Phones", "$50", "Clothing", "Women's"] {
            assert!(treemap.contains(expected), "Next Treemap SVG missing {expected:?}: {treemap}");
        }
        let journey = mermaid_svg_with_appearance(
            "journey\ntitle My working day\nsection Go to work\n  Make tea: 5: Me\n  Go upstairs: 3: Me, Cat\nsection Go home\n  Go downstairs: 5: Me\n  Sit down: 4: Me, Cat",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("journey svg");
        for expected in ["My working day", "Go to work", "Go home", "Make tea", "Go downstairs", "Sit down", "Me", "Cat", "<circle", "<path"] {
            assert!(journey.contains(expected), "Next Journey SVG missing {expected:?}: {journey}");
        }
        let requirement = mermaid_svg_with_appearance(
            "requirementDiagram\ndirection LR\nrequirement test_req {\n id: 1\n text: the test text.\n risk: high\n verifymethod: test\n}\nfunctionalRequirement test_req2 {\n id: 1.1\n text: second text\n risk: low\n verifymethod: inspection\n}\nelement test_entity {\n type: simulation\n docRef: reqs/test_entity\n}\ntest_entity - satisfies -> test_req2\ntest_req <- traces - test_entity",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("requirement svg");
        for expected in ["&lt;requirement&gt;", "test_req", "the test text.", "high", "simulation", "reqs/test_entity", "&lt;satisfies&gt;", "&lt;traces&gt;"] {
            assert!(requirement.contains(expected), "Next Requirement SVG missing {expected:?}: {requirement}");
        }
        let pie = mermaid_svg_with_appearance(
            "---\nconfig:\n  pie:\n    donutHole: 0.4\n    legendPosition: bottom\n    highlightSlice: Bugs\n---\npie showData title Work split\n \"Bugs\" : 42.5\n \"Docs\" : 30\n \"Tiny\" : 0.1",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("pie svg");
        for expected in ["Work split", "Bugs", "Docs", "Tiny", "42.5", "59%", "41%", "<path", "<rect"] {
            assert!(pie.contains(expected), "Next Pie SVG missing {expected:?}: {pie}");
        }
        let kanban = mermaid_svg_with_appearance(
            "---\nconfig:\n  kanban:\n    ticketBaseUrl: 'https://tracker/#TICKET#'\n---\nkanban\n  todo[Todo]\n    a[Create docs]@{ ticket: DOC-1, priority: 'High' }\n  doing[In progress]\n    b[Fix render]@{ assigned: 'Ann', priority: 'Very High' }\n  done[Done]\n    c[Release]@{ ticket: REL-2 }",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("kanban svg");
        for expected in ["Todo", "Create docs", "DOC-1", "In progress", "Fix render", "Ann", "Done", "REL-2", "<rect", "<circle"] {
            assert!(kanban.contains(expected), "Next Kanban SVG missing {expected:?}: {kanban}");
        }
        let xychart = mermaid_svg_with_appearance(
            "---\nconfig:\n  xyChart:\n    showDataLabel: true\n    showDataLabelOutsideBar: true\n    xAxis:\n      labelRotation: -45\n---\nxychart-beta\n    title \"Sales Revenue\"\n    x-axis \"Quarter\" [jan, feb, mar]\n    y-axis \"Revenue (in $)\" 4000 --> 11000\n    bar \"Actual\" [5000, 6000, 7500]\n    line \"Plan\" [4200 \"start\", 6500, 8000 \"peak\"]",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("xychart svg");
        for expected in ["Sales Revenue", "Quarter", "Revenue (in $)", "jan", "Actual", "Plan", "start", "peak", "5000", "rotate(-45.00", "<rect", "<polyline", "<circle"] {
            assert!(xychart.contains(expected), "Next XY Chart SVG missing {expected:?}: {xychart}");
        }
        let gantt = mermaid_svg_with_appearance(
            "gantt\n    title Release plan\n    dateFormat YYYY-MM-DD\n    axisFormat %d.%m\n    excludes weekends\n    section Diagrams\n      Layout :done, a1, 2027-01-10, 3d\n      Rendering :active, a2, after a1, 5d\n    section Check\n      Mobile :a3, after a2, 2d\n      Release :milestone, m1, after a3, 0d\n      Mark :vert, v1, 2027-01-20, 0d",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("gantt svg");
        for expected in ["Release plan", "DIAGRAMS", "Layout", "Rendering", "CHECK", "Mobile", "Release", "Mark", "100%", "<rect", "<polygon", "stroke-dasharray"] {
            assert!(gantt.contains(expected), "Next Gantt SVG missing {expected:?}: {gantt}");
        }
        let gantt_today = mermaid_svg_with_appearance(
            "gantt\n    dateFormat YYYY-MM-DD\n    Today window :a1, 2020-01-01, 2099-01-01",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("gantt today svg");
        assert!(gantt_today.contains("data-today=\"true\""), "{gantt_today}");
        let gantt_off = mermaid_svg_with_appearance(
            "gantt\n    dateFormat YYYY-MM-DD\n    todayMarker off\n    Today window :a1, 2020-01-01, 2099-01-01",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("gantt off svg");
        assert!(!gantt_off.contains("data-today=\"true\""), "{gantt_off}");
        let sankey = mermaid_svg_with_appearance(
            "sankey-beta\nA,B,10\nB,C,5\nA,C,5",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("sankey svg");
        for expected in ["A", "B", "C", "linearGradient", "<path", "<rect"] {
            assert!(sankey.contains(expected), "Next Sankey SVG missing {expected:?}: {sankey}");
        }
        let gitgraph = mermaid_svg_with_appearance(
            "---\ntitle: Release flow\n---\ngitGraph LR:\n    commit id: \"init\"\n    branch feature\n    commit id: \"feat\" tag: \"v1.0\"\n    checkout main\n    commit id: \"hotfix\" type: REVERSE\n    merge feature id: \"merge\" tag: \"v2.0\"\n    commit id: \"release\" type: HIGHLIGHT",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("gitgraph svg");
        for expected in ["Release flow", "init", "feat", "hotfix", "merge", "release", "v1.0", "v2.0", "rotate(-45.00", "<circle", "<path", "<rect"] {
            assert!(gitgraph.contains(expected), "Next GitGraph SVG missing {expected:?}: {gitgraph}");
        }
        let git_flat = mermaid_svg_with_appearance(
            "---\nconfig:\n  gitGraph:\n    rotateCommitLabel: false\n---\ngitGraph LR:\n    commit id: \"flat\"",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("flat gitgraph svg");
        assert!(git_flat.contains("flat") && !git_flat.contains("rotate(-45.00"), "{git_flat}");
        let block = mermaid_svg_with_appearance(
            "block-beta\n  columns 3\n  a[\"Input\"] b[\"Process\"] c[\"Output\"]\n  d[\"Canvas\"]:2 e((\"Screen\"))\n  block:front[\"Interface\"]:2\n    editor[\"Editor\"]\n    space:1\n  end\n  B<[\"Down\"]>(down)\n  a --> b\n  b --> c\n  c --> d\n  d -->|width| e\n  b -.->|dotted| d",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("block svg");
        for expected in ["Input", "Process", "Output", "Canvas", "Screen", "Interface", "Editor", "Down", "width", "dotted", "stroke-dasharray", "<polygon", "<path", "<rect"] {
            assert!(block.contains(expected), "Next Block SVG missing {expected:?}: {block}");
        }
        let architecture = mermaid_svg_with_appearance(
            "architecture\n    group local(cloud)[Computer]\n    service editor(server)[Editor] in local\n    service index(database)[Index] in local\n    service sync(internet)[Cloud]\n    editor:R --> L:index\n    index:R --> L:sync",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("architecture svg");
        for expected in ["Computer", "Editor", "Index", "Cloud", "<circle", "<path", "<rect", "marker-end"] {
            assert!(architecture.contains(expected), "Next Architecture SVG missing {expected:?}: {architecture}");
        }
        let c4 = mermaid_svg_with_appearance(
            "C4Context\n    title Milly\n    Person(user, \"User\", \"Writes notes\")\n    System_Boundary(app, \"App\") {\n        System(editor, \"Editor\", \"Live preview\")\n        SystemDb(index, \"Index\", \"Search\")\n    }\n    System_Ext(cloud, \"Dropbox\", \"Cloud\")\n    Rel(user, editor, \"Writes\")\n    Rel(editor, index, \"Updates\")\n    Rel(editor, cloud, \"Syncs\", \"HTTPS\")\n    UpdateRelStyle(user, editor, $textColor=\"#00aa00\", $lineColor=\"#ff0000\", $offsetX=\"10\", $offsetY=\"-5\")\n    UpdateLayoutConfig($c4ShapeInRow=\"2\", $c4BoundaryInRow=\"1\")",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("c4 svg");
        for expected in ["Milly", "User", "&lt;person&gt;", "App", "Editor", "Live preview", "Index", "Dropbox", "Syncs [HTTPS]", "#ccffcc", "#ffcccc", "<rect", "<path"] {
            assert!(c4.contains(expected), "Next C4 SVG missing {expected:?}: {c4}");
        }
        let mindmap = mermaid_svg_with_appearance(
            "mindmap\n  root((Milly))\n    Editor\n      Live preview\n      ::icon(fa fa-book)\n    Research{{Research}}\n      Uses[Uses]:::urgent\nclassDef urgent fill:#f96",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("mindmap svg");
        for expected in ["Milly", "Editor", "Live preview", "Research", "Uses", "<ellipse", "<polygon", "<rect", "<path"] {
            assert!(mindmap.contains(expected), "Next Mindmap SVG missing {expected:?}: {mindmap}");
        }
        let class = mermaid_svg_with_appearance(
            "classDiagram\n    direction LR\n    class Animal {\n        +String name\n        +eat() void\n    }\n    class Repository~T~ {\n        <<interface>>\n        +find(id) T\n    }\n    class Duck\n    Animal <|-- Duck : inherits\n    Repository <|.. Duck : implements\n    Repository *-- Duck : holds\n    Duck ..> Owner : obeys",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("class svg");
        for expected in ["Animal", "+String name", "+eat() void", "Repository&lt;T&gt;", "&lt;&lt;interface&gt;&gt;", "+find(id) T", "inherits", "implements", "holds", "obeys", "data-marker=\"diamond\"", "<path", "stroke-dasharray"] {
            assert!(class.contains(expected), "Next Class SVG missing {expected:?}: {class}");
        }
        let state = mermaid_svg_with_appearance(
            "stateDiagram-v2\n    [*] --> Idle\n    Idle --> Active: start\n    state Active {\n        [*] --> Loading\n        Loading --> Ready: loaded\n        state Ready {\n            [*] --> Viewing\n            Viewing --> Editing: edit\n        }\n    }\n    Active --> Error: fail\n    Error --> [*]\n    state Check <<choice>>\n    Error --> Check\n    Check --> Done\n    state split <<fork>>\n    Done --> split\n    note right of Idle: idle note",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("state svg");
        for expected in ["Idle", "Active", "Loading", "Ready", "Viewing", "Editing", "Error", "Done", "start", "loaded", "edit", "fail", "idle note", "<polygon", "<circle", "<rect"] {
            assert!(state.contains(expected), "Next State SVG missing {expected:?}: {state}");
        }
        let er = mermaid_svg_with_appearance(
            "erDiagram\n    CUSTOMER ||--o{ ORDER : places\n    CUSTOMER |o..o{ PROFILE : has\n    CUSTOMER {\n        string name\n        string custNumber PK\n    }\n    ORDER {\n        int id PK\n    }",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("er svg");
        for expected in ["CUSTOMER", "ORDER", "PROFILE", "string", "custNumber PK", "places", "has", "<rect", "<path", "<line"] {
            assert!(er.contains(expected), "Next ER SVG missing {expected:?}: {er}");
        }
        let sequence = mermaid_svg_with_appearance(
            "sequenceDiagram\n    autonumber\n    box Aqua Client\n        participant A as Alice\n        actor B as Bob\n    end\n    A->>+B: Hello Bob, how are you?\n    B-->>-A: Great!\n    Note over A,B: Note over Alice,Bob\n    alt ok\n        B->>A: Thanks\n    else fail\n        A->>B: Retry\n    end",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("sequence svg");
        for expected in ["Alice", "Bob", "Client", "Hello Bob, how are you?", "Great!", "Note over Alice,Bob", "alt", "ok", "else", "fail", "Thanks", "Retry", "<rect", "<line", "<path", "stroke-dasharray"] {
            assert!(sequence.contains(expected), "Next Sequence SVG missing {expected:?}: {sequence}");
        }
        let zenuml = mermaid_svg_with_appearance(
            "zenuml\n    title Sequence\n    @Actor Client\n    @Starter(Client)\n    A.method() {\n        B.call()\n    }",
            &colors(),
            16.0,
            milly_mermaid::Appearance::default(),
        )
        .expect("zenuml svg");
        for expected in ["Sequence", "Client", "A", "B", "method()", "call()", "<rect", "<path", "<line"] {
            assert!(zenuml.contains(expected), "Next ZenUML SVG missing {expected:?}: {zenuml}");
        }
    }

    #[test]
    fn mermaid_svg_keeps_flowchart_link_and_shape_semantics() {
        let svg = mermaid_svg_with(
            "flowchart LR\n    A(-Oval-) o--o B\n    B ---->|long| C\n    C ~~~ D\n",
            &colors(),
            16.0,
        )
        .expect("Next flowchart svg");
        assert!(svg.contains("<ellipse"), "ellipse shape should stay an ellipse: {svg}");
        assert!(svg.contains("long"), "long link label should survive: {svg}");
        assert!(
            svg.matches("<circle").count() >= 2,
            "o--o needs circle markers at both ends: {svg}"
        );
        assert_eq!(
            svg.matches("stroke-linejoin=\"round\"").count(),
            2,
            "invisible link must not draw an edge path: {svg}"
        );
    }

    #[test]
    fn next_mermaid_svg_covers_every_migrated_gallery_and_official_block() {
        let gallery = include_str!("../../../vault_test/Notes/Галерея Mermaid.md");
        let official = include_str!("../../native/testdata/mermaid-official.md");
        let mut migrated = 0usize;
        for body in [gallery, official]
            .into_iter()
            .flat_map(|text| text.split("```mermaid").skip(1))
            .filter_map(|rest| rest.find("```").map(|end| rest[..end].trim()))
        {
            if milly_mermaid::parse(body).is_none() {
                continue;
            }
            migrated += 1;
            let head = body.lines().next().unwrap_or_default();
            let svg = mermaid_svg_with_appearance(
                body,
                &colors(),
                16.0,
                milly_mermaid::Appearance::default(),
            )
            .unwrap_or_else(|| panic!("Next export failed for migrated block: {head}"));
            assert!(svg.contains("role=\"img\""), "{head}: exported SVG is missing its image role");
            assert!(svg.len() > 100, "{head}: exported SVG is unexpectedly tiny");
        }
        assert!(migrated >= 25, "expected broad migrated export coverage, got {migrated}");
    }
}

//! Math as a compile-time Milly plugin: RaTeX display list -> [`Scene`].
//!
//! Text glyphs are real glyph runs (font bytes + ids + positions), not strings.

mod font;

use std::sync::Arc;

use milly_api::{
    Brush, Color, Error, Glyph, GlyphFont, GlyphRun, Host, Manifest, PathSegment, Plugin, PluginId,
    Point, Rect, RenderRequest, Scene, SceneItem, Stroke,
};
use ratex_layout::{LayoutOptions, layout, to_display_list};
use ratex_types::{Color as Ink, DisplayItem, MathStyle, PathCommand};

const SCALE: f64 = 1.21;
const STROKE: f64 = 0.0375;

pub const MANIFEST: &str = r#"
id = "milly.math"
name = "Math"
version = "0.1.0"
api_version = 1
description = "Renders $$...$$ blocks as scenes"
"#;

pub struct Math;

impl Plugin for Math {
    fn id(&self) -> PluginId {
        PluginId::from("milly.math")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block("math".into(), Arc::new(render));
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let nodes = ratex_parser::parser::parse(request.body).ok()?;
    let list = to_display_list(&layout(
        &nodes,
        &LayoutOptions {
            style: MathStyle::Display,
            ..LayoutOptions::default()
        },
    ));
    if list.items.is_empty() || list.width <= 0.0 {
        return None;
    }
    let em = (f64::from(request.font_size()) * SCALE).min(request.width() / list.width);
    if !em.is_finite() || em <= 0.0 {
        return None;
    }
    let gap = f64::from(request.font_size()) * 0.5;
    let mut items = Vec::new();
    for item in &list.items {
        draw(item, em, gap, &mut items);
    }
    Some(Scene {
        items,
        hits: Vec::new(),
    })
}

fn draw(item: &DisplayItem, em: f64, gap: f64, out: &mut Vec<SceneItem>) {
    let at = |x: f64, y: f64| Point::new(x * em, y * em + gap);
    match item {
        DisplayItem::GlyphPath {
            x,
            y,
            scale,
            font,
            char_code,
            color,
        } => {
            let Some((face, id)) = font::glyph(font, *char_code) else {
                return;
            };
            let size = (em * scale) as f32;
            let tint = tint(color);
            let point = at(*x, *y);
            match out.last_mut() {
                Some(SceneItem::Glyphs(run))
                    if same_font(&run.font, &face) && run.size == size && run.color == tint =>
                {
                    run.glyphs.push(Glyph {
                        id,
                        x: point.x as f32,
                        y: point.y as f32,
                    });
                }
                _ => out.push(SceneItem::Glyphs(GlyphRun {
                    font: face,
                    size,
                    glyphs: vec![Glyph {
                        id,
                        x: point.x as f32,
                        y: point.y as f32,
                    }],
                    color: tint,
                })),
            }
        }
        DisplayItem::Line {
            x,
            y,
            width,
            thickness,
            color,
            dashed: _,
        } => {
            let rect = Rect::new(
                *x * em,
                y * em + gap - thickness / 2.0 * em,
                width * em,
                thickness * em,
            );
            out.push(SceneItem::Rect {
                rect,
                radius: 0.0,
                fill: Some(brush(color)),
                stroke: None,
            });
        }
        DisplayItem::Rect {
            x,
            y,
            width,
            height,
            color,
        } => out.push(SceneItem::Rect {
            rect: Rect::new(x * em, y * em + gap, width * em, height * em),
            radius: 0.0,
            fill: Some(brush(color)),
            stroke: None,
        }),
        DisplayItem::Path {
            x,
            y,
            commands,
            fill,
            color,
        } => {
            let segments = path(commands, |px, py| at(x + px, y + py));
            if segments.is_empty() {
                return;
            }
            let stroke = (!fill).then(|| Stroke::new(STROKE * em, brush(color)));
            out.push(SceneItem::Path {
                segments,
                fill: fill.then(|| brush(color)),
                stroke,
            });
        }
    }
}

fn same_font(left: &GlyphFont, right: &GlyphFont) -> bool {
    left.index == right.index && Arc::ptr_eq(&left.data, &right.data)
}

fn brush(color: &Ink) -> Brush {
    tint(color).map_or(Brush::Token("text".into()), Brush::Color)
}

fn tint(color: &Ink) -> Option<Color> {
    (*color != Ink::BLACK).then(|| {
        Color::rgba(
            (color.r * 255.0) as u8,
            (color.g * 255.0) as u8,
            (color.b * 255.0) as u8,
            (color.a * 255.0) as u8,
        )
    })
}

fn path(commands: &[PathCommand], at: impl Fn(f64, f64) -> Point) -> Vec<PathSegment> {
    let mut segments = Vec::new();
    for command in commands {
        match *command {
            PathCommand::MoveTo { x, y } => segments.push(PathSegment::MoveTo(at(x, y))),
            PathCommand::LineTo { x, y } => segments.push(PathSegment::LineTo(at(x, y))),
            PathCommand::QuadTo { x1, y1, x, y } => {
                segments.push(PathSegment::QuadTo(at(x1, y1), at(x, y)))
            }
            PathCommand::CubicTo {
                x1,
                y1,
                x2,
                y2,
                x,
                y,
            } => segments.push(PathSegment::CubicTo(at(x1, y1), at(x2, y2), at(x, y))),
            PathCommand::Close => segments.push(PathSegment::Close),
        }
    }
    segments
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("math manifest")
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::Approximate;

    fn request(body: &str) -> RenderRequest<'_> {
        RenderRequest {
            language: "math",
            body,
            context: milly_api::RenderContext {
                width: 400.0,
                font_size: 16.0,
                measure: &Approximate,
                notes: &[],
                plugins: &[],
                dataview: None,
                tasks: &[],
                document_path: None,
                links: &[],
                today: "",
                hour: 0,
            },
            base_views: &milly_api::NoBaseViews,
        }
    }

    #[test]
    fn a_formula_becomes_glyph_runs() {
        let scene = render(&request("x^2 + y^2 = z^2")).expect("scene");
        assert!(
            scene
                .items
                .iter()
                .any(|item| matches!(item, SceneItem::Glyphs(run) if !run.glyphs.is_empty()))
        );
    }

    #[test]
    fn broken_math_renders_nothing() {
        assert!(render(&request("\\frac{")).is_none());
    }
}

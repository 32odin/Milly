//! Fenced-block plugin scenes turned into an embed `Drawing`.

use masonry::core::BrushIndex;
use masonry::kurbo::{Affine, Point, Rect, Shape, Size, Stroke};
use masonry::parley::Layout;
use milly_api::Scene;

use super::super::markdown;
use super::tone::Paint;
use super::{Drawing, Font, Item, Spec};
use crate::ui::scene_paint::{self, Draw, Outline};

/// Convert a plugin scene into a drawing that fits `available` width. The whole
/// scene is scaled down when it is wider than the room.
pub fn scene(
    scene: &Scene,
    available: f64,
    make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>,
) -> Drawing {
    let draws = scene_paint::flatten(&scene.items);
    let bounds = scene_paint::bounds(&draws).unwrap_or_else(|| {
        Rect::from_origin_size(Point::ORIGIN, Size::new(available.max(1.0), 1.0))
    });
    let scale = if bounds.width() > available && available > 0.0 {
        available / bounds.width()
    } else {
        1.0
    };
    let at = Affine::translate((-bounds.x0 * scale, -bounds.y0 * scale)) * Affine::scale(scale);
    let mut items = Vec::new();
    convert(&draws, at, scale, make, &mut items);
    Drawing::new(bounds.height() * scale, items)
}

fn convert(
    draws: &[Draw],
    at: Affine,
    scale: f64,
    make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>,
    out: &mut Vec<Item>,
) {
    for draw in draws {
        match draw {
            Draw::Clip(rect, inner) => {
                let clip = at.transform_rect_bbox(*rect).to_path(0.1);
                let mut nested = Vec::new();
                convert(inner, at, scale, make, &mut nested);
                out.push(Item::Masked(clip, nested));
            }
            Draw::Shape {
                outline,
                fill,
                stroke,
            } => {
                let path = match outline {
                    Outline::Rounded(shape) => at * shape.to_path(0.1),
                    Outline::Path(path) => at * path.clone(),
                };
                if let Some(color) = fill {
                    out.push(Item::Path(path.clone(), Paint::Fixed(*color), None));
                }
                if let Some(edge) = stroke {
                    out.push(Item::Path(
                        path,
                        Paint::Fixed(edge.color),
                        Some(Stroke::new(edge.width * scale)),
                    ));
                }
            }
            Draw::Text {
                at: position,
                spans,
                size,
            } => {
                let px = (f64::from(*size) * scale).round().clamp(1.0, 255.0) as u8;
                let mut x = 0.0;
                for (text, color) in spans {
                    let layout = make(&Spec::plain(text, Font::Ui(px), markdown::TEXT));
                    let advance = f64::from(layout.width());
                    out.push(Item::PaintedText(
                        at * (*position + masonry::kurbo::Vec2::new(x, 0.0)),
                        layout,
                        *color,
                    ));
                    x += advance;
                }
            }
        }
    }
}

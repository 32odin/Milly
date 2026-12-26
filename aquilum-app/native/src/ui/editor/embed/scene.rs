//! Fenced-block plugin scenes turned into an embed `Drawing`.

use masonry::core::BrushIndex;
use masonry::imaging::record::Glyph;
use masonry::kurbo::{Affine, Point, Rect, Shape, Size, Stroke};
use masonry::parley::Layout;
use masonry::peniko::Color;
use milly_api::Scene;

use super::super::markdown;
use super::panel;
use super::tone::Paint;
use super::{Action, Drawing, Font, Item, Spec};
use crate::ui::scene_paint::{self, Draw, Outline};

/// Convert a plugin scene into a drawing that fits `available` width inside the
/// shared embed card. The whole scene is scaled down when it is wider than the
/// card's inner width.
pub fn scene(
    scene: &Scene,
    available: f64,
    make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>,
) -> Drawing {
    let draws = scene_paint::flatten(&scene.items);
    let inner = (available - panel::PAD * 2.0).max(1.0);
    let bounds = scene_paint::bounds(&draws).unwrap_or_else(|| {
        Rect::from_origin_size(Point::ORIGIN, Size::new(inner, 1.0))
    });
    let scale = if bounds.width() > inner && inner > 0.0 {
        inner / bounds.width()
    } else {
        1.0
    };
    let at = Affine::translate((panel::PAD - bounds.x0 * scale, panel::PAD - bounds.y0 * scale)) * Affine::scale(scale);
    let mut items = Vec::new();
    convert(&draws, at, scale, make, &mut items);
    let mut drawing = Drawing::card(available, bounds.height() * scale + panel::PAD * 2.0, items);
    drawing.hits = scene
        .hits
        .iter()
        .filter_map(|hit| {
            let action = hit_action(&hit.id)?;
            let rect = Rect::new(
                hit.rect.x,
                hit.rect.y,
                hit.rect.x + hit.rect.width,
                hit.rect.y + hit.rect.height,
            );
            Some((at.transform_rect_bbox(rect), action, None))
        })
        .collect();
    drawing
}

/// Hit ids use `<action>:<payload>`. Fenced blocks understand task toggles,
/// vault-note opens and inbox triage actions; file-backed plugin views handle
/// their own hit kinds.
fn hit_action(id: &str) -> Option<Action> {
    if let Some(target) = id.strip_prefix("open:") {
        let target = target.trim();
        if target.is_empty() || target.starts_with('/') || target.contains("..") {
            return None;
        }
        return Some(Action::Link {
            target: target.to_owned(),
        });
    }
    if let Some(rest) = id.strip_prefix("move:") {
        let (target, folder) = rest.split_once('|')?;
        let (target, folder) = (target.trim(), folder.trim());
        if target.is_empty()
            || target.starts_with('/')
            || target.contains("..")
            || aquilum_core::inbox::normalize_folder(folder).is_none()
        {
            return None;
        }
        return Some(Action::InboxMove {
            target: target.to_owned(),
            folder: folder.to_owned(),
        });
    }
    if let Some(rest) = id.strip_prefix("tag:") {
        let (target, tag) = rest.split_once('|')?;
        let (target, tag) = (target.trim(), tag.trim());
        if target.is_empty()
            || target.starts_with('/')
            || target.contains("..")
            || aquilum_core::inbox::normalize_tag(tag).is_none()
        {
            return None;
        }
        return Some(Action::InboxTag {
            target: target.to_owned(),
            tag: tag.to_owned(),
        });
    }
    if let Some(folder) = id.strip_prefix("new:") {
        let folder = folder.trim();
        if aquilum_core::inbox::normalize_folder(folder).is_none() {
            return None;
        }
        return Some(Action::InboxNew {
            folder: folder.to_owned(),
        });
    }
    if let Some(rest) = id.strip_prefix("review:") {
        let (target, rating) = rest.split_once('|')?;
        let (target, rating) = (target.trim(), rating.trim());
        if target.is_empty()
            || target.starts_with('/')
            || target.contains("..")
            || aquilum_core::fsrs::Rating::parse(rating).is_none()
        {
            return None;
        }
        return Some(Action::CardReview {
            target: target.to_owned(),
            rating: rating.to_owned(),
        });
    }
    if matches!(id, "undo:inbox" | "undo:fsrs" | "undo:files") {
        return Some(Action::InboxUndo);
    }
    let rest = id.strip_prefix("task:")?;
    let (target, line) = rest.rsplit_once('|')?;
    let line = line.parse::<usize>().ok()?;
    if target.trim().is_empty() || line == 0 {
        return None;
    }
    Some(Action::Task {
        target: target.to_owned(),
        line,
    })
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
            Draw::Glyphs(run) => {
                let face = scene_paint::font_data(run);
                let glyphs = scene_paint::glyph_list(run)
                    .into_iter()
                    .map(|glyph| {
                        let point = at * Point::new(f64::from(glyph.x), f64::from(glyph.y));
                        Glyph {
                            id: glyph.id,
                            x: point.x as f32,
                            y: point.y as f32,
                        }
                    })
                    .collect();
                let color = run
                    .color
                    .map(|color| Color::from_rgba8(color.r, color.g, color.b, color.a));
                out.push(Item::Glyphs(face, run.size * scale as f32, glyphs, color));
            }
            Draw::Image { rect, image } => {
                out.push(Item::FitImage(at.transform_rect_bbox(*rect), image.clone()));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use masonry::parley::Layout;
    use milly_api::{Brush, HitRegion, Rect as SceneRect, SceneItem};

    #[test]
    fn task_hits_become_clickable_actions() {
        let mut source = Scene::new();
        source.push(SceneItem::Rect {
            rect: SceneRect::new(0.0, 0.0, 140.0, 24.0),
            radius: 0.0,
            fill: Some(Brush::Token("surface".into())),
            stroke: None,
        });
        source.hits.push(HitRegion {
            id: "task:Notes/Plan.md|3".into(),
            rect: SceneRect::new(4.0, 4.0, 16.0, 16.0),
        });
        source.hits.push(HitRegion {
            id: "open:Notes/Plan.md".into(),
            rect: SceneRect::new(24.0, 4.0, 16.0, 16.0),
        });
        source.hits.push(HitRegion {
            id: "open:../escape.md".into(),
            rect: SceneRect::new(44.0, 4.0, 16.0, 16.0),
        });
        let drawing = scene(&source, 200.0, &mut |_: &Spec| Layout::default());
        assert_eq!(drawing.view, 200.0);
        assert_eq!(drawing.max_scroll(), 0.0);
        assert_eq!(drawing.height, 24.0 + panel::PAD * 2.0);
        assert_eq!(drawing.hits.len(), 2);
        let (rect, action, _) = &drawing.hits[0];
        assert_eq!(
            *action,
            Action::Task {
                target: "Notes/Plan.md".into(),
                line: 3,
            }
        );
        assert_eq!(*rect, Rect::new(4.0 + panel::PAD, 4.0 + panel::PAD, 20.0 + panel::PAD, 20.0 + panel::PAD));
        assert_eq!(
            drawing.hits[1].1,
            Action::Link {
                target: "Notes/Plan.md".into()
            }
        );
        assert!(hit_action("task:Plan.md|0").is_none());
        assert!(hit_action("task:|1").is_none());
    }

    #[test]
    fn inbox_triage_hits_become_actions_and_reject_escapes() {
        assert_eq!(
            hit_action("move:Inbox/Clip.md|Archive"),
            Some(Action::InboxMove {
                target: "Inbox/Clip.md".into(),
                folder: "Archive".into(),
            })
        );
        assert_eq!(
            hit_action("tag:Inbox/Clip.md|reading"),
            Some(Action::InboxTag {
                target: "Inbox/Clip.md".into(),
                tag: "reading".into(),
            })
        );
        assert_eq!(
            hit_action("new:Inbox"),
            Some(Action::InboxNew {
                folder: "Inbox".into(),
            })
        );
        assert_eq!(hit_action("undo:inbox"), Some(Action::InboxUndo));
        assert!(hit_action("move:Inbox/Clip.md|../escape").is_none());
        assert!(hit_action("move:../Clip.md|Archive").is_none());
        assert!(hit_action("tag:Inbox/Clip.md|two words").is_none());
        assert!(hit_action("new:../outside").is_none());
        assert!(hit_action("undo:other").is_none());
    }

    #[test]
    fn fsrs_review_hits_become_actions_and_accept_undo_aliases() {
        assert_eq!(
            hit_action("review:Cards/Go.md|good"),
            Some(Action::CardReview {
                target: "Cards/Go.md".into(),
                rating: "good".into(),
            })
        );
        assert_eq!(
            hit_action("review:Cards/Go.md|2"),
            Some(Action::CardReview {
                target: "Cards/Go.md".into(),
                rating: "2".into(),
            })
        );
        assert_eq!(hit_action("undo:fsrs"), Some(Action::InboxUndo));
        assert_eq!(hit_action("undo:files"), Some(Action::InboxUndo));
        assert!(hit_action("review:../Escape.md|good").is_none());
        assert!(hit_action("review:Cards/Go.md|unknown").is_none());
        assert!(hit_action("review:Cards/Go.md").is_none());
    }
}

//! Editor presentation primitives that sit between pure `milly-editor` models
//! and the native host.
//!
//! This crate may depend on Masonry/Parley and `milly-editor`, but never on the
//! native app, theme tokens, host services or plugin APIs.

pub mod caret;
pub mod layout;
pub mod media;
pub mod panel;
pub mod spacing;

use std::borrow::Cow;
use std::sync::Arc;

use masonry::core::BrushIndex;
use masonry::parley::{FontFamily, Layout};

const MONO_FONT_STACK: &str = "\"iA Writer Mono\", monospace, \"Segoe UI Emoji\", \"Apple Color Emoji\", \"Noto Color Emoji\", \"Segoe UI Symbol\", \"Cambria Math\", \"Apple Symbols\", \"STIX Two Math\", \"Noto Sans Math\", \"Noto Sans Symbols 2\", \"DejaVu Sans\"";

/// Cached editor font metrics and per-digit layouts.
#[derive(Clone)]
pub struct Fonts {
    pub size: f32,
    pub mono: FontFamily<'static>,
    pub ch: f32,
    pub mark: f32,
    pub space: f32,
    pub line: f32,
    pub digits: Arc<Vec<Layout<BrushIndex>>>,
    pub callouts: bool,
    pub tags: bool,
}

impl Fonts {
    pub fn new(size: f32, callouts: bool, tags: bool) -> Fonts {
        Fonts {
            size,
            mono: FontFamily::Source(Cow::Borrowed(MONO_FONT_STACK)),
            ch: 0.0,
            mark: 0.0,
            space: 0.0,
            line: 0.0,
            digits: Default::default(),
            callouts,
            tags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_start_unmeasured_with_requested_flavors() {
        let fonts = Fonts::new(18.0, true, false);
        assert_eq!(fonts.size, 18.0);
        assert_eq!((fonts.ch, fonts.mark, fonts.space, fonts.line), (0.0, 0.0, 0.0, 0.0));
        assert!(fonts.callouts && !fonts.tags);
        assert!(fonts.digits.is_empty());
    }
}

pub mod frame {
    use milly_editor::markdown::Frame;

    use crate::Fonts;

    #[derive(Clone, Copy, Debug, PartialEq)]
    pub struct FrameMetrics {
        pub pad: f64,
        pub list_start: f64,
        pub list_level: f64,
        pub quote_bar: f64,
    }

    fn base(frame: &Frame, fonts: &Fonts, m: FrameMetrics) -> f64 {
        if frame.quote > 0 {
            return 0.0;
        }
        frame.list.map_or(0.0, |nest| m.list_start + m.list_level * nest.level as f64 + f64::from(fonts.ch) * nest.width as f64)
    }

    fn at(frame: &Frame, line: &str, level: u8) -> usize {
        line[frame.inset..].match_indices('>').nth(usize::from(level).saturating_sub(1)).map_or(0, |(at, _)| at)
    }

    fn shell(frame: &Frame, line: &str, k: u8, fonts: &Fonts, m: FrameMetrics) -> f64 {
        base(frame, fonts, m) + at(frame, line, frame.outer) as f64 * f64::from(fonts.ch) + f64::from(k.saturating_sub(1)) * m.pad
    }

    fn left(frame: &Frame, line: &str, fonts: &Fonts, m: FrameMetrics) -> f64 {
        match frame.panels {
            0 => base(frame, fonts, m),
            panels => shell(frame, line, panels + 1, fonts, m),
        }
    }

    fn prefix(frame: &Frame, line: &str, fonts: &Fonts) -> f64 {
        let marks = usize::from(frame.quote - frame.panel);
        f64::from(fonts.mark) * marks as f64 + f64::from(fonts.space) * (frame.marker - frame.cut(line) - marks) as f64
    }

    pub fn shell_at(frame: &Frame, line: &str, k: u8, fonts: &Fonts, m: FrameMetrics) -> f64 {
        shell(frame, line, k, fonts, m)
    }

    pub fn origin(frame: &Frame, line: &str, fonts: &Fonts, m: FrameMetrics) -> f64 {
        left(frame, line, fonts, m) + if frame.quote > frame.panel { m.quote_bar } else { 0.0 }
    }

    pub fn right(frame: &Frame, m: FrameMetrics) -> f64 {
        f64::from(frame.panels) * m.pad
    }

    pub fn x(frame: &Frame, line: &str, fonts: &Fonts, m: FrameMetrics) -> f64 {
        origin(frame, line, fonts, m) + prefix(frame, line, fonts)
    }

    pub fn bar(frame: &Frame, line: &str, level: u8, fonts: &Fonts, m: FrameMetrics) -> f64 {
        left(frame, line, fonts, m) + (frame.inset + at(frame, line, level)).saturating_sub(frame.cut(line)) as f64 * f64::from(fonts.ch)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn frame_metrics_compute_quote_list_and_panel_offsets() {
            let fonts = Fonts::new(16.0, true, true);
            let m = FrameMetrics { pad: 16.0, list_start: 12.0, list_level: 24.0, quote_bar: 3.0 };
            let frame = Frame { quote: 1, inset: 0, marker: 2, lead: 2, ..Frame::default() };
            assert_eq!(origin(&frame, "> a", &fonts, m), 3.0);
            assert_eq!(right(&frame, m), 0.0);
        }
    }
}

pub mod paint {
    use masonry::core::BrushIndex;
    use masonry::imaging::{PaintSink, Painter};
    use masonry::kurbo::{Rect, RoundedRect, Vec2};
    use masonry::parley::{Affinity, Cursor, Layout, LineMetrics, Selection};
    use masonry::peniko::Color;

    const CODE_PAD_Y: f64 = 2.0;
    const CODE_RADIUS: f64 = 2.0;

    pub fn fill_range(painter: &mut Painter<'_, impl PaintSink + ?Sized>, layout: &Layout<BrushIndex>, range: &std::ops::Range<usize>, origin: Vec2, pad_x: f64, color: Color) {
        for (bounds, _) in range_rects(layout, range.start, range.end) {
            let Some(m) = line_at(layout, (bounds.y0 + bounds.y1) / 2.0) else { continue };
            let (top, bottom) = (f64::from(m.content_block_min_coord) - CODE_PAD_Y, f64::from(m.content_block_max_coord) + CODE_PAD_Y);
            let shape = RoundedRect::new(bounds.x0 - pad_x, top, bounds.x1 + pad_x, bottom, CODE_RADIUS) + origin;
            painter.fill(shape, color).draw();
        }
    }

    pub fn range_rects(layout: &Layout<BrushIndex>, from: usize, to: usize) -> Vec<(Rect, usize)> {
        let selection = Selection::new(Cursor::from_byte_index(layout, from, Affinity::Downstream), Cursor::from_byte_index(layout, to, Affinity::Upstream));
        selection.geometry(layout).into_iter().map(|(b, line)| (Rect::new(b.x0, b.y0, b.x1, b.y1), line)).collect()
    }

    pub fn x_at(layout: &Layout<BrushIndex>, offset: usize) -> f64 {
        Cursor::from_byte_index(layout, offset, Affinity::Downstream).geometry(layout, 0.0).x0
    }

    pub fn line_at(layout: &Layout<BrushIndex>, y: f64) -> Option<LineMetrics> {
        let y = y as f32;
        layout.lines().map(|l| *l.metrics()).find(|m| m.block_min_coord <= y && y < m.block_max_coord)
    }

    pub fn line_middle(layout: &Layout<BrushIndex>) -> f64 {
        layout.lines().next().map_or(0.0, |l| f64::from(l.metrics().block_min_coord + l.metrics().block_max_coord) / 2.0)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use masonry::core::StyleSet;
        use masonry::parley::{FontContext, LayoutContext};

        #[test]
        fn layout_geometry_maps_offsets_and_line_bounds() {
            let mut fcx = FontContext::default();
            let mut lcx = LayoutContext::new();
            let styles = StyleSet::new(16.0);
            let mut builder = lcx.ranged_builder(&mut fcx, "hello", 1.0, true);
            for prop in styles.inner().values() {
                builder.push_default(prop.to_owned());
            }
            let mut layout = builder.build("hello");
            layout.break_all_lines(None);
            let start = x_at(&layout, 0);
            let end = x_at(&layout, 5);
            assert!(end >= start, "{start} -> {end}");
            assert!(!range_rects(&layout, 0, 3).is_empty());
            let middle = line_middle(&layout);
            assert!(line_at(&layout, middle).is_some());
        }
    }
}

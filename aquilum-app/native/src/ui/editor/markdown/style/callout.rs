use std::ops::Range;

use masonry::core::{BrushIndex, StyleProperty};
use masonry::parley::{FontWeight, RangedBuilder};

use super::super::super::embed::panel::{self, ICON_GAP, PAD, Tone};
use super::super::Decor;
use super::super::blocks::Frame;
use super::super::metrics::Fonts;
use super::builder::{hide, push};

pub(super) fn style_callout(builder: &mut RangedBuilder<'_, BrushIndex>, frame: &Frame, text: &str, range: &Range<usize>, tone: Tone, fonts: &Fonts, decor: &mut Decor) {
    push(builder, StyleProperty::Brush(tone.brush()), range.start..text.len());
    push(builder, StyleProperty::FontWeight(FontWeight::BOLD), range.start..text.len());
    if text[range.end..].trim().is_empty() {
        let name = range.start + 2..range.start + text[range.clone()].find(']').unwrap_or(2);
        hide(builder, range.start..name.start, 0.0);
        hide(builder, name.end..range.end, 0.0);
    } else {
        hide(builder, range.clone(), 0.0);
    }
    let scale = panel::callout_scale(fonts.line);
    let pad = panel::callout_header_pad(fonts.line, scale);
    let gap = PAD * scale;
    let icon = panel::callout_icon(scale);
    decor.x += icon + ICON_GAP * scale;
    decor.pad = (pad, pad + if frame.closes > 0 { f64::from(frame.closes - 1) * gap } else { gap });
}

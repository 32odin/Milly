use masonry::core::{BrushIndex, StyleProperty};
use masonry::parley::{FontWeight, RangedBuilder};

use super::super::brushes::SYNTAX;
use super::super::metrics::{Fonts, heading_size};
use milly_editor::markdown::closing_hashes;
use super::builder::{hide, push};

pub(super) fn style_heading(builder: &mut RangedBuilder<'_, BrushIndex>, text: &str, from: usize, level: u8, marker: usize, shown: bool, fonts: &Fonts) {
    push(builder, StyleProperty::FontSize(heading_size(level, fonts.size)), from..text.len());
    push(builder, StyleProperty::FontWeight(FontWeight::BOLD), from..text.len());
    let closing = closing_hashes(text, from + marker);
    if shown {
        push(builder, StyleProperty::Brush(SYNTAX), from..from + marker);
        push(builder, StyleProperty::Brush(SYNTAX), closing);
    } else {
        hide(builder, from..from + marker, 0.0);
        hide(builder, closing, 0.0);
    }
}

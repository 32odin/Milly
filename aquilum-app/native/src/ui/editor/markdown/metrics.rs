use masonry::core::BrushIndex;
use masonry::parley::{FontFamily, Layout};

use crate::ui::tokens::size;

pub const LIST_START: f64 = size::SPACE_12;
pub const LIST_LEVEL: f64 = size::SPACE_24;
pub const QUOTE_BAR: f64 = size::SPACE_3;
pub const QUOTE_INSET: f64 = size::SPACE_2;
pub const BULLET: f64 = size::SPACE_5;
pub(super) const INLINE_CODE_PADDING: f32 = size::SPACE_4 as f32;
pub(super) const TAG_PADDING: f32 = size::CHIP_PADDING_X as f32;
pub(super) const COLLAPSED: f32 = 0.001;
pub const CHECKBOX: f32 = size::SIZE_20 as f32;
pub(super) const CHECKBOX_RADIUS: f64 = size::RADIUS_LG;
pub(super) const BOX_CHARS: usize = 3;
pub(super) const TAB_SIZE: f32 = 4.0;
pub(super) const SCRIPT: f32 = 0.75;
pub(super) const WARNING_ICON: f32 = 0.875;
pub(super) const WARNING_GAP: f32 = 0.25;
pub(super) const WARNING_BASELINE: f32 = 0.8;
pub(super) const WARNING_STROKE: f64 = size::BORDER_2;

/// Editor heading sizes come from the component tokens and follow the
/// configured editor font size.
pub(super) fn heading_size(level: u8, base: f32) -> f32 {
    let reference = size::EDITOR_FONT_SIZE as f32;
    let token = match level {
        1 => size::EDITOR_HEADING_1_SIZE,
        2 => size::EDITOR_HEADING_2_SIZE,
        _ => size::EDITOR_HEADING_3_SIZE,
    };
    base * token as f32 / reference
}

#[derive(Clone)]
pub struct Fonts {
    pub size: f32,
    pub mono: FontFamily<'static>,
    pub ch: f32,
    pub mark: f32,
    pub space: f32,
    pub line: f32,
    pub digits: std::sync::Arc<Vec<Layout<BrushIndex>>>,
    pub callouts: bool,
    pub tags: bool,
}

impl Fonts {
    pub fn new(size: f32, callouts: bool, tags: bool) -> Fonts {
        Fonts { size, mono: crate::ui::theme::editor_font("iA Writer Mono"), ch: 0.0, mark: 0.0, space: 0.0, line: 0.0, digits: Default::default(), callouts, tags }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_headings_follow_the_component_tokens_and_font_size() {
        assert!((heading_size(1, 16.0) - size::EDITOR_HEADING_1_SIZE as f32).abs() < 0.01);
        assert!((heading_size(2, 16.0) - size::EDITOR_HEADING_2_SIZE as f32).abs() < 0.01);
        assert_eq!(heading_size(3, 16.0), 16.0);
        assert!((heading_size(1, 24.0) - size::EDITOR_HEADING_1_SIZE as f32 * 1.5).abs() < 0.01);
    }
}

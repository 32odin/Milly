use crate::ui::tokens::size;
use milly_editor_ui::spacing::{BlockSpacing, TypeTokens};

pub use milly_editor_ui::Fonts;

const TOKENS: TypeTokens = TypeTokens {
    reference: size::EDITOR_FONT_SIZE as f32,
    heading_sizes: [
        size::EDITOR_HEADING_1_SIZE as f32,
        size::EDITOR_HEADING_2_SIZE as f32,
        size::EDITOR_HEADING_3_SIZE as f32,
        size::EDITOR_HEADING_4_SIZE as f32,
        size::EDITOR_HEADING_5_SIZE as f32,
        size::EDITOR_HEADING_6_SIZE as f32,
    ],
    heading_spaces: [
        (size::EDITOR_HEADING_1_SPACE_TOP, size::EDITOR_HEADING_1_SPACE_BOTTOM),
        (size::EDITOR_HEADING_2_SPACE_TOP, size::EDITOR_HEADING_2_SPACE_BOTTOM),
        (size::EDITOR_HEADING_3_SPACE_TOP, size::EDITOR_HEADING_3_SPACE_BOTTOM),
    ],
    list_gap: size::EDITOR_LIST_ITEM_GAP,
};

pub const LIST_START: f64 = size::EDITOR_LIST_PADDING_INLINE_START;
pub const LIST_LEVEL: f64 = size::EDITOR_LIST_INDENT_WIDTH;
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
    TOKENS.heading_size(level, base)
}

pub(crate) fn block_spacing(base: f32) -> BlockSpacing {
    TOKENS.block_spacing(base)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_headings_follow_the_component_tokens_and_font_size() {
        let sizes = [1, 2, 3, 4, 5, 6].map(|level| heading_size(level, 16.0));
        let tokens = [
            size::EDITOR_HEADING_1_SIZE,
            size::EDITOR_HEADING_2_SIZE,
            size::EDITOR_HEADING_3_SIZE,
            size::EDITOR_HEADING_4_SIZE,
            size::EDITOR_HEADING_5_SIZE,
            size::EDITOR_HEADING_6_SIZE,
        ];
        for (size, token) in sizes.iter().zip(tokens) {
            assert!((size - token as f32).abs() < 0.01);
        }
        assert!(sizes.windows(2).all(|pair| pair[0] > pair[1]), "every heading level is distinct: {sizes:?}");
        assert!(sizes[0] > sizes[1] && sizes[1] > sizes[2] && sizes[2] > 16.0, "H2/H3 stand apart from body text: {sizes:?}");
        assert!((heading_size(1, 24.0) - size::EDITOR_HEADING_1_SIZE as f32 * 1.5).abs() < 0.01);
    }

    #[test]
    fn heading_and_list_spacing_use_component_tokens_and_scale_with_font_size() {
        assert_eq!(TOKENS.heading_space(1, 16.0), (size::EDITOR_HEADING_1_SPACE_TOP, size::EDITOR_HEADING_1_SPACE_BOTTOM));
        assert_eq!(TOKENS.heading_space(2, 16.0), (size::EDITOR_HEADING_2_SPACE_TOP, size::EDITOR_HEADING_2_SPACE_BOTTOM));
        assert_eq!(TOKENS.heading_space(3, 16.0), (size::EDITOR_HEADING_3_SPACE_TOP, size::EDITOR_HEADING_3_SPACE_BOTTOM));
        assert_eq!(TOKENS.heading_space(4, 16.0), (0.0, 0.0));
        assert_eq!(TOKENS.heading_space(1, 24.0), (24.0, 12.0));
        assert_eq!(TOKENS.list_item_gap(16.0), size::EDITOR_LIST_ITEM_GAP);
        assert_eq!(TOKENS.list_item_gap(24.0), 6.0);
    }
}

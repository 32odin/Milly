//! Pure vertical rhythm rules for editor blocks.
//!
//! Token values and font-size scaling stay in the native host; this module
//! applies the block/edge rules (heading levels, first/last line clamping and
//! list-item gaps).

use milly_editor::markdown::Block;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BlockSpacing {
    /// `(top, bottom)` space for H1, H2 and H3.
    pub headings: [(f64, f64); 3],
    pub list_gap: f64,
}

/// Design-token values and font-size scaling rules for editor block rhythm.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeTokens {
    pub reference: f32,
    pub heading_sizes: [f32; 6],
    /// `(top, bottom)` space for H1, H2 and H3.
    pub heading_spaces: [(f64, f64); 3],
    pub list_gap: f64,
}

impl TypeTokens {
    /// Heading size at `base` font size, following component tokens.
    pub fn heading_size(&self, level: u8, base: f32) -> f32 {
        let index = match level {
            1 => 0,
            2 => 1,
            3 => 2,
            4 => 3,
            5 => 4,
            _ => 5,
        };
        base * self.heading_sizes[index] / self.reference
    }

    /// Vertical breathing room around H1-H3, scaled with the editor font size.
    /// Other levels keep the plain line rhythm.
    pub fn heading_space(&self, level: u8, base: f32) -> (f64, f64) {
        let Some(&(top, bottom)) = level
            .checked_sub(1)
            .and_then(|index| self.heading_spaces.get(usize::from(index)))
        else {
            return (0.0, 0.0);
        };
        let scale = f64::from(base) / f64::from(self.reference);
        ((top * scale).round(), (bottom * scale).round())
    }

    pub fn list_item_gap(&self, base: f32) -> f64 {
        let scale = f64::from(base) / f64::from(self.reference);
        (self.list_gap * scale).round()
    }

    pub fn block_spacing(&self, base: f32) -> BlockSpacing {
        BlockSpacing {
            headings: [
                self.heading_space(1, base),
                self.heading_space(2, base),
                self.heading_space(3, base),
            ],
            list_gap: self.list_item_gap(base),
        }
    }
}

/// Vertical padding around a block line. Headings breathe above and below
/// H1-H3, list items get a small symmetric gap, and the first/last document
/// lines drop outer heading space.
pub fn block_padding(
    block: &Block,
    line: usize,
    count: usize,
    spacing: BlockSpacing,
) -> (f64, f64) {
    match block {
        Block::Heading { level, .. } => {
            let Some(&(mut top, mut bottom)) = usize::from(*level)
                .checked_sub(1)
                .and_then(|index| spacing.headings.get(index))
            else {
                return (0.0, 0.0);
            };
            if line == 0 {
                top = 0.0;
            }
            if line + 1 == count {
                bottom = 0.0;
            }
            (top, bottom)
        }
        Block::Item(_) => (spacing.list_gap, spacing.list_gap),
        _ => (0.0, 0.0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_editor::markdown::State;

    fn spacing() -> BlockSpacing {
        BlockSpacing {
            headings: [(24.0, 12.0), (18.0, 8.0), (12.0, 6.0)],
            list_gap: 4.0,
        }
    }

    #[test]
    fn headings_use_level_tokens_and_drop_outer_edges() {
        let s = spacing();
        let h1 = Block::Heading {
            level: 1,
            marker: 1,
        };
        let h2 = Block::Heading {
            level: 2,
            marker: 2,
        };
        let h4 = Block::Heading {
            level: 4,
            marker: 4,
        };
        assert_eq!(block_padding(&h1, 1, 5, s), (24.0, 12.0));
        assert_eq!(block_padding(&h1, 0, 5, s), (0.0, 12.0));
        assert_eq!(block_padding(&h1, 4, 5, s), (24.0, 0.0));
        assert_eq!(block_padding(&h1, 0, 1, s), (0.0, 0.0));
        assert_eq!(block_padding(&h2, 1, 5, s), (18.0, 8.0));
        assert_eq!(block_padding(&h4, 1, 5, s), (0.0, 0.0));
    }

    #[test]
    fn type_tokens_scale_heading_sizes_and_rhythm_with_base_font_size() {
        let tokens = TypeTokens {
            reference: 16.0,
            heading_sizes: [24.0, 20.0, 18.0, 17.0, 16.0, 15.0],
            heading_spaces: [(24.0, 12.0), (18.0, 8.0), (12.0, 6.0)],
            list_gap: 4.0,
        };
        assert!((tokens.heading_size(1, 16.0) - 24.0).abs() < 0.01);
        assert!((tokens.heading_size(1, 24.0) - 36.0).abs() < 0.01);
        assert!((tokens.heading_size(0, 16.0) - 15.0).abs() < 0.01);
        assert_eq!(tokens.heading_space(1, 24.0), (36.0, 18.0));
        assert_eq!(tokens.heading_space(4, 16.0), (0.0, 0.0));
        assert_eq!(tokens.list_item_gap(24.0), 6.0);
        assert_eq!(
            tokens.block_spacing(16.0),
            BlockSpacing {
                headings: [(24.0, 12.0), (18.0, 8.0), (12.0, 6.0)],
                list_gap: 4.0
            }
        );
    }

    #[test]
    fn list_items_get_the_gap_and_other_blocks_stay_flat() {
        let s = spacing();
        let mut state = State::default();
        let (_, item) = state.step("- item", None);
        assert_eq!(block_padding(&item, 0, 1, s), (4.0, 4.0));
        assert_eq!(block_padding(&Block::Text, 0, 1, s), (0.0, 0.0));
    }
}

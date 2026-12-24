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
    fn list_items_get_the_gap_and_other_blocks_stay_flat() {
        let s = spacing();
        let mut state = State::default();
        let (_, item) = state.step("- item", None);
        assert_eq!(block_padding(&item, 0, 1, s), (4.0, 4.0));
        assert_eq!(block_padding(&Block::Text, 0, 1, s), (0.0, 0.0));
    }
}

//! Shared interaction-state colours for rows, links and cards.
//!
//! Hovered and selected/current items must never look identical: selection
//! uses the accent tint, while a pointer hover on an unselected item uses the
//! neutral surface hover.

use masonry::peniko::Color;

use crate::ui::theme;

/// Fill for a row, link item or card. `selected` wins over `hovered`.
pub fn row_fill(hovered: bool, selected: bool) -> Color {
    let t = theme::current();
    if selected {
        t.bg_accent_subtle
    } else if hovered {
        t.bg_surface_hover
    } else {
        Color::TRANSPARENT
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selected_and_hovered_rows_never_share_a_fill() {
        let hovered = row_fill(true, false);
        let selected = row_fill(false, true);
        assert_eq!(row_fill(false, false), Color::TRANSPARENT);
        assert_ne!(hovered, selected, "hover must be distinguishable from selection");
        assert_eq!(row_fill(true, true), selected, "selection wins over hover");
    }
}

//! Shared card chrome for editor embeds: code, math and Mermaid panels.

use masonry::imaging::Painter;
use masonry::kurbo::{Rect, RoundedRect};

use super::panel;
use crate::ui::tokens::size;

pub const RADIUS: f64 = size::RADIUS_2XL;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Surface,
    Glow,
}

/// Paints the common surface, border and optional diagram glow, and returns
/// the inner rounded shape used to clip content.
pub fn paint(painter: &mut Painter<'_>, rect: Rect, style: Style) -> RoundedRect {
    panel::frame(painter, rect, style == Style::Glow)
}

#[cfg(test)]
mod tests {
    use super::{RADIUS, Style};
    use crate::ui::editor::embed::panel;
    use crate::ui::tokens::size;

    #[test]
    fn all_embed_cards_share_one_radius() {
        assert_eq!(RADIUS, size::RADIUS_2XL);
        assert_eq!(panel::RADIUS, RADIUS);
        assert_ne!(Style::Surface, Style::Glow);
    }
}

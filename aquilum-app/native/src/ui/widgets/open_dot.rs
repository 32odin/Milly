//! Open-note indicator shared by the file tree and search results.

use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Circle, Point};

use crate::ui::theme;
use crate::ui::tokens::size;

/// Horizontal space a row must reserve for the indicator and its halo.
pub const RESERVE: f64 = size::SPACE_12;

pub const CORE_RADIUS: f64 = size::SPACE_3;
pub const HALO_RADIUS: f64 = size::SPACE_5;

/// Paints a compact accent dot with a soft halo around it.
pub fn paint<S: PaintSink + ?Sized>(painter: &mut Painter<'_, S>, center: Point) {
    let t = theme::current();
    painter.fill(Circle::new(center, HALO_RADIUS), t.bg_accent_subtle).draw();
    painter.fill(Circle::new(center, CORE_RADIUS), t.text_accent).draw();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_open_dot_is_larger_than_a_plain_bullet_and_has_a_halo() {
        assert!(CORE_RADIUS > size::SPACE_2, "the open-note dot should grow slightly");
        assert!(HALO_RADIUS > CORE_RADIUS, "the halo extends past the core");
        assert!(RESERVE >= HALO_RADIUS * 2.0, "rows reserve room for the whole halo");
    }
}

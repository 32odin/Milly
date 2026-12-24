//! Parley-facing caret hit-testing and movement primitives.

use std::ops::Range;

use masonry::core::BrushIndex;
use masonry::kurbo::Point;
use masonry::parley::{Affinity, Cursor, Layout, Selection};

use milly_editor::caret::{nearest_boundary, on_boundary};

pub fn hit(layout: &Layout<BrushIndex>, text: &str, at: Point) -> (usize, Affinity) {
    let cursor = Cursor::from_point(layout, at.x as f32, at.y as f32);
    (nearest_boundary(text, cursor.index()), cursor.affinity())
}

pub fn unit(layout: &Layout<BrushIndex>, text: &str, at: Point, count: u8) -> Range<usize> {
    match count {
        2 => Selection::word_from_point(layout, at.x as f32, at.y as f32).text_range(),
        3.. => 0..text.len(),
        _ => {
            let (index, _) = hit(layout, text, at);
            index..index
        }
    }
}

pub fn step(
    layout: &Layout<BrushIndex>,
    text: &str,
    from: Cursor,
    forward: bool,
    word: bool,
) -> Cursor {
    let advance = |cursor: Cursor| match (forward, word) {
        (true, false) => cursor.next_visual(layout),
        (false, false) => cursor.previous_visual(layout),
        (true, true) => cursor.next_visual_word(layout),
        (false, true) => cursor.previous_visual_word(layout),
    };
    let mut moved = advance(from);
    while !on_boundary(text, moved.index()) {
        let next = advance(moved);
        if next.index() == moved.index() {
            break;
        }
        moved = next;
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;
    use masonry::core::StyleSet;
    use masonry::parley::{FontContext, LayoutContext};

    fn layout(text: &str) -> Layout<BrushIndex> {
        let mut fcx = FontContext::default();
        let mut lcx = LayoutContext::new();
        let styles = StyleSet::new(16.0);
        let mut builder = lcx.ranged_builder(&mut fcx, text, 1.0, true);
        for prop in styles.inner().values() {
            builder.push_default(prop.to_owned());
        }
        let mut layout = builder.build(text);
        layout.break_all_lines(Some(500.0));
        layout
    }

    #[test]
    fn hit_and_unit_map_points_to_text_boundaries() {
        let laid = layout("hello world");
        let point = Point::new(8.0, 8.0);
        let (index, _) = hit(&laid, "hello world", point);
        assert!(index <= "hello world".len());
        let one = unit(&laid, "hello world", point, 1);
        assert!(one.is_empty() && one.start <= "hello world".len());
        assert_eq!(unit(&laid, "hello world", point, 3), 0.."hello world".len());
        let word = unit(&laid, "hello world", Point::new(18.0, 8.0), 2);
        assert!(word.start < word.end && word.end <= "hello world".len());
    }

    #[test]
    fn step_advances_on_grapheme_and_text_boundaries() {
        let laid = layout("hello world");
        let start = Cursor::from_byte_index(&laid, 0, Affinity::Downstream);
        let next = step(&laid, "hello world", start, true, false);
        assert!(next.index() > 0 && on_boundary("hello world", next.index()));
        let previous = step(&laid, "hello world", next, false, false);
        assert_eq!(previous.index(), 0);
    }
}

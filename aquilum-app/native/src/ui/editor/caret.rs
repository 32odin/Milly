use std::ops::Range;

use masonry::core::BrushIndex;
use masonry::kurbo::Point;
use masonry::parley::{Affinity, Cursor, Layout, Selection};

pub use milly_editor::caret::{around, erase_range, nearest_boundary, on_boundary};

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

pub fn step(layout: &Layout<BrushIndex>, text: &str, from: Cursor, forward: bool, word: bool) -> Cursor {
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

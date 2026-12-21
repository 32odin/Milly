use std::ops::Range;

use masonry::accesskit::{Node, Role};
pub(super) use masonry::core::keyboard::{Key, KeyState};
pub(super) use masonry::core::Ime;
pub(super) use masonry::imaging::Painter;
pub(super) use masonry::kurbo::{Affine, Axis, Point, Rect, Size, Vec2};
pub(super) use masonry::parley::{Affinity, BoundingBox, Cursor, Layout, Selection};
pub(super) use masonry::core::BrushIndex;
pub(super) use super::markdown;
pub(super) use super::document::{Fold, Paragraph};
pub(super) use super::markdown::Block;
pub(super) use super::history::Kind;
pub(super) use crate::ui::tokens::size;
use masonry::core::{
    AccessCtx, ActionCtx, ChildrenIds, ComposeCtx, ErasedAction, CursorIcon, EventCtx, LayoutCtx, MeasureCtx, PaintCtx,
    PointerEvent, PropertiesMut, PropertiesRef, QueryCtx, RegisterCtx, StyleProperty, StyleSet, TextEvent, Update,
    UpdateCtx, Widget, WidgetId, WidgetMut,
};
use masonry::layout::{LenReq, Length};
use crate::ui::editor::TextAction;

use super::document::Document;
use super::markdown::Fonts;
use super::history::History;

pub(super) fn replace_highlight_step(
    history: &mut History,
    history_len: usize,
    start: usize,
    removed: String,
    inserted: String,
    before: (usize, usize),
    after: (usize, usize),
) {
    let step = crate::ui::editor::history::Step {
        changes: vec![crate::ui::editor::change::Change { at: start, removed, inserted }],
        before,
        after,
        kind: Kind::Other,
        time: std::time::Instant::now(),
    };
    history.replace_since(history_len, step);
}

mod api;
mod build;
mod block_bar;
mod caret;
mod code;
mod edit;
mod find;
mod matching;
pub use find::Status;
pub use matching::Search;
mod format;
mod geometry;
use geometry::{rect, visible};
mod grips;
mod ime;
mod keys;
mod lifecycle;
mod line_numbers;
mod links;
mod media;
mod menu;
mod multicursor;
mod outline;
mod pages;
mod pairs;
mod paste;
mod pointer;
mod primary;
pub use paste::Smart;
#[cfg(any(target_os = "android", test))]
pub use paste::is_bare_url;
mod select;
mod selection_highlight;
mod state;
pub use state::TextEditor;
mod spell;
mod suggest;
mod table;
#[cfg(test)]
mod testing;
mod vim;
mod widget_events;
mod widget_impl;
mod widget_layout;
mod widget_paint;

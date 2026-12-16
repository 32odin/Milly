//! Thin adapter: block classification lives in `milly-editor`; only layout
//! metrics stay in native.

mod frame;

pub use frame::FrameLayout;
pub use milly_editor::markdown::blocks::{Block, Callout, Frame, Item, LIST_CALLOUT_SYMBOLS, State};
#[cfg(test)]
pub use milly_editor::markdown::blocks::classify;

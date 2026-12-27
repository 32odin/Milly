//! Thin adapter: the pure table model lives in `milly-editor`.

pub use milly_editor::table::{Align, DEFAULT_ROW, MIN_COL, MIN_ROW, Range2, Table};
#[cfg(test)]
pub use milly_editor::table::DEFAULT_COL;

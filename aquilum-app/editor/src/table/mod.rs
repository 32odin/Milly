//! Pure Markdown table model, parsing/serialization and structural edits.

mod columns;
mod markdown;
mod merge;
mod model;
mod ops;
mod structure;
mod syntax;

pub use columns::{NARROWEST, fit, fit_with_minimum};
pub use markdown::parse_with;
pub use model::{Align, DEFAULT_COL, DEFAULT_ROW, MIN_COL, MIN_ROW, Range2, Table};
pub use ops::{Applied, Command, Move, apply_command, command_context, down, next, range_text, valid_gap};
pub use syntax::{is_meta, is_row, is_separator};

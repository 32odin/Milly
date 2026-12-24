//! Thin adapter: pure caret boundaries live in `milly-editor`, Parley-facing
//! hit/unit/step geometry in `milly-editor-ui`.

pub use milly_editor::caret::{around, erase_range};
pub use milly_editor_ui::caret::{hit, step, unit};

//! Thin adapter: changes and text diffing live in `milly-editor`.

pub use milly_editor::change::*;

pub fn between(old: &crop::Rope, new: &crop::Rope) -> Vec<Change> {
    milly_editor::change::between(&old.to_string(), &new.to_string())
}

//! Next Mermaid backend placeholder (shared parser/model/layout).
//!
//! It intentionally returns `None` until the first family is implemented; the
//! engine switch stays internal so no dead setting is shown to users.

use masonry::core::BrushIndex;
use masonry::parley::Layout;

use super::super::{Drawing, Spec};

pub(super) fn render(_source: &str, _available: f64, _print: bool, _make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    None
}

//! Pure document indexing primitives: line offsets, cached line heights and
//! sparse per-line caches.

mod heights;
mod lines;
mod sparse;

pub use heights::Heights;
pub use lines::Lines;
pub use sparse::Sparse;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fold {
    #[default]
    None,
    Head,
    Member,
    Above,
    Below,
}

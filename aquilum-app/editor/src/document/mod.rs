//! Pure document indexing primitives: line offsets, cached line heights and
//! sparse per-line caches.

pub mod align;
mod blocks;
pub mod classify;
mod checkpoints;
pub mod estimate;
mod heights;
mod lines;
pub mod ranges;
pub mod reveal;
pub mod runs;
mod scan;
mod sparse;
mod walker;
pub mod window;

pub use blocks::Blocks;
pub use checkpoints::Checkpoints;
pub use heights::Heights;
pub use lines::Lines;
pub use scan::Batcher;
pub use sparse::Sparse;
pub use walker::Walker;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fold {
    #[default]
    None,
    Head,
    Member,
    Above,
    Below,
}

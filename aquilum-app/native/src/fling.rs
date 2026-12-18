//! Native adapter for the pure `milly-fling` crate.
//!
//! Touch/touchpad input handling and scroll routing stay in `native`; the pure
//! trail sampling and fling physics live in `milly-fling`. Re-exporting keeps
//! existing `crate::fling::*` imports source-compatible.

pub use milly_fling::*;

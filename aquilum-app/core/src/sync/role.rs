//! Thin adapter: pure cloud role protocol lives in `milly-sync`.

pub use milly_sync::role::{assign, settle};
#[cfg(test)]
pub use milly_sync::role::{COPY, MAIN};

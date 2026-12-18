//! Thin adapter: vault path helpers live in `aquilum-core::paths`.

pub use aquilum_core::paths::{absolute, join, percent_decode, relative};
#[cfg(target_os = "android")]
pub use aquilum_core::paths::tree_folder;

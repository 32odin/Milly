//! Native adapter for `aquilum-core::state_file`.
//!
//! Loading is re-exported directly; saving reports failures through the
//! native notice channel with the caller-provided object description.

use std::path::Path;

use serde::Serialize;

pub use aquilum_core::state_file::load;

pub fn save<T: Serialize>(path: &Path, value: &T, what: &str) {
    if let Err(error) = aquilum_core::state_file::save(path, value) {
        report!("не удалось сохранить {what}: {error}");
    }
}

//! Thin adapter: vault path helpers live in `aquilum-core::paths`.

pub use aquilum_core::paths::{absolute, join, percent_decode, relative};
#[cfg(target_os = "android")]
pub use aquilum_core::paths::tree_folder;

use std::sync::atomic::{AtomicBool, Ordering};

static PORTABLE: AtomicBool = AtomicBool::new(false);

/// Remember whether this process runs from a portable folder. Disables
/// system-level integrations (startup entry, self-updater) for the process.
pub fn set_portable(portable: bool) {
    PORTABLE.store(portable, Ordering::Relaxed);
}

pub fn portable() -> bool {
    PORTABLE.load(Ordering::Relaxed)
}

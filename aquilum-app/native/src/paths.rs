//! Thin adapter: vault path helpers live in `aquilum-core::paths`.

pub use aquilum_core::paths::{absolute, join, percent_decode, relative};
#[cfg(target_os = "android")]
pub use aquilum_core::paths::tree_folder;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

static PORTABLE: AtomicBool = AtomicBool::new(false);

/// Resolve the app data folder: an explicit `--data-dir`, or a named profile
/// under `<app-data>/profiles/<name>`, or the default app-data/portable folder.
pub fn app_data_dir(profile: Option<&str>, explicit: Option<&Path>) -> Result<PathBuf, String> {
    let executable = std::env::current_exe().ok();
    if let Some(profile) = profile {
        aquilum_core::paths::validate_profile(profile)
            .map_err(|reason| crate::i18n::t_with("error.invalidProfile", &[("reason", &reason)]))?;
        let base = aquilum_core::paths::resolve_data_dir(crate::workspace::APP_ID, None, executable.as_deref())
            .ok_or_else(|| crate::i18n::t("error.dataDirMissing"))?;
        return aquilum_core::paths::profile_dir(&base, profile)
            .map_err(|reason| crate::i18n::t_with("error.invalidProfile", &[("reason", &reason)]));
    }
    aquilum_core::paths::resolve_data_dir(crate::workspace::APP_ID, explicit, executable.as_deref())
        .ok_or_else(|| crate::i18n::t("error.dataDirMissing"))
}

/// Remember whether this process runs from a portable folder. Disables
/// system-level integrations (startup entry, self-updater) for the process.
pub fn set_portable(portable: bool) {
    PORTABLE.store(portable, Ordering::Relaxed);
}

pub fn portable() -> bool {
    PORTABLE.load(Ordering::Relaxed)
}

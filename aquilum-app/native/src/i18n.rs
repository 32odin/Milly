//! Native adapter for the pure `milly-i18n` crate.
//!
//! Locale JSON and translation logic live in the crate; tests share the
//! native theme mutex through this adapter.

pub use milly_i18n::*;

/// Test helper: lock the shared theme state and switch the interface language.
#[cfg(test)]
pub fn locked(language: &str) -> std::sync::MutexGuard<'static, ()> {
    let lock = crate::ui::theme::test_lock();
    set_language(language);
    lock
}

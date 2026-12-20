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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn localized_error_messages_resolve_in_both_languages() {
        let _lock = locked("en");
        let keys = [
            "error.writeFailed",
            "error.readInterrupted",
            "error.dataDirMissing",
            "error.eventLoopFailed",
            "graph.errors.readFailed",
            "update.errors.missingVersion",
            "update.errors.unsupportedPlatform",
            "update.errors.missingBuild",
            "update.errors.missingSignature",
            "update.errors.installerNotStarted",
            "update.errors.macosNotBundle",
            "update.errors.macosNoBundleFolder",
            "update.errors.macosNoUpdateBundle",
            "update.errors.appImageOnly",
        ];
        let english: Vec<(&str, String)> = keys.iter().map(|key| (*key, t(key))).collect();
        for (key, value) in &english {
            assert_ne!(value, key, "missing English text for {key}");
        }
        assert_eq!(
            t_with("update.errors.missingBuild", &[("target", "windows-x86_64")]),
            "latest.json has no build for windows-x86_64"
        );
        set_language("ru");
        for (key, value) in &english {
            let russian = t(key);
            assert_ne!(russian, *key, "missing Russian text for {key}");
            assert_ne!(russian, *value, "untranslated key {key}");
        }
        assert_eq!(
            t_with("update.errors.missingBuild", &[("target", "windows-x86_64")]),
            "в latest.json нет сборки для windows-x86_64"
        );
    }
}

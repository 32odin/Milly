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
            "error.saveFailedFile",
            "error.saveStateFailed",
            "error.readInterrupted",
            "error.dataDirMissing",
            "error.eventLoopFailed",
            "error.missingValue",
            "error.invalidSize",
            "error.unknownArgument",
            "error.fileConflict",
            "error.alreadyExists",
            "error.android.dataDir",
            "error.android.eventLoop",
            "error.android.noUpdateFile",
            "error.android.installer",
            "error.android.document",
            "error.api.replyTooLarge",
            "error.api.missingMethod",
            "error.api.invalidArguments",
            "error.api.coreNotOpened",
            "error.api.appsDisabled",
            "graph.errors.readFailed",
            "pdfExport.errors.noScene",
            "pdfExport.errors.pageSize",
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
        assert_eq!(
            t_with("error.android.eventLoop", &[("message", "boom")]),
            "event loop failed: boom"
        );
        assert_eq!(
            t_with("error.api.replyTooLarge", &[("limit", "512")]),
            "The reply is larger than 512 KB and does not fit into an Android call: narrow the request"
        );
        assert_eq!(
            t_with("error.unknownArgument", &[("argument", "--oops")]),
            "unknown argument --oops"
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
        assert_eq!(
            t_with("error.android.eventLoop", &[("message", "boom")]),
            "цикл событий: boom"
        );
        assert_eq!(
            t_with("error.api.replyTooLarge", &[("limit", "512")]),
            "Ответ больше 512 КБ и не помещается в вызов Android: сузьте запрос"
        );
    }
}

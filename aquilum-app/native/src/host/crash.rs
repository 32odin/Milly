use aquilum_core::log::append;

static CRASH_LOG: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();

pub(crate) fn report(message: &str) {
    if cfg!(debug_assertions) {
        eprintln!("{message}");
    }
    let Some(file) = CRASH_LOG.get() else { return };
    let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
    append(file, &format!("[{stamp}] {message}\n"));
}

pub(super) fn install_crash_log(file: std::path::PathBuf) {
    let _ = CRASH_LOG.set(file.clone());
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let backtrace = std::backtrace::Backtrace::force_capture();
        let thread = std::thread::current().name().unwrap_or("?").to_owned();
        let stamp = chrono::Local::now().format("%Y-%m-%d %H:%M:%S");
        let entry = format!("[{stamp}] поток {thread}: {info}\n{backtrace}\n\n");
        append(&file, &entry);

        let copied = crate::clipboard::copy(entry.clone());
        if crate::native_dialog::confirm(&crash_title(), &crash_prompt(copied)) {
            crate::system::restart();
        }

        default(info);
    }));
}

fn crash_title() -> String {
    crate::i18n::t("error.appTitle")
}

fn crash_prompt(copied: bool) -> String {
    crate::i18n::t(if copied { "error.crashPromptCopied" } else { "error.crashPrompt" })
}

#[cfg(test)]
mod tests {
    #[test]
    fn crash_dialog_follows_the_interface_language() {
        let _lock = crate::i18n::locked("en");
        assert_eq!(super::crash_title(), "Oops, the app crashed!");
        assert!(super::crash_prompt(true).contains("Restart Milly?"));
        crate::i18n::set_language("ru");
        assert_eq!(super::crash_title(), "Упс, приложение упало!");
        assert!(super::crash_prompt(false).contains("Перезапустить Milly?"));
    }
}

use std::io::Write;
use std::path::Path;

pub const UPDATE_DIR: &str = "milly-update";

/// Remove only this profile's own stale update attempt directory.
pub fn cleanup_attempt(data_dir: &Path) {
    let dir = data_dir.join(UPDATE_DIR);
    if dir.is_dir() {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Append one line to the persistent update handoff log. Logging must never
/// prevent an update from starting, so all I/O errors are ignored.
pub(crate) fn append_log(path: &Path, line: &str) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) else {
        return;
    };
    let millis = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_millis());
    let _ = writeln!(file, "[{millis}] {line}");
}

/// Wait for this process to exit before replacing its executable, then run
/// the signed installer silently and relaunch app. Never kill by image name:
/// that could terminate the helper itself or another Milly window.
#[cfg(target_os = "windows")]
pub(super) fn update_script(pid: u32, log: Option<&Path>) -> String {
    let log_path = log.map(|path| path.display().to_string().replace('"', "'"));
    let log_setup = log_path
        .as_deref()
        .map(|path| format!("set \"log={path}\"\r\n"))
        .unwrap_or_default();
    let log_line = |line: &str| {
        if log_path.is_some() {
            format!("if defined log (>>\"%log%\" echo {line})\r\n")
        } else {
            String::new()
        }
    };
    let wait_log = log_line("[helper] waiting for pid %pid%");
    let timeout_log = log_line("[helper] pid still running; terminating");
    let start_log = log_line("[helper] starting installer");
    let exit_log = log_line("[helper] installer exited code %code%");
    format!(
        "@echo off\r\nsetlocal\r\ncd /d \"%~dp0\"\r\nset \"pid={pid}\"\r\n{log_setup}{wait_log}for /l %%i in (1,1,30) do (\r\n  tasklist /FI \"PID eq %pid%\" /NH 2>nul | find \"%pid%\" >nul\r\n  if errorlevel 1 goto run\r\n  ping 127.0.0.1 -n 2 >nul\r\n)\r\n{timeout_log}taskkill /F /PID %pid% >nul 2>&1\r\n:run\r\n{start_log}\"Milly-setup.exe\" /S /R\r\nset \"code=%errorlevel%\"\r\n{exit_log}"
    )
}

#[cfg(target_os = "windows")]
pub fn apply(
    payload: &Path,
    before_exit: impl FnOnce(),
    log: Option<&Path>,
    data_dir: &Path,
) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, w};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let log_line = |line: &str| {
        if let Some(path) = log {
            append_log(path, line);
        }
    };
    let dir = data_dir.join(UPDATE_DIR);
    let elevated = needs_elevation();
    log_line(&format!("handoff start pid={} elevated={elevated} dir={}", std::process::id(), dir.display()));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(error) = std::fs::create_dir_all(&dir) {
        log_line(&format!("temp dir failed: {error}"));
        return Err(error.to_string());
    }
    let installer = dir.join("Milly-setup.exe");
    if let Err(error) = std::fs::copy(payload, &installer) {
        log_line(&format!("installer copy failed: {error}"));
        return Err(error.to_string());
    }
    let _ = std::fs::remove_file(payload);
    let bat = dir.join("update.bat");
    if let Err(error) = std::fs::write(&bat, update_script(std::process::id(), log)) {
        log_line(&format!("helper script write failed: {error}"));
        return Err(error.to_string());
    }
    log_line("helper files written; saving notes");
    before_exit();
    log_line("notes saved; launching helper");
    if elevated {
        let started = unsafe {
            ShellExecuteW(
                None,
                w!("runas"),
                w!("cmd.exe"),
                &HSTRING::from("/d /c update.bat"),
                &HSTRING::from(dir.as_os_str()),
                SW_HIDE,
            )
        };
        if started.0 as isize <= 32 {
            let code = (started.0 as isize).to_string();
            log_line(&format!("elevated helper launch failed: {code}"));
            return Err(crate::i18n::t_with("update.errors.installerNotStarted", &[("code", &code)]));
        }
        log_line("elevated helper launched");
    } else {
        let mut command = Command::new("cmd.exe");
        command
            .arg("/d")
            .arg("/c")
            .arg("update.bat")
            .current_dir(&dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(CREATE_NO_WINDOW);
        if let Err(error) = command.spawn() {
            log_line(&format!("helper spawn failed: {error}"));
            return Err(crate::i18n::t_with(
                "update.errors.installerNotStarted",
                &[("code", &error.to_string())],
            ));
        }
        log_line("helper spawned; exiting");
    }
    std::process::exit(0);
}

#[cfg(target_os = "windows")]
fn needs_elevation() -> bool {
    if let Ok(exe) = std::env::current_exe()
        && let Some(parent) = exe.parent()
    {
        let probe = parent.join(format!(".write_probe_{}", std::process::id()));
        if std::fs::write(&probe, b"").is_err() {
            return true;
        }
        let _ = std::fs::remove_file(&probe);
        return false;
    }
    false
}

#[cfg(target_os = "macos")]
pub fn apply(
    payload: &Path,
    before_exit: impl FnOnce(),
    _log: Option<&Path>,
    _data_dir: &Path,
) -> Result<(), String> {
    let bundle = crate::system::app_path()
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
        .ok_or_else(|| crate::i18n::t("update.errors.macosNotBundle"))?;
    let parent = bundle.parent().ok_or_else(|| crate::i18n::t("update.errors.macosNoBundleFolder"))?;
    let staging = parent.join(format!(".{UPDATE_DIR}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let file = std::fs::File::open(payload).map_err(|e| e.to_string())?;
    let gz = flate2::read::GzDecoder::new(file);
    super::tar::unpack(gz, &staging)?;
    let _ = std::fs::remove_file(payload);
    let fresh = std::fs::read_dir(&staging)
        .map_err(|e| e.to_string())?
        .flatten()
        .map(|e| e.path())
        .find(|p| p.extension().is_some_and(|x| x == "app"))
        .ok_or_else(|| crate::i18n::t("update.errors.macosNoUpdateBundle"))?;
    before_exit();
    let backup = parent.join(format!(".milly-old-{}", std::process::id()));
    std::fs::rename(&bundle, &backup).map_err(|e| e.to_string())?;
    if let Err(error) = std::fs::rename(&fresh, &bundle) {
        let _ = std::fs::rename(&backup, &bundle);
        return Err(error.to_string());
    }
    let _ = std::fs::remove_dir_all(&backup);
    let _ = std::fs::remove_dir_all(&staging);
    crate::system::restart();
    std::process::exit(0);
}

pub fn supported() -> bool {
    cfg!(any(target_os = "windows", target_os = "macos", target_os = "android")) || crate::system::appimage().is_some()
}

#[cfg(target_os = "android")]
pub fn apply(
    payload: &Path,
    _before_exit: impl FnOnce(),
    _log: Option<&Path>,
    _data_dir: &Path,
) -> Result<(), String> {
    crate::android::install_update(payload)
}

#[cfg(target_os = "linux")]
pub fn apply(
    payload: &Path,
    before_exit: impl FnOnce(),
    _log: Option<&Path>,
    _data_dir: &Path,
) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let image = crate::system::appimage().ok_or_else(|| crate::i18n::t("update.errors.appImageOnly"))?;
    let fresh = image.with_extension(format!("update-{}", std::process::id()));
    if let Err(error) = std::fs::copy(payload, &fresh) {
        let _ = std::fs::remove_file(&fresh);
        return Err(error.to_string());
    }
    let _ = std::fs::remove_file(payload);
    if let Err(error) = std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o755)) {
        let _ = std::fs::remove_file(&fresh);
        return Err(error.to_string());
    }
    before_exit();
    if let Err(error) = std::fs::rename(&fresh, &image) {
        let _ = std::fs::remove_file(&fresh);
        return Err(error.to_string());
    }
    crate::system::restart();
    std::process::exit(0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handoff_log_appends_stage_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("update-handoff.log");
        append_log(&path, "stage one");
        append_log(&path, "stage two");
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("stage one"));
        assert!(text.contains("stage two"));
        assert_eq!(text.lines().count(), 2);
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn update_helper_waits_for_this_pid_and_runs_the_installer() {
        let script = update_script(4242, None);
        assert!(script.contains("set \"pid=4242\""));
        assert!(script.contains("tasklist /FI \"PID eq %pid%\" /NH 2>nul | find \"%pid%\" >nul"));
        assert!(script.contains("taskkill /F /PID %pid%"));
        assert!(script.contains("\"Milly-setup.exe\" /S /R"));
        assert!(!script.contains("/im "), "must not kill every Milly process by image name");
        assert!(!script.contains(">>\"%log%\""), "no log redirection when no log path is given");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn update_helper_logs_its_stages_to_the_handoff_log() {
        let log = Path::new(r"C:\Users\Test User\AppData\update-handoff.log");
        let script = update_script(4242, Some(log));
        assert!(script.contains("set \"log=C:\\Users\\Test User\\AppData\\update-handoff.log\""));
        assert!(script.contains(">>\"%log%\" echo [helper] waiting for pid %pid%"));
        assert!(script.contains(">>\"%log%\" echo [helper] starting installer"));
        assert!(script.contains("set \"code=%errorlevel%\""));
        assert!(script.contains(">>\"%log%\" echo [helper] installer exited code %code%"));
    }
}

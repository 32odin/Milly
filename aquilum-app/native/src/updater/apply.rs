pub const UPDATE_DIR: &str = "milly-update";

/// Wait for this process to exit before replacing its executable, then run
/// the signed installer silently and relaunch app. Never kill by image name:
/// that could terminate the helper itself or another Milly window.
#[cfg(target_os = "windows")]
pub(super) fn update_script(pid: u32) -> String {
    format!(
        "@echo off\r\nsetlocal\r\ncd /d \"%~dp0\"\r\nset \"pid={pid}\"\r\nfor /l %%i in (1,1,30) do (\r\n  tasklist /FI \"PID eq %pid%\" /NH 2>nul | find \"%pid%\" >nul\r\n  if errorlevel 1 goto run\r\n  ping 127.0.0.1 -n 2 >nul\r\n)\r\ntaskkill /F /PID %pid% >nul 2>&1\r\n:run\r\n\"Milly-setup.exe\" /S /R\r\n"
    )
}

#[cfg(target_os = "windows")]
pub fn apply(payload: &[u8], before_exit: impl FnOnce()) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, w};
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let dir = std::env::temp_dir().join(UPDATE_DIR);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let installer = dir.join("Milly-setup.exe");
    std::fs::write(&installer, payload).map_err(|e| e.to_string())?;
    let bat = dir.join("update.bat");
    std::fs::write(&bat, update_script(std::process::id())).map_err(|e| e.to_string())?;
    let elevated = needs_elevation();
    before_exit();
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
            return Err(crate::i18n::t_with("update.errors.installerNotStarted", &[("code", &code)]));
        }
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
            return Err(crate::i18n::t_with(
                "update.errors.installerNotStarted",
                &[("code", &error.to_string())],
            ));
        }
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
pub fn apply(payload: &[u8], before_exit: impl FnOnce()) -> Result<(), String> {
    let bundle = crate::system::app_path()
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
        .ok_or_else(|| crate::i18n::t("update.errors.macosNotBundle"))?;
    let parent = bundle.parent().ok_or_else(|| crate::i18n::t("update.errors.macosNoBundleFolder"))?;
    let staging = parent.join(format!(".{UPDATE_DIR}"));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| e.to_string())?;
    let gz = flate2::read::GzDecoder::new(payload);
    super::tar::unpack(gz, &staging)?;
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
pub fn apply(payload: &[u8], _before_exit: impl FnOnce()) -> Result<(), String> {
    crate::android::install_update(payload)
}

#[cfg(target_os = "linux")]
pub fn apply(payload: &[u8], before_exit: impl FnOnce()) -> Result<(), String> {
    use std::os::unix::fs::PermissionsExt;
    let image = crate::system::appimage().ok_or_else(|| crate::i18n::t("update.errors.appImageOnly"))?;
    let fresh = image.with_extension("update");
    std::fs::write(&fresh, payload).map_err(|e| e.to_string())?;
    std::fs::set_permissions(&fresh, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    before_exit();
    std::fs::rename(&fresh, &image).map_err(|e| e.to_string())?;
    crate::system::restart();
    std::process::exit(0);
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;

    #[test]
    fn update_helper_waits_for_this_pid_and_runs_the_installer() {
        let script = update_script(4242);
        assert!(script.contains("set \"pid=4242\""));
        assert!(script.contains("tasklist /FI \"PID eq %pid%\" /NH 2>nul | find \"%pid%\" >nul"));
        assert!(script.contains("taskkill /F /PID %pid%"));
        assert!(script.contains("\"Milly-setup.exe\" /S /R"));
        assert!(!script.contains("/im "), "must not kill every Milly process by image name");
    }
}

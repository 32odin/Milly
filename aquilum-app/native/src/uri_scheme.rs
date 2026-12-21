//! Register the `milly://` URL scheme so browser capture links can start the app.

#[cfg(target_os = "windows")]
mod platform {
    use windows::Win32::Foundation::ERROR_SUCCESS;
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_CREATE_SUB_KEY, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE,
        REG_SZ, RegCloseKey, RegCreateKeyExW, RegSetValueExW,
    };
    use windows::core::{HSTRING, PCWSTR};

    pub fn register(exe: &str) -> bool {
        let mut base = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &HSTRING::from(r"Software\Classes\milly"),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_CREATE_SUB_KEY | KEY_SET_VALUE,
                None,
                &mut base,
                None,
            )
        };
        if status != ERROR_SUCCESS {
            return false;
        }
        let mut ok = set(base, "", "URL:Milly Capture Protocol")
            && set(base, "URL Protocol", "")
            && set(base, "DefaultIcon", &format!("{exe},0"));
        let mut command = HKEY::default();
        let status = unsafe {
            RegCreateKeyExW(
                base,
                &HSTRING::from(r"shell\open\command"),
                None,
                PCWSTR::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                None,
                &mut command,
                None,
            )
        };
        if status == ERROR_SUCCESS {
            ok &= set(command, "", &format!("\"{exe}\" \"%1\""));
            unsafe {
                let _ = RegCloseKey(command);
            }
        } else {
            ok = false;
        }
        unsafe {
            let _ = RegCloseKey(base);
        }
        ok
    }

    fn set(key: HKEY, name: &str, value: &str) -> bool {
        let name = HSTRING::from(name);
        let text: Vec<u8> = value
            .encode_utf16()
            .chain([0])
            .flat_map(u16::to_le_bytes)
            .collect();
        unsafe { RegSetValueExW(key, &name, None, REG_SZ, Some(&text)) == ERROR_SUCCESS }
    }
}

/// Point the user's `milly://` protocol handler at this executable. Failures
/// are ignored: the app still works when the scheme is registered by a package.
pub fn register() {
    #[cfg(target_os = "windows")]
    if let Some(exe) = crate::system::app_path() {
        let _ = platform::register(&exe.to_string_lossy());
    }
}

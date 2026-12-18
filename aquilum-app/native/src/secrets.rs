//! Native OS-key adapter for the pure `milly-secrets` crate.
//!
//! The encrypted store format and atomic persistence live in `milly-secrets`.
//! This module owns only the platform key backend (Windows DPAPI) and returns
//! an unavailable store with an explicit warning when no secure backend exists.

use std::path::Path;

use base64::Engine as _;

pub use milly_secrets::{FILE, KEY_FILE, SecretStore};

/// Open the app-wide secret store, loading or creating the protected OS key.
pub fn open(data_dir: &Path) -> SecretStore {
    match load_or_create_key(&data_dir.join(KEY_FILE)) {
        Ok(key) => SecretStore::open_with_key(data_dir, key),
        Err(reason) => SecretStore::unavailable(data_dir, reason),
    }
}

#[cfg(target_os = "windows")]
fn load_or_create_key(path: &Path) -> Result<[u8; 32], String> {
    if path.exists() {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("cannot read secret key: {error}"))?;
        let blob = base64::engine::general_purpose::STANDARD
            .decode(text.trim())
            .map_err(|error| format!("cannot decode secret key: {error}"))?;
        let raw = unprotect(&blob)?;
        return raw
            .try_into()
            .map_err(|_| "secret key has the wrong length".to_string());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot create secret key folder: {error}"))?;
    }
    let mut key = [0u8; 32];
    key[..16].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    key[16..].copy_from_slice(uuid::Uuid::new_v4().as_bytes());
    let protected = protect(&key)?;
    let text = base64::engine::general_purpose::STANDARD.encode(protected);
    aquilum_core::files::document::write_content_atomic(path, &text, None)
        .map_err(|error| format!("cannot write secret key: {error}"))?;
    Ok(key)
}

#[cfg(not(target_os = "windows"))]
fn load_or_create_key(_path: &Path) -> Result<[u8; 32], String> {
    Err("secure OS key storage is not available on this platform".into())
}

#[cfg(target_os = "windows")]
fn take_blob(output: &windows::Win32::Security::Cryptography::CRYPT_INTEGER_BLOB) -> Vec<u8> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    let bytes = unsafe { std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec() };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    bytes
}

#[cfg(target_os = "windows")]
fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptProtectData};
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptProtectData(
            &input,
            windows::core::PCWSTR::null(),
            None,
            None,
            None,
            0,
            &mut output,
        )
        .map_err(|error| format!("OS key protection failed: {error}"))?;
    }
    Ok(take_blob(&output))
}

#[cfg(target_os = "windows")]
fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Security::Cryptography::{CRYPT_INTEGER_BLOB, CryptUnprotectData};
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&input, None, None, None, None, 0, &mut output)
            .map_err(|error| format!("OS key unprotection failed: {error}"))?;
    }
    Ok(take_blob(&output))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "windows")]
    #[test]
    fn the_platform_key_is_protected_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = open(dir.path());
        assert!(store.warning().is_none(), "{:?}", store.warning());
        store.set("demo.token", "tok-123").unwrap();
        assert!(dir.path().join(KEY_FILE).is_file());
        let key_text = std::fs::read_to_string(dir.path().join(KEY_FILE)).unwrap();
        assert!(!key_text.is_empty());
        let reloaded = open(dir.path());
        assert_eq!(
            reloaded.values().get("demo.token").map(String::as_str),
            Some("tok-123")
        );
    }
}

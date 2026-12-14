//! App-level secret storage (W7.54).
//!
//! Secrets live outside every vault, under the app data directory. The file is
//! encrypted with a random 256-bit key; on Windows that key is protected with
//! the user's DPAPI blob before it is written next to the store. When no secure
//! OS key backend is available the store is unavailable and callers must show
//! an explicit warning instead of writing plaintext.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde::{Deserialize, Serialize};

const FILE: &str = "secrets.json";
const KEY_FILE: &str = "secrets.key";
const VERSION: u32 = 1;

#[derive(Debug, Serialize, Deserialize)]
struct Envelope {
    version: u32,
    nonce: String,
    ciphertext: String,
    mac: String,
}

/// Encrypted app-wide secret store, keyed by stable name.
pub struct SecretStore {
    path: PathBuf,
    key: Option<[u8; 32]>,
    values: BTreeMap<String, String>,
    warning: Option<String>,
}

impl SecretStore {
    /// Open the store in the app data directory. If no secure key backend is
    /// available the returned store is read-only-empty and carries a warning.
    pub fn open(data_dir: &Path) -> Self {
        let path = data_dir.join(FILE);
        match load_or_create_key(&data_dir.join(KEY_FILE)) {
            Ok(key) => Self::load_with_key(path, key),
            Err(reason) => SecretStore {
                path,
                key: None,
                values: BTreeMap::new(),
                warning: Some(reason),
            },
        }
    }

    #[cfg(test)]
    pub(crate) fn open_with_key(data_dir: &Path, key: [u8; 32]) -> Self {
        Self::load_with_key(data_dir.join(FILE), key)
    }

    fn load_with_key(path: PathBuf, key: [u8; 32]) -> Self {
        let mut store = SecretStore {
            path,
            key: Some(key),
            values: BTreeMap::new(),
            warning: None,
        };
        match std::fs::read_to_string(&store.path) {
            Ok(text) => match decrypt(&key, &text) {
                Ok(values) => store.values = values,
                Err(error) => {
                    store.warning = Some(format!("cannot read secret store: {error}"));
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                store.warning = Some(format!("cannot read secret store: {error}"));
            }
        }
        store
    }

    #[cfg(test)]
    pub fn available(&self) -> bool {
        self.key.is_some()
    }

    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    pub fn names(&self) -> Vec<String> {
        self.values.keys().cloned().collect()
    }

    #[cfg(test)]
    pub fn get(&self, name: &str) -> Option<String> {
        self.values.get(name).cloned()
    }

    pub fn values(&self) -> BTreeMap<String, String> {
        self.values.clone()
    }

    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let previous = self.values.insert(name.to_owned(), value.to_owned());
        if let Err(error) = self.save() {
            match previous {
                Some(previous) => {
                    self.values.insert(name.to_owned(), previous);
                }
                None => {
                    self.values.remove(name);
                }
            }
            return Err(error);
        }
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        let previous = self.values.remove(name);
        if let Err(error) = self.save() {
            if let Some(previous) = previous {
                self.values.insert(name.to_owned(), previous);
            }
            return Err(error);
        }
        Ok(())
    }

    fn save(&mut self) -> Result<(), String> {
        let Some(key) = self.key else {
            return Err(self
                .warning
                .clone()
                .unwrap_or_else(|| "secure secret storage is unavailable".into()));
        };
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create secret store folder: {error}"))?;
        }
        let text = encrypt(&key, &self.values)?;
        aquilum_core::files::document::write_content_atomic(&self.path, &text, None)
            .map_err(|error| format!("cannot write secret store: {error}"))?;
        self.warning = None;
        Ok(())
    }
}

fn encrypt(key: &[u8; 32], values: &BTreeMap<String, String>) -> Result<String, String> {
    let plain = serde_json::to_vec(values).map_err(|error| error.to_string())?;
    let nonce = *uuid::Uuid::new_v4().as_bytes();
    let cipher = xor_stream(&derive(key, "encryption"), &nonce, &plain);
    let mac = blake3::keyed_hash(&derive(key, "authentication"), &mac_input(&nonce, &cipher));
    let envelope = Envelope {
        version: VERSION,
        nonce: base64::engine::general_purpose::STANDARD.encode(nonce),
        ciphertext: base64::engine::general_purpose::STANDARD.encode(&cipher),
        mac: base64::engine::general_purpose::STANDARD.encode(mac.as_bytes()),
    };
    serde_json::to_string_pretty(&envelope).map_err(|error| error.to_string())
}

fn decrypt(key: &[u8; 32], text: &str) -> Result<BTreeMap<String, String>, String> {
    let envelope: Envelope = serde_json::from_str(text).map_err(|error| error.to_string())?;
    if envelope.version != VERSION {
        return Err(format!("unsupported secret store version {}", envelope.version));
    }
    let nonce: [u8; 16] = base64::engine::general_purpose::STANDARD
        .decode(&envelope.nonce)
        .map_err(|error| error.to_string())?
        .try_into()
        .map_err(|_| "bad secret store nonce".to_string())?;
    let cipher = base64::engine::general_purpose::STANDARD
        .decode(&envelope.ciphertext)
        .map_err(|error| error.to_string())?;
    let mac = base64::engine::general_purpose::STANDARD
        .decode(&envelope.mac)
        .map_err(|error| error.to_string())?;
    let expected = blake3::keyed_hash(
        &derive(key, "authentication"),
        &mac_input(&nonce, &cipher),
    );
    if !same_bytes(&mac, expected.as_bytes()) {
        return Err("wrong key or damaged secret store".into());
    }
    let plain = xor_stream(&derive(key, "encryption"), &nonce, &cipher);
    serde_json::from_slice(&plain).map_err(|error| error.to_string())
}

fn derive(key: &[u8; 32], purpose: &str) -> [u8; 32] {
    blake3::derive_key(&format!("milly secrets v1 {purpose}"), key)
}

fn mac_input(nonce: &[u8; 16], cipher: &[u8]) -> Vec<u8> {
    let mut input = Vec::with_capacity(nonce.len() + cipher.len());
    input.extend_from_slice(nonce);
    input.extend_from_slice(cipher);
    input
}

fn xor_stream(key: &[u8; 32], nonce: &[u8; 16], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (index, chunk) in data.chunks(32).enumerate() {
        let mut input = [0u8; 24];
        input[..16].copy_from_slice(nonce);
        input[16..].copy_from_slice(&(index as u64).to_le_bytes());
        let block = blake3::keyed_hash(key, &input);
        for (byte, mask) in chunk.iter().zip(block.as_bytes()) {
            out.push(byte ^ mask);
        }
    }
    out
}

fn same_bytes(left: &[u8], right: &[u8]) -> bool {
    left.len() == right.len()
        && left
            .iter()
            .zip(right)
            .fold(0u8, |diff, (a, b)| diff | (a ^ b))
            == 0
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
fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CryptProtectData,
    };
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
    let result = unsafe {
        std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec()
    };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(result)
}

#[cfg(target_os = "windows")]
fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
    use windows::Win32::Foundation::{HLOCAL, LocalFree};
    use windows::Win32::Security::Cryptography::{
        CRYPT_INTEGER_BLOB, CryptUnprotectData,
    };
    let input = CRYPT_INTEGER_BLOB {
        cbData: data.len() as u32,
        pbData: data.as_ptr() as *mut u8,
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    unsafe {
        CryptUnprotectData(&input, None, None, None, None, 0, &mut output)
            .map_err(|error| format!("OS key unprotection failed: {error}"))?;
    }
    let result = unsafe {
        std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec()
    };
    unsafe {
        let _ = LocalFree(Some(HLOCAL(output.pbData as *mut core::ffi::c_void)));
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_round_trip_encrypted_and_remove_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let key = [7u8; 32];
        let mut store = SecretStore::open_with_key(dir.path(), key);
        assert!(store.available());
        assert_eq!(store.get("demo.token"), None);

        store.set("demo.token", "tok-123").unwrap();
        assert_eq!(store.get("demo.token").as_deref(), Some("tok-123"));
        assert_eq!(store.names(), vec!["demo.token".to_owned()]);
        let raw = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(!raw.contains("tok-123"), "the secret leaked into the store file");
        assert!(!raw.contains("demo.token"), "the secret name leaked into plaintext");

        let reloaded = SecretStore::open_with_key(dir.path(), key);
        assert_eq!(reloaded.get("demo.token").as_deref(), Some("tok-123"));
        assert_eq!(reloaded.warning(), None);

        let mut store = reloaded;
        store.remove("demo.token").unwrap();
        assert_eq!(store.get("demo.token"), None);
        assert!(SecretStore::open_with_key(dir.path(), key).names().is_empty());
    }

    #[test]
    fn a_wrong_key_or_broken_store_is_unreadable_and_warns() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = SecretStore::open_with_key(dir.path(), [1u8; 32]);
        store.set("demo.token", "tok-123").unwrap();
        let wrong = SecretStore::open_with_key(dir.path(), [2u8; 32]);
        assert_eq!(wrong.get("demo.token"), None);
        assert!(wrong.warning().is_some_and(|warning| warning.contains("wrong key")));

        std::fs::write(dir.path().join(FILE), "{not json").unwrap();
        let broken = SecretStore::open_with_key(dir.path(), [1u8; 32]);
        assert_eq!(broken.get("demo.token"), None);
        assert!(broken.warning().is_some());
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn the_platform_key_is_protected_and_round_trips() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = SecretStore::open(dir.path());
        assert!(store.available(), "{:?}", store.warning());
        store.set("demo.token", "tok-123").unwrap();
        assert!(dir.path().join(KEY_FILE).is_file());
        let key_text = std::fs::read_to_string(dir.path().join(KEY_FILE)).unwrap();
        assert!(!key_text.is_empty());
        let reloaded = SecretStore::open(dir.path());
        assert_eq!(reloaded.get("demo.token").as_deref(), Some("tok-123"));
    }
}

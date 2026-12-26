//! Pure encrypted app-level secret store.
//!
//! Secrets live outside every vault, under the app data directory. The file is
//! encrypted with a random 256-bit key and authenticated with BLAKE3; the host
//! is responsible for protecting and loading that key (for example with
//! Windows DPAPI). When no key backend is available the host constructs an
//! unavailable store through [`SecretStore::unavailable`] and callers show the
//! warning instead of writing plaintext.

use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

use base64::Engine as _;
use serde::{Deserialize, Serialize};

pub const FILE: &str = "secrets.json";
pub const KEY_FILE: &str = "secrets.key";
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
    read_only: bool,
}

impl SecretStore {
    /// Open the store in the app data directory with an explicit key.
    pub fn open_with_key(data_dir: &Path, key: [u8; 32]) -> Self {
        Self::load_with_key(data_dir.join(FILE), key)
    }

    /// A read-only-empty store carrying the reason no secure key is available.
    pub fn unavailable(data_dir: &Path, reason: String) -> Self {
        SecretStore {
            path: data_dir.join(FILE),
            key: None,
            values: BTreeMap::new(),
            warning: Some(reason),
            read_only: true,
        }
    }

    fn load_with_key(path: PathBuf, key: [u8; 32]) -> Self {
        let mut store = SecretStore {
            path,
            key: Some(key),
            values: BTreeMap::new(),
            warning: None,
            read_only: false,
        };
        match std::fs::read_to_string(&store.path) {
            Ok(text) => match decrypt(&key, &text) {
                Ok(values) => store.values = values,
                Err(error) => {
                    store.warning = Some(format!("cannot read secret store: {error}"));
                    store.read_only = true;
                }
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                store.warning = Some(format!("cannot read secret store: {error}"));
                store.read_only = true;
            }
        }
        store
    }

    pub fn warning(&self) -> Option<&str> {
        self.warning.as_deref()
    }

    pub fn names(&self) -> Vec<String> {
        self.values.keys().cloned().collect()
    }

    pub fn values(&self) -> BTreeMap<String, String> {
        self.values.clone()
    }

    fn writable_key(&self) -> Result<[u8; 32], String> {
        if self.read_only {
            return Err(self
                .warning
                .clone()
                .unwrap_or_else(|| "secret store is read-only".into()));
        }
        self.key
            .ok_or_else(|| self.warning.clone().unwrap_or_else(|| "secure secret storage is unavailable".into()))
    }

    pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
        let key = self.writable_key()?;
        let mut values = self.read_current(&key)?;
        values.insert(name.to_owned(), value.to_owned());
        self.write_values(key, values)
    }

    pub fn remove(&mut self, name: &str) -> Result<(), String> {
        let key = self.writable_key()?;
        let mut values = self.read_current(&key)?;
        if values.remove(name).is_none() {
            self.values = values;
            return Ok(());
        }
        self.write_values(key, values)
    }

    fn read_current(&self, key: &[u8; 32]) -> Result<BTreeMap<String, String>, String> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => decrypt(key, &text)
                .map_err(|error| format!("cannot read secret store: {error}")),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                Ok(BTreeMap::new())
            }
            Err(error) => Err(format!("cannot read secret store: {error}")),
        }
    }

    fn write_values(
        &mut self,
        key: [u8; 32],
        values: BTreeMap<String, String>,
    ) -> Result<(), String> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("cannot create secret store folder: {error}"))?;
        }
        let text = encrypt(&key, &values)?;
        let mut file = atomic_write_file::AtomicWriteFile::open(&self.path)
            .map_err(|error| format!("cannot write secret store: {error}"))?;
        file.write_all(text.as_bytes())
            .map_err(|error| format!("cannot write secret store: {error}"))?;
        file.commit()
            .map_err(|error| format!("cannot write secret store: {error}"))?;
        self.values = values;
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
        return Err(format!(
            "unsupported secret store version {}",
            envelope.version
        ));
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
    let expected = blake3::keyed_hash(&derive(key, "authentication"), &mac_input(&nonce, &cipher));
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

#[cfg(test)]
mod tests {
    use super::*;

    fn get(store: &SecretStore, name: &str) -> Option<String> {
        store.values().get(name).cloned()
    }

    #[test]
    fn secrets_round_trip_encrypted_and_remove_cleanly() {
        let dir = tempfile::tempdir().unwrap();
        let key = [7u8; 32];
        let mut store = SecretStore::open_with_key(dir.path(), key);
        assert_eq!(store.warning(), None);
        assert_eq!(get(&store, "demo.token"), None);

        store.set("demo.token", "tok-123").unwrap();
        assert_eq!(get(&store, "demo.token").as_deref(), Some("tok-123"));
        assert_eq!(store.names(), vec!["demo.token".to_owned()]);
        let raw = std::fs::read_to_string(dir.path().join(FILE)).unwrap();
        assert!(
            !raw.contains("tok-123"),
            "the secret leaked into the store file"
        );
        assert!(
            !raw.contains("demo.token"),
            "the secret name leaked into plaintext"
        );

        let reloaded = SecretStore::open_with_key(dir.path(), key);
        assert_eq!(get(&reloaded, "demo.token").as_deref(), Some("tok-123"));
        assert_eq!(reloaded.warning(), None);

        let mut store = reloaded;
        store.remove("demo.token").unwrap();
        assert_eq!(get(&store, "demo.token"), None);
        assert!(
            SecretStore::open_with_key(dir.path(), key)
                .names()
                .is_empty()
        );
    }

    #[test]
    fn two_open_stores_merge_their_changes_instead_of_overwriting_each_other() {
        let dir = tempfile::tempdir().unwrap();
        let key = [9u8; 32];
        let mut first = SecretStore::open_with_key(dir.path(), key);
        let mut second = SecretStore::open_with_key(dir.path(), key);
        first.set("a.token", "one").unwrap();
        second.set("b.token", "two").unwrap();

        let reloaded = SecretStore::open_with_key(dir.path(), key);
        assert_eq!(get(&reloaded, "a.token").as_deref(), Some("one"));
        assert_eq!(get(&reloaded, "b.token").as_deref(), Some("two"));
        assert_eq!(get(&first, "b.token"), None, "stale local view until its next write");
    }

    #[test]
    fn a_wrong_key_or_broken_store_is_unreadable_and_warns() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = SecretStore::open_with_key(dir.path(), [1u8; 32]);
        store.set("demo.token", "tok-123").unwrap();
        let wrong = SecretStore::open_with_key(dir.path(), [2u8; 32]);
        assert_eq!(get(&wrong, "demo.token"), None);
        assert!(
            wrong
                .warning()
                .is_some_and(|warning| warning.contains("wrong key"))
        );

        std::fs::write(dir.path().join(FILE), "{not json").unwrap();
        let mut broken = SecretStore::open_with_key(dir.path(), [1u8; 32]);
        assert_eq!(get(&broken, "demo.token"), None);
        assert!(broken.warning().is_some());
        assert!(broken.set("demo.token", "new").is_err());
        assert!(broken.remove("demo.token").is_err());
        assert_eq!(
            std::fs::read_to_string(dir.path().join(FILE)).unwrap(),
            "{not json",
            "a damaged store is never overwritten"
        );
    }

    #[test]
    fn an_unavailable_store_refuses_writes_with_its_reason() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = SecretStore::unavailable(dir.path(), "no secure OS key".into());
        assert_eq!(store.warning(), Some("no secure OS key"));
        assert_eq!(
            store.set("demo.token", "tok-123"),
            Err("no secure OS key".into())
        );
        assert_eq!(store.remove("demo.token"), Err("no secure OS key".into()));
        assert!(store.values().is_empty());
    }
}

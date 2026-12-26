//! Native adapter for the encrypted secret store in `milly-secrets`.
//!
//! Platform key protection (Windows DPAPI, macOS Keychain, Linux Secret
//! Service with a restricted local fallback on headless systems) lives in the
//! secrets crate so core, sync and the native app share one key format.

use std::path::Path;

pub use milly_secrets::SecretStore;

/// Open the app-wide secret store with the platform-protected key.
pub fn open(data_dir: &Path) -> SecretStore {
    milly_secrets::open_platform(data_dir)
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
        let reloaded = open(dir.path());
        assert_eq!(
            reloaded.values().get("demo.token").map(String::as_str),
            Some("tok-123")
        );
    }
}

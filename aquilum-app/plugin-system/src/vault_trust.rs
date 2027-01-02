//! Per-device trust in a vault (ADR-0024).
//!
//! A vault travels between people, and its own files choose which packs run
//! and carry the git configuration. Whether this device runs them is therefore
//! stored in the app data directory and never read from the vault.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Answers file inside the app data directory.
pub const FILE: &str = "vault-trust.json";

fn answers(data_dir: &Path) -> BTreeMap<PathBuf, bool> {
    aquilum_core::state_file::load(&data_dir.join(FILE)).unwrap_or_default()
}

/// The stored answer for `vault`; `None` until the user has been asked.
pub fn answer(data_dir: &Path, vault: &Path) -> Option<bool> {
    answers(data_dir).get(&aquilum_core::search::paths::canonical_path(vault)).copied()
}

/// Whether code from `vault` may run on this device.
pub fn is_trusted(data_dir: &Path, vault: &Path) -> bool {
    answer(data_dir, vault) == Some(true)
}

/// Remember the user's answer for `vault`.
pub fn remember(data_dir: &Path, vault: &Path, trusted: bool) -> Result<(), String> {
    let mut answers = answers(data_dir);
    answers.insert(aquilum_core::search::paths::canonical_path(vault), trusted);
    aquilum_core::state_file::save(&data_dir.join(FILE), &answers)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_vault_is_trusted_only_after_the_user_says_so() {
        let data = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        assert_eq!(answer(data.path(), vault.path()), None);
        assert!(!is_trusted(data.path(), vault.path()));
        remember(data.path(), vault.path(), true).unwrap();
        assert!(is_trusted(data.path(), vault.path()));
        assert!(is_trusted(data.path(), &vault.path().join(".")), "one folder has one answer");
        assert_eq!(answer(data.path(), other.path()), None);
        remember(data.path(), vault.path(), false).unwrap();
        assert_eq!(answer(data.path(), vault.path()), Some(false));
    }

    #[test]
    fn a_broken_answers_file_trusts_nothing() {
        let data = tempfile::tempdir().unwrap();
        let vault = tempfile::tempdir().unwrap();
        remember(data.path(), vault.path(), true).unwrap();
        std::fs::write(data.path().join(FILE), "{broken").unwrap();
        assert!(!is_trusted(data.path(), vault.path()));
    }
}

//! Atomic JSON state files for host-managed application state.

use std::path::Path;

use serde::de::DeserializeOwned;
use serde::Serialize;

/// Read and parse a JSON state file; missing or malformed files yield `None`.
pub fn load<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

/// Serialize `value` and write it atomically; existing parent directories are required.
pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    let json = serde_json::to_string(value).map_err(|error| error.to_string())?;
    crate::files::document::write_content_atomic(path, &json, None)
        .map(|_| ())
        .map_err(|error| error.to_string())
}

/// Remove a data file if present; a missing file is not an error.
pub fn remove_optional(path: &Path) -> Result<bool, String> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("{}: {error}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_value_loads_back_and_a_missing_or_broken_file_gives_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("state.json");
        assert_eq!(load::<Vec<u32>>(&path), None);
        save(&path, &vec![1u32, 2]).unwrap();
        assert_eq!(load::<Vec<u32>>(&path), Some(vec![1, 2]));
        std::fs::write(&path, "{broken").unwrap();
        assert_eq!(load::<Vec<u32>>(&path), None);
    }

    #[test]
    fn save_reports_a_write_failure() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("missing").join("state.json");
        assert!(save(&path, &vec![1u32]).is_err());
    }
}

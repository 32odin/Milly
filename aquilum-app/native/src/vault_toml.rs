//! Atomic TOML persistence for vault-portable files (`.milly/*`).

use std::fs;
use std::io::ErrorKind;
use std::path::Path;

use serde::{de::DeserializeOwned, Serialize};

/// Load a TOML file: a missing file yields defaults; malformed or unreadable
/// files yield defaults plus a reportable error.
pub fn load<T: Default + DeserializeOwned>(path: &Path) -> (T, Option<String>) {
    match fs::read_to_string(path) {
        Ok(text) => match toml::from_str(&text) {
            Ok(value) => (value, None),
            Err(error) => (T::default(), Some(format!("{}: {error}", path.display()))),
        },
        Err(error) if error.kind() == ErrorKind::NotFound => (T::default(), None),
        Err(error) => (T::default(), Some(format!("{}: {error}", path.display()))),
    }
}

/// Serialize and atomically replace a TOML file via a temporary sibling.
/// `rename` replaces an existing file atomically on both Windows and Unix, so
/// the previous copy is never unlinked before the new one is in place.
pub fn save<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    let text = toml::to_string_pretty(value).map_err(|error| error.to_string())?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| format!("invalid vault file path: {}", path.display()))?;
    let temp = path.with_file_name(format!(".{name}.tmp"));
    fs::write(&temp, text).map_err(|error| format!("{}: {error}", temp.display()))?;
    fs::rename(&temp, path).map_err(|error| format!("{}: {error}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;

    #[derive(Debug, Default, Deserialize, Serialize, PartialEq)]
    struct Sample {
        value: String,
    }

    #[test]
    fn missing_file_is_default_and_save_replaces_atomically() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join(".milly").join("sample.toml");
        let (missing, error) = load::<Sample>(&path);
        assert_eq!(missing, Sample::default());
        assert_eq!(error, None);

        save(
            &path,
            &Sample {
                value: "first".into(),
            },
        )
        .unwrap();
        save(
            &path,
            &Sample {
                value: "second".into(),
            },
        )
        .unwrap();
        let (loaded, error) = load::<Sample>(&path);
        assert_eq!(loaded.value, "second");
        assert_eq!(error, None);
        assert!(!path.with_file_name(".sample.toml.tmp").exists());
    }

    #[test]
    fn broken_file_reports_an_error_and_keeps_defaults() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("sample.toml");
        fs::write(&path, "[broken\n").unwrap();
        let (loaded, error) = load::<Sample>(&path);
        assert_eq!(loaded, Sample::default());
        assert!(error.unwrap().contains("sample.toml"));
    }
}

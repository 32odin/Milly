use std::path::{Path, PathBuf};

/// Marker file next to `milly.exe` that switches a Windows build into portable mode.
pub const PORTABLE_MARKER: &str = "milly.portable";
/// Folder under the app-data directory that contains named profiles.
pub const PROFILES_FOLDER: &str = "profiles";
const PROFILE_MAX_CHARS: usize = 64;

/// Validate a CLI profile name before it is used as a single folder component
/// under `<app-data>/profiles/`. Unicode names are allowed; path separators,
/// control characters, Windows-forbidden characters and reserved device names
/// are rejected.
pub fn validate_profile(profile: &str) -> Result<(), String> {
    if profile.is_empty() {
        return Err("profile name is empty".into());
    }
    if profile.chars().count() > PROFILE_MAX_CHARS {
        return Err(format!("profile name is longer than {PROFILE_MAX_CHARS} characters"));
    }
    if profile.trim() != profile {
        return Err("profile name has leading or trailing whitespace".into());
    }
    if profile == "." || profile == ".." {
        return Err("profile name cannot be . or ..".into());
    }
    if profile.ends_with('.') || profile.ends_with(' ') {
        return Err("profile name cannot end with a dot or space".into());
    }
    if profile.chars().any(|ch| ch.is_control() || matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*')) {
        return Err("profile name contains a path separator or reserved character".into());
    }
    let stem = profile.split('.').next().unwrap_or(profile).to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || matches!(stem.strip_prefix("COM"), Some(rest) if rest.len() == 1 && matches!(rest.as_bytes()[0], b'1'..=b'9'))
        || matches!(stem.strip_prefix("LPT"), Some(rest) if rest.len() == 1 && matches!(rest.as_bytes()[0], b'1'..=b'9'));
    if reserved {
        return Err("profile name is a reserved Windows device name".into());
    }
    Ok(())
}

/// Resolve a validated profile folder under `base/profiles/<profile>`.
pub fn profile_dir(base: &Path, profile: &str) -> Result<PathBuf, String> {
    validate_profile(profile)?;
    Ok(base.join(PROFILES_FOLDER).join(profile))
}

pub fn data_dir(app_id: &str) -> Option<PathBuf> {
    let home = || std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("APPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        home().map(|home| home.join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| home().map(|home| home.join(".local/share")))
    };
    Some(base?.join(app_id))
}

/// When `executable` sits next to [`PORTABLE_MARKER`], keep app data in a
/// `data` folder beside the executable instead of the platform data directory.
pub fn portable_data_dir(executable: &Path) -> Option<PathBuf> {
    let folder = executable.parent()?;
    folder.join(PORTABLE_MARKER).is_file().then(|| folder.join("data"))
}

/// Resolve the app data directory: explicit `--data-dir`, then portable mode,
/// then the platform app-data folder.
pub fn resolve_data_dir(app_id: &str, explicit: Option<&Path>, executable: Option<&Path>) -> Option<PathBuf> {
    if let Some(dir) = explicit {
        return Some(dir.to_path_buf());
    }
    executable
        .and_then(portable_data_dir)
        .or_else(|| data_dir(app_id))
}

/// Whether an absolute path names another computer (`\\\\server\\share`) or a
/// Windows device. Merely checking that such a file exists makes Windows sign
/// in to that server, so a path from a note must be refused before any access.
pub fn is_network(path: &str) -> bool {
    let mut start = path.trim_start().chars();
    let separator = |part: Option<char>| matches!(part, Some('/' | '\\'));
    separator(start.next()) && separator(start.next())
}

pub fn percent_decode(text: &str) -> String {
    if !text.contains('%') {
        return text.to_owned();
    }
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if let Some(byte) = text.get(i + 1..i + 3).filter(|_| bytes[i] == b'%').and_then(|h| u8::from_str_radix(h, 16).ok()) {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8(out).unwrap_or_else(|_| text.to_owned())
}

pub fn join(base: &Path, relative: &str) -> PathBuf {
    let mut joined = base.to_path_buf();
    for part in relative.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                joined.pop();
            }
            part => joined.push(part),
        }
    }
    joined
}

pub fn relative(root: &Path, path: &Path) -> Option<String> {
    let rest = path.strip_prefix(root).ok()?;
    let parts: Vec<String> = rest
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    (!parts.is_empty()).then(|| parts.join("/"))
}

pub fn absolute(root: &Path, relative: &str) -> PathBuf {
    root.join(relative.replace('/', std::path::MAIN_SEPARATOR_STR))
}

/// The folder behind a tree the Android folder picker returns, such as
/// `content://com.android.externalstorage.documents/tree/primary%3ADocuments%2FObsidian`.
/// `primary` is the shared storage at `storage`; another volume (an SD card, a USB drive) is mounted
/// at `/storage/<id>`. Trees from other providers, like cloud drives, have no path.
pub fn tree_folder(tree: &str, storage: &Path) -> Option<PathBuf> {
    let id = tree.strip_prefix("content://com.android.externalstorage.documents/tree/")?;
    let id = percent_decode(id.split('/').next()?);
    let (volume, rest) = id.split_once(':').filter(|(volume, _)| !volume.is_empty())?;
    let base = if volume == "primary" {
        storage.to_path_buf()
    } else {
        Path::new("/storage").join(volume)
    };
    Some(join(&base, rest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_to_another_computer_is_recognised() {
        for path in [r"\\server\share\x.png", "//server/share/x.png", r"\/server/x", r"\\?\UNC\server\x", r" \\server\x"] {
            assert!(is_network(path), "{path}");
        }
        for path in ["/home/me/x.png", r"C:\notes\x.png", "a//b.png", "x.png", ""] {
            assert!(!is_network(path), "{path}");
        }
    }

    #[test]
    fn decodes_what_it_can_and_keeps_the_rest() {
        assert_eq!(percent_decode("a%20b%D1%8F"), "a bя");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%FF"), "%FF");
    }

    #[test]
    fn joins_and_round_trips() {
        let root = Path::new("vault");
        assert_eq!(
            join(&root.join("notes"), "../img/./a.png"),
            root.join("img").join("a.png")
        );
        let path = absolute(root, "папка/заметка.md");
        assert_eq!(
            relative(root, &path).as_deref(),
            Some("папка/заметка.md")
        );
        assert_eq!(relative(root, root), None);
    }

    #[test]
    fn portable_mode_keeps_data_next_to_the_executable() {
        let directory = tempfile::tempdir().unwrap();
        let exe = directory.path().join("milly.exe");
        std::fs::write(&exe, b"exe").unwrap();
        assert_eq!(portable_data_dir(&exe), None);
        std::fs::write(directory.path().join(PORTABLE_MARKER), b"").unwrap();
        assert_eq!(portable_data_dir(&exe), Some(directory.path().join("data")));
        assert_eq!(
            resolve_data_dir("dev.milly.app", None, Some(&exe)),
            Some(directory.path().join("data"))
        );
        let explicit = directory.path().join("custom");
        assert_eq!(
            resolve_data_dir("dev.milly.app", Some(&explicit), Some(&exe)),
            Some(explicit),
            "an explicit --data-dir wins over the portable marker"
        );
        std::fs::remove_file(directory.path().join(PORTABLE_MARKER)).unwrap();
        assert_ne!(
            resolve_data_dir("dev.milly.app", None, Some(&exe)),
            Some(directory.path().join("data")),
            "without the marker the installed data directory is used"
        );
    }

    #[test]
    fn profile_names_are_single_safe_folder_components() {
        let base = Path::new("app");
        assert_eq!(profile_dir(base, "beta").unwrap(), base.join("profiles").join("beta"));
        assert_eq!(profile_dir(base, "Работа 2").unwrap(), base.join("profiles").join("Работа 2"));
        assert_eq!(profile_dir(base, "beta.1").unwrap(), base.join("profiles").join("beta.1"));
        for bad in ["", " ", ".", "..", "a/b", "a\\b", "../x", " beta", "beta ", "beta.", "a:b", "a*b", "a?b", "a\nb", "CON", "nul.txt", "COM1", "LPT9"] {
            assert!(validate_profile(bad).is_err(), "profile {bad:?} must be rejected");
            assert!(profile_dir(base, bad).is_err(), "profile {bad:?} must not resolve");
        }
        assert!(validate_profile("console").is_ok(), "only exact reserved device names are rejected");
        assert!(validate_profile(&"a".repeat(PROFILE_MAX_CHARS + 1)).is_err());
    }

    #[test]
    fn android_trees_map_to_device_folders() {
        let storage = Path::new("/storage/emulated/0");
        let tree = |id: &str| {
            format!("content://com.android.externalstorage.documents/tree/{id}")
        };
        assert_eq!(
            tree_folder(&tree("primary%3ADocuments%2FObsidian"), storage),
            Some(storage.join("Documents").join("Obsidian"))
        );
        assert_eq!(
            tree_folder(&tree("primary%3A"), storage),
            Some(storage.to_path_buf())
        );
        let card = Path::new("/storage")
            .join("1A2B-3C4D")
            .join("Заметки");
        assert_eq!(
            tree_folder(
                &tree("1A2B-3C4D%3A%D0%97%D0%B0%D0%BC%D0%B5%D1%82%D0%BA%D0%B8"),
                storage
            ),
            Some(card)
        );
        assert_eq!(
            tree_folder(
                "content://com.google.android.apps.docs.storage/tree/abc",
                storage
            ),
            None
        );
        assert_eq!(tree_folder(&tree("%3ADocuments"), storage), None);
    }
}

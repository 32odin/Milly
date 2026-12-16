use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub use crate::records::key;

const CLOCK_STEP: u64 = 2_000;

#[derive(Clone)]
pub struct LocalFile {
    pub path: String,
    pub size: u64,
    pub modified: u64,
}

pub const UNKNOWN: LocalFile = LocalFile { path: String::new(), size: 0, modified: 0 };

fn millis(at: SystemTime) -> u64 {
    at.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_millis() as u64)
}

impl LocalFile {
    pub fn settled(&self) -> bool {
        millis(SystemTime::now()) > self.modified.saturating_add(CLOCK_STEP)
    }
}

pub fn stat(metadata: &Metadata) -> io::Result<LocalFile> {
    Ok(LocalFile { path: String::new(), size: metadata.len(), modified: millis(metadata.modified()?) })
}

pub fn relative(root: &Path, path: &Path) -> String {
    let parts: Vec<_> = path.strip_prefix(root).unwrap_or(path).iter().map(|part| part.to_string_lossy()).collect();
    parts.join("/")
}

pub fn absolute(root: &Path, relative: &str) -> PathBuf {
    relative.split('/').fold(root.to_path_buf(), |path, part| path.join(part))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_relative_with_slashes_and_absolute_round_trip() {
        let root = Path::new("vault");
        assert_eq!(relative(root, Path::new("vault/notes/a.md")), "notes/a.md");
        assert_eq!(relative(root, Path::new("elsewhere/a.md")), "elsewhere/a.md");
        assert_eq!(absolute(root, "notes/a.md"), root.join("notes").join("a.md"));
        assert_eq!(key("Notes/A.MD"), "notes/a.md");
        assert_eq!(UNKNOWN.path, "");
        assert!(!LocalFile { path: "a".into(), size: 1, modified: u64::MAX }.settled());
    }
}

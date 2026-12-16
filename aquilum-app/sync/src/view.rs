use std::collections::{HashMap, HashSet};

use crate::records::Record;
use crate::remote::RemoteFile;

pub enum View {
    Full(HashMap<String, RemoteFile>),
    Delta { changed: HashMap<String, RemoteFile>, removed: HashSet<String> },
}

impl View {
    pub fn paths(&self) -> impl Iterator<Item = &String> {
        match self {
            Self::Full(files) | Self::Delta { changed: files, .. } => files.keys(),
        }
    }

    pub fn get<'a>(&'a self, path: &str, record: Option<&'a Record>) -> Option<&'a RemoteFile> {
        match self {
            Self::Full(files) => files.get(path),
            Self::Delta { changed, removed } => {
                changed.get(path).or_else(|| record.filter(|_| !removed_with_folder(removed, path)).map(|record| &record.remote))
            }
        }
    }

    pub fn emptied(&self) -> bool {
        matches!(self, Self::Full(files) if files.is_empty())
    }
}

fn removed_with_folder(removed: &HashSet<String>, path: &str) -> bool {
    !removed.is_empty() && path.match_indices('/').map(|(end, _)| &path[..end]).chain([path]).any(|prefix| removed.contains(prefix))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str) -> RemoteFile {
        RemoteFile { path: path.into(), id: path.into(), rev: "r".into(), checksum: "c".into(), size: 1, modified: 0 }
    }

    fn record(path: &str) -> Record {
        Record { hash: "h".into(), size: 1, modified: 0, remote: file(path) }
    }

    #[test]
    fn delta_view_prefers_changes_and_hides_records_under_removed_folders() {
        let mut changed = HashMap::new();
        changed.insert("dir/b.md".into(), file("dir/b.md"));
        let mut removed = HashSet::new();
        removed.insert("dir".into());
        let view = View::Delta { changed, removed };
        let b = record("dir/b.md");
        let c = record("dir/c.md");
        assert_eq!(view.get("dir/b.md", Some(&b)).unwrap().path, "dir/b.md");
        assert!(view.get("dir/c.md", Some(&c)).is_none());
        assert!(view.get("dir/b.md", None).is_some());
        assert_eq!(view.paths().count(), 1);
        assert!(!view.emptied());
    }

    #[test]
    fn full_view_reports_empty_snapshots() {
        assert!(View::Full(HashMap::new()).emptied());
        let mut files = HashMap::new();
        files.insert("a.md".into(), file("a.md"));
        let view = View::Full(files);
        assert!(!view.emptied());
        assert_eq!(view.paths().count(), 1);
        assert_eq!(view.get("a.md", None).unwrap().path, "a.md");
    }
}

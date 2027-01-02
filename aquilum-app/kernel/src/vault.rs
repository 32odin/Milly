use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use aquilum_core::Core;
use aquilum_core::files::entries::first_free;
use aquilum_core::files::gate;
use aquilum_core::history::Source;
use aquilum_core::search::paths::{is_hidden, slash_path};
use milly_api::{
    DataviewResult, Error, GitApi, NoteEntry, Permissions, VaultApi, VersionedText,
};

/// A vault/scope adapter over `core`. Relative paths are resolved against the
/// current scope, which the app updates when the active tab or workspace
/// changes. The active plugin's manifest permissions gate reads and writes.
pub struct KernelVault {
    core: Arc<Core>,
    root: RwLock<PathBuf>,
    permissions: Mutex<Permissions>,
}

impl KernelVault {
    pub fn new(core: Arc<Core>, root: PathBuf) -> Self {
        KernelVault {
            core,
            root: RwLock::new(root),
            permissions: Mutex::new(Permissions::default()),
        }
    }

    pub fn set_root(&self, root: PathBuf) {
        if let Ok(mut current) = self.root.write() {
            *current = root;
        }
    }

    pub fn set_permissions(&self, permissions: Permissions) {
        if let Ok(mut current) = self.permissions.lock() {
            *current = permissions;
        }
    }

    fn allowed(&self) -> Permissions {
        self.permissions
            .lock()
            .map(|permissions| permissions.clone())
            .unwrap_or_default()
    }

    pub fn root_path(&self) -> PathBuf {
        self.root
            .read()
            .map(|root| root.clone())
            .unwrap_or_default()
    }

    fn writable_path(&self, relative: &str) -> Result<PathBuf, Error> {
        self.writable()?;
        let path = self.path(relative)?;
        if !path.parent().is_some_and(Path::is_dir) {
            return Err(Error::Vault(format!("{}: no folder", path.display())));
        }
        Ok(path)
    }

    fn path(&self, relative: &str) -> Result<PathBuf, Error> {
        let normalized = aquilum_core::git::normalize_relative(relative)
            .map_err(|error| Error::Vault(error.replace("repository", "scope")))?;
        let candidate = Path::new(&normalized);
        let resolved = aquilum_core::search::paths::resolve_inside(&self.root_path(), candidate)
            .map_err(|error| Error::Vault(error.replace("workspace", "scope")))?;
        let root = std::fs::canonicalize(self.root_path())
            .map(aquilum_core::search::paths::normalize_extended_prefix)
            .map_err(|error| Error::Vault(error.to_string()))?;
        // Only the part below the root counts: the scope itself may live inside
        // a service folder.
        let inner = aquilum_core::search::paths::strip_root(&root, &resolved).unwrap_or(&resolved);
        if has_reserved_milly(candidate) || has_reserved_milly(inner) {
            return Err(Error::Vault(format!(
                "path is reserved for Milly configuration: {relative}"
            )));
        }
        // `.git` and `.obsidian` hold files that other programs execute.
        if is_hidden(&root, &root.join(candidate)) || is_hidden(&root, &root.join(inner)) {
            return Err(Error::Vault(format!(
                "{relative}: hidden paths are protected"
            )));
        }
        Ok(resolved)
    }

    fn readable(&self) -> Result<(), Error> {
        if self.allowed().vault_read {
            Ok(())
        } else {
            Err(Error::Vault("vault_read permission is missing".into()))
        }
    }

    fn writable(&self) -> Result<(), Error> {
        if self.allowed().vault_write {
            Ok(())
        } else {
            Err(Error::Vault("vault_write permission is missing".into()))
        }
    }

    /// Run a Dataview query rooted at this scope. UTC is used for `now()`-style
    /// functions until the API grows a timezone parameter.
    pub fn dataview(&self, query: &str) -> Result<DataviewResult, Error> {
        self.readable()?;
        let root = self.root_path();
        let workspace = root.to_string_lossy().into_owned();
        self.core
            .search
            .run_dataview_query(&workspace, &workspace, query, 0)
            .map(crate::dataview::result)
            .map_err(|error| Error::Query(error.to_string()))
    }

    fn git_call(
        &self,
        op: &str,
        call: impl FnOnce(&Path) -> Result<String, String>,
    ) -> Result<String, Error> {
        if !self.allowed().git {
            return Err(Error::Vault("git permission is missing".into()));
        }
        let root = self.root_path();
        let result = call(&root);
        let journal = aquilum_core::git::Journal::new(self.core.data_dir());
        journal.record(op, &root, &result);
        result.map_err(Error::Vault)
    }
}

impl GitApi for KernelVault {
    fn status(&mut self) -> Result<String, Error> {
        self.git_call("status", |root| {
            aquilum_core::git::status(root).map(|status| status.summary())
        })
    }

    fn diff(&mut self, path: Option<&str>) -> Result<String, Error> {
        self.git_call("diff", |root| aquilum_core::git::diff(root, path, false))
    }

    fn history(&mut self, path: Option<&str>) -> Result<String, Error> {
        self.git_call("history", |root| {
            let commits = aquilum_core::git::history(root, path, 30)?;
            Ok(commits
                .iter()
                .map(aquilum_core::git::Commit::line)
                .collect::<Vec<_>>()
                .join("\n"))
        })
    }

    fn conflicts(&mut self) -> Result<String, Error> {
        self.git_call("conflicts", |root| {
            let conflicts = aquilum_core::git::conflicts(root)?;
            Ok(if conflicts.is_empty() {
                "No conflicts.".to_owned()
            } else {
                conflicts.join("\n")
            })
        })
    }

    fn stage(&mut self, paths: &[String]) -> Result<String, Error> {
        let paths = paths.to_vec();
        self.git_call("stage", |root| aquilum_core::git::stage(root, &paths))
    }

    fn stage_all(&mut self) -> Result<String, Error> {
        self.git_call("stage_all", aquilum_core::git::stage_all)
    }

    fn commit(&mut self, message: &str) -> Result<String, Error> {
        let message = message.to_owned();
        self.git_call("commit", |root| {
            aquilum_core::git::commit(root, &message)
        })
    }

    fn pull(&mut self) -> Result<String, Error> {
        self.git_call("pull", aquilum_core::git::pull)
    }

    fn push(&mut self) -> Result<String, Error> {
        self.git_call("push", aquilum_core::git::push)
    }
}

impl VaultApi for KernelVault {
    fn root(&self) -> PathBuf {
        self.root_path()
    }

    fn exists(&self, relative: &str) -> bool {
        self.readable().is_ok() && self.path(relative).is_ok_and(|path| path.is_file())
    }

    fn read(&self, relative: &str) -> Result<String, Error> {
        self.readable()?;
        let path = self.path(relative)?;
        aquilum_core::files::document::read_text(&path)
            .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))
    }

    fn read_versioned(&self, relative: &str) -> Result<VersionedText, Error> {
        self.readable()?;
        let path = self.path(relative)?;
        let bytes = std::fs::read(&path)
            .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))?;
        let hash = aquilum_core::files::document::hash_bytes(&bytes);
        let text = aquilum_core::files::document::text_from_bytes(bytes)
            .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))?;
        Ok(VersionedText { text, hash })
    }

    fn write(
        &mut self,
        relative: &str,
        text: &str,
        expected_hash: Option<&str>,
    ) -> Result<(), Error> {
        let path = self.writable_path(relative)?;
        match expected_hash {
            Some(expected) => {
                gate::write(&self.core, &path, text, Some(expected), Source::Me, Some("plugin"))
                    .map(|_| ())
                    .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))
            }
            None if path.exists() => Err(Error::Vault(format!(
                "{}: write requires the current file hash; use read_versioned or write_force",
                path.display()
            ))),
            None => gate::create(&self.core, &path, &text, Source::Me, Some("plugin"))
                .map(|_| ())
                .map_err(|error| Error::Vault(format!("{}: {error}", path.display()))),
        }
    }

    fn write_force(&mut self, relative: &str, text: &str) -> Result<(), Error> {
        let path = self.writable_path(relative)?;
        gate::write(&self.core, &path, text, None, Source::Me, Some("plugin"))
            .map(|_| ())
            .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))
    }

    fn create_note(&mut self, title: &str, text: &str) -> Result<String, Error> {
        self.writable()?;
        let root = self.root_path();
        let base = note_title(title);
        let made = first_free(
            |index| {
                root.join(if index == 0 {
                    format!("{base}.md")
                } else {
                    format!("{base} ({index}).md")
                })
            },
            |path| gate::create(&self.core, path, &text, Source::Me, None),
        )
        .map_err(|error| Error::Vault(error.to_string()))?;
        let relative = made
            .strip_prefix(&root)
            .map(slash_path)
            .map_err(|_| Error::Vault(format!("{}: outside the scope", made.display())))?;
        Ok(relative)
    }

    fn notes(&self) -> Result<Vec<NoteEntry>, Error> {
        self.readable()?;
        Ok(crate::notes::scan(&self.root_path()))
    }
}

fn has_reserved_milly(path: &Path) -> bool {
    path.components().any(|part| {
        matches!(part, Component::Normal(value) if value.to_string_lossy().eq_ignore_ascii_case(".milly"))
    })
}

fn note_title(title: &str) -> String {
    let cleaned: String = title
        .chars()
        .map(|ch| {
            if r#"<>:"/\|?*"#.contains(ch) || u32::from(ch) < 0x20 {
                ' '
            } else {
                ch
            }
        })
        .collect();
    let trimmed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if trimmed.is_empty() {
        "Untitled".to_owned()
    } else {
        trimmed
    }
}

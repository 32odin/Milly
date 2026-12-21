use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};

use aquilum_core::Core;
use aquilum_core::files::entries::first_free;
use aquilum_core::files::gate;
use aquilum_core::history::Source;
use aquilum_core::search::paths::slash_path;
use milly_api::{DataviewResult, Error, NoteEntry, Permissions, VaultApi};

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

    fn path(&self, relative: &str) -> Result<PathBuf, Error> {
        let candidate = Path::new(relative);
        if candidate.is_absolute()
            || candidate.components().any(|part| {
                matches!(
                    part,
                    Component::ParentDir | Component::RootDir | Component::Prefix(_)
                )
            })
        {
            return Err(Error::Vault(format!("path escapes the scope: {relative}")));
        }
        if candidate.components().any(|part| {
            matches!(part, Component::Normal(value) if value.to_string_lossy().eq_ignore_ascii_case(".milly"))
        }) {
            return Err(Error::Vault(format!(
                "path is reserved for Milly configuration: {relative}"
            )));
        }
        Ok(self.root_path().join(candidate))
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
}

impl VaultApi for KernelVault {
    fn root(&self) -> PathBuf {
        self.root_path()
    }

    fn exists(&self, relative: &str) -> bool {
        self.path(relative).is_ok_and(|path| path.is_file())
    }

    fn read(&self, relative: &str) -> Result<String, Error> {
        self.readable()?;
        let path = self.path(relative)?;
        aquilum_core::files::document::read_text(&path)
            .map_err(|error| Error::Vault(format!("{}: {error}", path.display())))
    }

    fn write(&mut self, relative: &str, text: &str) -> Result<(), Error> {
        self.writable()?;
        let path = self.path(relative)?;
        if !path.parent().is_some_and(Path::is_dir) {
            return Err(Error::Vault(format!("{}: no folder", path.display())));
        }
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

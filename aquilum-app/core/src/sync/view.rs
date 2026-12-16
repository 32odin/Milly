use super::cycle::Vault;
use super::remote::RemoteFile;
use super::scan::key;
use super::SyncError;
use std::collections::HashMap;

pub use milly_sync::view::View;

pub fn observe(vault: &Vault<'_>) -> Result<(View, String), SyncError> {
    let same_scope = vault.records.state("scope")?.as_deref() == Some(vault.scope.fingerprint().as_str());
    let delta = match vault.records.state("cursor")? {
        Some(cursor) if same_scope => vault.remote.delta(&cursor)?,
        _ => None,
    };
    let included = |files: Vec<RemoteFile>| -> HashMap<String, RemoteFile> {
        files.into_iter().filter(|file| vault.scope.included(vault.root, &file.path)).map(|file| (key(&file.path), file)).collect()
    };
    Ok(match delta {
        Some(delta) => (View::Delta { changed: included(delta.changed), removed: delta.removed.into_iter().map(|path| key(&path)).collect() }, delta.cursor),
        None => {
            let (cursor, files) = vault.remote.snapshot()?;
            (View::Full(included(files)), cursor)
        }
    })
}

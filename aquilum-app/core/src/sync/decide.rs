use super::cycle::{Facts, Vault};
use super::records::{Record, Records};
use super::scan::{absolute, stat, LocalFile, UNKNOWN};
use super::SyncError;
use crate::files::content::FileContent;
use crate::files::document::hash_file;
use crate::settings::models::SyncSettings;
use crate::text::content;
use std::fs;
use std::path::Path;

pub use milly_sync::decide::{Action, Side};
use milly_sync::decide::{copied, decide, drifted, same_version};

pub fn settle<'a>(vault: &Vault<'_>, mut facts: Facts<'a>) -> Result<Option<(Facts<'a>, Action)>, SyncError> {
    let (local, hash) = local_change(vault.root, facts.path, facts.local, facts.record)?;
    facts.hash = hash;
    let remote = remote_side(&facts);
    let equal = local == Side::Changed && remote == Side::Changed && equal(vault, &mut facts)?;
    let action = decide(local, remote, equal).and_then(|action| if vault.backup { copied(action, facts.local.is_some(), facts.record.is_some()) } else { Some(action) });
    Ok(match action {
        Some(action) => Some((facts, action)),
        None if drifted(facts.record, facts.local, facts.remote) => Some((facts, Action::Match)),
        None => None,
    })
}


fn local_change(root: &Path, path: &str, local: Option<&LocalFile>, record: Option<&Record>) -> Result<(Side, Option<String>), SyncError> {
    let (Some(local), Some(record)) = (local, record) else {
        return Ok((if local.is_some() { Side::Changed } else { Side::Absent }, None));
    };
    if local.size == record.size && local.modified == record.modified {
        return Ok((Side::Same, None));
    }
    let hash = hash_file(&absolute(root, path))?;
    Ok((if hash == record.hash { Side::Same } else { Side::Changed }, Some(hash)))
}

pub fn edited(root: &Path, scope: SyncSettings, records: &Records, path: &str) -> bool {
    if !scope.included(root, path) {
        return false;
    }
    let local = fs::metadata(absolute(root, path)).ok().filter(|metadata| metadata.is_file()).and_then(|metadata| stat(&metadata).ok());
    let record = records.get(path).ok().flatten();
    if let (Some(local), Some(record)) = (local.as_ref(), &record) {
        if record.modified != UNKNOWN.modified && local.size != record.size {
            return true;
        }
    }
    match local_change(root, path, local.as_ref(), record.as_ref()) {
        Ok((Side::Same, _)) => false,
        Ok((Side::Absent, _)) => record.is_some() || records.holds_under(path).unwrap_or(true),
        _ => true,
    }
}

fn remote_side(facts: &Facts<'_>) -> Side {
    match (facts.remote, facts.record) {
        (None, _) => Side::Absent,
        (Some(file), Some(record)) if same_version(file, &record.remote) => Side::Same,
        _ => Side::Changed,
    }
}


fn equal(vault: &Vault<'_>, facts: &mut Facts<'_>) -> Result<bool, SyncError> {
    let (Some(local), Some(remote)) = (facts.local, facts.remote) else {
        return Ok(false);
    };
    if local.size != remote.size {
        return Ok(false);
    }
    let compared = FileContent::open(&absolute(vault.root, facts.path))?;
    if vault.remote.checksum(&compared)? != remote.checksum {
        return Ok(false);
    }
    if facts.hash.is_none() {
        facts.hash = Some(content::hash(&compared)?);
    }
    Ok(true)
}


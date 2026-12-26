use super::*;
use super::moves::{ensure_unique_targets, free};
use crate::bases::links::{after, qualified};
use crate::files::rename::unchanged;
use crate::files::transfer;
use crate::search::wiki::LinkRewrite;
use crate::search::paths::{relative_slash_path, slash_path, strip_root};
use std::collections::{BTreeSet, HashSet};
use std::path::PathBuf;

pub(super) fn across(core: &Core, vault: &Vault, destination: &Vault, notes: &[PathBuf], targets: &[PathBuf]) -> Result<Value, String> {
    ensure_unique_targets(destination, targets)?;
    for target in targets {
        free(destination, target)?;
    }
    let moving: HashSet<String> = notes.iter().map(|note| vault.relative(note)).collect();
    let files = embedded(vault, notes)?;
    for file in &files {
        let (from, to) = (vault.root.join(file), destination.root.join(file));
        if !to.exists() {
            continue;
        }
        let from_hash = crate::files::document::hash_file(&from)
            .map_err(|error| format!("{}: {error}", vault.relative(&from)))?;
        let to_hash = crate::files::document::hash_file(&to)
            .map_err(|error| format!("{}: {error}", destination.relative(&to)))?;
        if from_hash != to_hash {
            return Err(format!("В базе назначения уже есть другой файл: {file}"));
        }
    }
    let shared = shared(vault, &moving, &files)?;
    let moves = notes.iter().cloned().zip(targets.iter().cloned()).collect::<Vec<_>>();
    let rewrites = core.plan_moves(Some(&vault.root), &moves);
    unchanged(&rewrites).map_err(|error| error.to_string())?;
    for (note, target) in notes.iter().zip(targets) {
        gate::move_across(core, note, target).map_err(|error| error.to_string())?;
    }
    let (mut moved, mut copied) = (Vec::new(), Vec::new());
    for file in files {
        let (from, to) = (vault.root.join(&file), destination.root.join(&file));
        if !to.exists() {
            free(destination, &to)?;
            if shared.contains(&file) {
                gate::copy(core, &from, &to).map_err(|error| error.to_string())?;
                copied.push(file);
            } else {
                gate::move_across(core, &from, &to).map_err(|error| error.to_string())?;
                moved.push(file);
            }
        }
        core.carry_position(&destination.root, &to).map_err(|error| error.to_string())?;
    }
    let rewrites = rewrites.into_iter().map(|rewrite| LinkRewrite { path: after(&moves, &rewrite.path), ..rewrite }).collect();
    let bases = core.bases();
    let updated = gate::rewrite(core, rewrites)
        .iter()
        .map(|path| qualified(&bases, &vault.root, path, |base| relative_slash_path(base, path)))
        .collect::<Vec<_>>();
    Ok(json!({
        "moved": targets.iter().map(|target| destination.relative(target)).collect::<Vec<_>>(),
        "workspace": destination.root.to_string_lossy(),
        "updatedLinks": updated,
        "files": { "moved": moved, "copied": copied },
    }))
}

fn embedded(vault: &Vault, notes: &[PathBuf]) -> Result<BTreeSet<String>, String> {
    let mut files = BTreeSet::new();
    for note in notes {
        let text = std::fs::read_to_string(note).map_err(|error| format!("{}: {error}", vault.relative(note)))?;
        let scope = note.parent().unwrap_or(&vault.root);
        for found in transfer::referenced_attachments(&vault.root, scope, &text)
            .into_iter()
            .chain(transfer::frontmatter_files(&vault.root, &text))
        {
            if let Some(relative) = strip_root(&vault.root, &found.path) {
                files.insert(slash_path(relative));
            }
        }
    }
    Ok(files)
}

fn shared(vault: &Vault, moving: &HashSet<String>, files: &BTreeSet<String>) -> Result<HashSet<String>, String> {
    let names: Vec<(&String, &str)> = files.iter().map(|file| (file, file.rsplit('/').next().unwrap_or(file))).collect();
    let mut shared = HashSet::new();
    for note in vault.markdown_files().filter(|note| !moving.contains(&vault.relative(note))) {
        let text = std::fs::read_to_string(&note).map_err(|error| format!("{}: {error}", vault.relative(&note)))?;
        shared.extend(names.iter().filter(|(_, name)| text.contains(name)).map(|(file, _)| (*file).clone()));
        if shared.len() == names.len() {
            break;
        }
    }
    Ok(shared)
}

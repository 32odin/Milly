//! Native adapter for standalone-note transfer into a vault.
//!
//! Planning and execution live in `aquilum-core::files::transfer`; this
//! adapter forwards non-fatal cleanup warnings to the app's notice channel.

use std::path::{Path, PathBuf};

pub use aquilum_core::files::transfer::{
    TransferMode, TransferPlan, TransferReport, execute_plan, preview,
};

/// Transfer `note` and the files it references into `folder` inside `vault`.
pub fn transfer_note(
    note: &Path,
    vault: &Path,
    folder: &Path,
    mode: TransferMode,
) -> Result<TransferReport, String> {
    let report = aquilum_core::files::transfer::transfer_note(note, vault, folder, mode)?;
    for warning in &report.warnings {
        report!("{warning}");
    }
    Ok(report)
}

/// Visible folders of a vault in menu order: the vault root first, then nested
/// folders sorted by name. Hidden folders and symlinks are skipped; very large
/// trees are capped for a responsive touch menu.
pub fn folders(vault: &Path) -> Vec<PathBuf> {
    fn collect(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
        if depth >= 8 || out.len() >= 500 {
            return;
        }
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut children: Vec<PathBuf> = entries
            .filter_map(Result::ok)
            .filter(|entry| {
                !entry.file_name().to_string_lossy().starts_with('.')
                    && entry
                        .file_type()
                        .is_ok_and(|kind| kind.is_dir() && !kind.is_symlink())
            })
            .map(|entry| entry.path())
            .collect();
        children.sort_by(|a, b| {
            a.file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
                .cmp(
                    &b.file_name()
                        .map(|name| name.to_string_lossy().to_lowercase()),
                )
        });
        for child in children {
            out.push(child.clone());
            collect(&child, out, depth + 1);
        }
    }

    let root = aquilum_core::search::paths::canonical_path(vault);
    let mut out = vec![root.clone()];
    collect(&root, &mut out, 0);
    out
}

#[cfg(test)]
mod tests {
    use super::folders;

    #[test]
    fn folders_start_at_the_root_and_skip_hidden_directories() {
        let vault = crate::test_dir::tempdir();
        for path in ["Архив", "Inbox", "Inbox/Nested", ".milly"] {
            std::fs::create_dir_all(vault.path().join(path)).unwrap();
        }
        std::fs::write(vault.path().join("note.md"), "text").unwrap();

        let found = folders(vault.path());
        let root = aquilum_core::search::paths::canonical_path(vault.path());
        let relative: Vec<String> = found
            .iter()
            .map(|path| {
                path.strip_prefix(&root)
                    .map(|relative| relative.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default()
            })
            .collect();
        assert_eq!(relative, ["", "Inbox", "Inbox/Nested", "Архив"]);
    }
}

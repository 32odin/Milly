//! Native adapter for standalone-note transfer into a vault.
//!
//! Planning and execution live in `aquilum-core::files::transfer`; this
//! adapter forwards non-fatal cleanup warnings to the app's notice channel.

use std::path::Path;

pub use aquilum_core::files::transfer::{TransferMode, TransferReport};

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

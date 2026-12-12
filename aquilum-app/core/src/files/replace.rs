//! Replace a literal, case-insensitive query in one note on disk.
//!
//! The caller gets the original text back so a folder-wide replace can be
//! journaled and undone as one file operation.

use std::ops::Range;
use std::path::Path;

use crate::app_core::Core;
use crate::files::gate;
use crate::history::Source;
use crate::text::matcher::{IGNORE_CASE, Matcher};

/// Replace every occurrence in `path`; returns the text as it was before.
pub fn replace_file(
    core: &Core,
    path: &Path,
    query: &str,
    replacement: &str,
) -> Result<String, String> {
    let matcher = Matcher::new(query, IGNORE_CASE);
    let mut before = String::new();
    gate::retrying(path, |hash| {
        before = std::fs::read_to_string(path)?;
        let changes: Vec<(Range<usize>, String)> = matcher
            .find_all(&before)
            .into_iter()
            .map(|range| (range, replacement.to_owned()))
            .collect();
        if changes.is_empty() {
            return Ok(());
        }
        gate::edit(
            core,
            path,
            &changes,
            Some(hash),
            Source::Me,
            Some("Replace"),
        )?;
        Ok(())
    })
    .map_err(|error| error.to_string())?;
    Ok(before)
}

//! Native adapter for the pure `milly-graph` crate.
//!
//! The host bridge to `aquilum-core` stays here; graph construction, queries,
//! camera motion and rasterization live in `milly-graph`. Re-exporting keeps
//! existing `crate::graph::*` imports source-compatible.

use std::path::Path;

pub use milly_graph::*;

pub fn load(core: &aquilum_core::Core, workspace: &Path) -> Result<Graph, String> {
    let (bytes, paths) = core
        .search
        .render_graph(&workspace.to_string_lossy())
        .map_err(|e| format!("{e}"))?;
    let snapshot = Snapshot::decode(&bytes).ok_or_else(|| crate::i18n::t("graph.errors.readFailed"))?;
    Ok(snapshot.into_graph(paths))
}

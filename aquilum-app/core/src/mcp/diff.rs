//! Displayable per-file diffs attached to pending MCP confirmations.
//!
//! Line ranges use zero-based line offsets: `old_start` is the first removed
//! line (or the insertion point when `old_lines` is zero), and `new_start` is
//! the first added line in the proposed result.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum McpFileChangeKind {
    Modified,
    Created,
    Deleted,
}

/// One contiguous changed block that the user can accept or reject.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpDiffFragment {
    pub id: u64,
    pub old_start: usize,
    pub old_lines: usize,
    pub new_start: usize,
    pub new_lines: usize,
    pub removed: Vec<String>,
    pub added: Vec<String>,
}

/// Proposed changes for one file.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpFileDiff {
    pub path: String,
    pub kind: McpFileChangeKind,
    pub fragments: Vec<McpDiffFragment>,
}

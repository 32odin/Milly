//! Headless plugin system: portable packages, vault lock/settings persistence,
//! package cache, catalog and GitHub release installation.
//!
//! This crate has no UI or Masonry dependencies. The native adapter keeps only
//! the built-in plugin registration, i18n strings and host wiring.

pub mod plugin_cache;
pub mod plugin_catalog;
pub mod plugin_github;
pub mod plugin_lock;
pub mod plugin_package;
pub mod plugin_settings;
pub mod vault_toml;

/// Folder inside a vault that holds portable Milly configuration and packs.
pub const VAULT_FOLDER: &str = ".milly";

/// Built-in plugin ids are reserved and cannot be replaced by a vault or
/// installed package.
pub fn is_builtin_id(id: &str) -> bool {
    matches!(
        id,
        "milly.core"
            | "milly.daily-notes"
            | "milly.hello"
            | "milly.mermaid"
            | "milly.math"
            | "milly.bases"
            | "milly.dataview"
            | "milly.speech"
            | "milly.books"
    )
}

//! Milly plugin contracts, version 0.
//!
//! This crate is the only dependency a plugin needs. It deliberately depends on
//! nothing but `std`, `serde`, `toml` and `thiserror`: no core, no native UI, no
//! Masonry/vello. The host side (command registry, event bus, vault access) is
//! implemented outside this crate and passed in as [`Host`].

pub mod manifest;
pub mod scene;

pub use manifest::{CommandSpec, KeybindingSpec, Manifest, Permissions, ViewSpec};
pub use scene::{
    Brush, Color, HitRegion, PathSegment, Point, Rect, Scene, SceneItem, Stroke, Transform,
};

use std::fmt;
use std::sync::Arc;

/// Version of the plugin contract. A plugin built for another version refuses
/// to activate with a clear error instead of failing in a strange way later.
pub const API_VERSION: u32 = 0;

/// A plugin identifier (`Arc<str>`, not `&'static str`, so Lua plugins can use it).
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginId(Arc<str>);

impl PluginId {
    pub fn new(id: impl Into<Arc<str>>) -> Self {
        PluginId(id.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("PluginId").field(&self.0).finish()
    }
}

impl fmt::Display for PluginId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl From<&str> for PluginId {
    fn from(id: &str) -> Self {
        PluginId::new(id)
    }
}

impl From<String> for PluginId {
    fn from(id: String) -> Self {
        PluginId::new(id)
    }
}

impl AsRef<str> for PluginId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

/// One entry point: the host hands over its registries and the plugin wires
/// itself in. Registration returns [`Subscription`] handles, so dropping one
/// unregisters that piece.
pub trait Plugin: Send + 'static {
    fn id(&self) -> PluginId;
    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error>;
}

/// Host-side services exposed to a plugin. This is empty in v0 and grows only
/// through a new ADR + `API_VERSION` bump.
pub trait Host {
    fn log(&self) -> &dyn Log;
}

pub trait Log {
    fn info(&self, message: &str);
    fn warn(&self, message: &str);
    fn error(&self, message: &str);
}

/// Opaque registration handle. The host decides what it points at; dropping it
/// unregisters the registration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Subscription(u64);

impl Subscription {
    pub fn new(id: u64) -> Self {
        Subscription(id)
    }

    pub fn id(self) -> u64 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("plugin API version {found} does not match the host version {expected}")]
    ApiVersion { found: u32, expected: u32 },
    #[error("plugin manifest: {0}")]
    Manifest(String),
    #[error("plugin activation: {0}")]
    Activation(String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plugin_id_is_shared_and_prints_itself() {
        let id = PluginId::from("milly.bases");
        assert_eq!(id.as_str(), "milly.bases");
        assert_eq!(id.to_string(), "milly.bases");
        assert_eq!(id, PluginId::new("milly.bases"));
    }

    #[test]
    fn a_subscription_keeps_its_token() {
        assert_eq!(Subscription::new(7).id(), 7);
    }
}

//! Thin adapter: the server catalog and installer live in `milly-plugin-system`.

pub use milly_plugin_system::plugin_catalog::*;

#[cfg(test)]
pub(crate) fn install_bytes(
    entry: &CatalogEntry,
    scope: &std::path::Path,
    bytes: &[u8],
    trust: &CatalogTrust,
) -> Result<(), String> {
    install_verified(
        scope,
        InstallRequest {
            bytes,
            sha256: &entry.sha256,
            id: &entry.id,
            version: Some(&entry.version),
            signature: entry.signature.as_deref(),
            trust,
            allow_unverified_signature: false,
            source: milly_plugin_system::plugin_lock::PluginSource::Server,
            repo: None,
            tag: None,
            commit: None,
        },
    )
    .map(|_| ())
}

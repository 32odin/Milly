//! Obsidian Bases (v1 subset) as a compile-time Milly plugin.
//!
//! A ` ```base ` fence holds a small YAML document: filters, a table view with
//! ordered properties, sorting and a limit. The plugin receives the notes of
//! the active scope through `RenderRequest::notes` and renders a table scene.

mod base;
mod filter;
mod table;

use std::sync::Arc;

use milly_api::{BlockNeeds, Error, Host, Manifest, Plugin, PluginId, RenderRequest, Scene};

pub const MANIFEST: &str = r#"
id = "milly.bases"
name = "Bases"
version = "0.1.0"
api_version = 0
description = "Obsidian Bases v1 tables (filters, order, sort, limit)"

[permissions]
vault_read = true
"#;

pub struct Bases;

impl Plugin for Bases {
    fn id(&self) -> PluginId {
        PluginId::from("milly.bases")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let renderers = host
            .renderers()
            .ok_or_else(|| Error::Activation("host has no renderers".into()))?;
        renderers.register_block_with(
            "base".into(),
            BlockNeeds {
                notes: true,
                dataview: false,
            },
            Arc::new(render),
        );
        Ok(())
    }
}

fn render(request: &RenderRequest<'_>) -> Option<Scene> {
    let base = base::Base::parse(request.body)?;
    if let Some(required) = base.missing(request.plugins) {
        return Some(table::missing(request, required));
    }
    Some(table::table(&base, request))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("bases manifest")
}

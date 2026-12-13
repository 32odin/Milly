//! Built-in compile-time plugins.
//!
//! The list starts with a tiny core plugin so the manifest/registration path is
//! exercised at startup; real command plugins arrive in the next slice.

use milly_api::{Error, Host, Manifest, Plugin, PluginId};

pub const MANIFEST: &str = r#"
id = "milly.core"
name = "Milly core"
version = "0.1.0"
api_version = 0
description = "Built-in plugin that announces the API version"
"#;

pub struct MillyCore;

impl Plugin for MillyCore {
    fn id(&self) -> PluginId {
        PluginId::from("milly.core")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        host.log()
            .info(&format!("Milly API {} ready", milly_api::API_VERSION));
        Ok(())
    }
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("built-in manifest")
}

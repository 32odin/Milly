//! Declarative plugin manifest (`plugin.toml`), readable without running code.

use serde::{Deserialize, Serialize};

use super::{BaseViewKind, CommandId, Error, ViewId};

/// A plugin manifest. Unknown keys are ignored so a newer manifest still loads
/// on an older host; the `api_version` check protects the contract instead.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    pub api_version: u32,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    /// Repository URL. The old `repository` key is accepted as an alias.
    #[serde(default, alias = "repository")]
    pub repo: Option<String>,
    #[serde(default)]
    pub homepage: Option<String>,
    #[serde(default)]
    pub funding_url: Option<String>,
    #[serde(default = "default_entry")]
    pub entry: String,
    #[serde(default)]
    pub permissions: Permissions,
    #[serde(default)]
    pub commands: Vec<CommandSpec>,
    #[serde(default)]
    pub keybindings: Vec<KeybindingSpec>,
    #[serde(default)]
    pub views: Vec<ViewSpec>,
}

fn default_entry() -> String {
    "native".to_owned()
}

impl Manifest {
    pub fn parse(text: &str) -> Result<Self, Error> {
        toml::from_str(text).map_err(|error| Error::Manifest(error.to_string()))
    }

    pub fn load(path: &std::path::Path) -> Result<Self, Error> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| Error::Manifest(format!("{}: {error}", path.display())))?;
        Manifest::parse(&text)
    }

    pub fn check(&self, expected: u32) -> Result<(), Error> {
        // Older manifests keep loading on a newer host: declarative Lua packs
        // stay strings at the script boundary and new settings fields are
        // optional. A manifest from a newer API is still rejected.
        if self.api_version <= expected {
            return Ok(());
        }
        Err(Error::ApiVersion {
            found: self.api_version,
            expected,
        })
    }
}

#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct Permissions {
    #[serde(default)]
    pub vault_read: bool,
    #[serde(default)]
    pub vault_write: bool,
    #[serde(default)]
    pub network: bool,
    #[serde(default)]
    pub filesystem: bool,
    #[serde(default)]
    pub microphone: bool,
    #[serde(default)]
    pub git: bool,
}

/// Where a plugin command is offered besides the command list.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CommandMenu {
    /// The note actions menu.
    Note,
    /// The file / folder / tab context menu.
    File,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CommandSpec {
    pub id: CommandId,
    pub title: String,
    /// Show a ribbon/toolbar button that runs this command directly.
    #[serde(default)]
    pub ribbon: bool,
    /// Context menus that list the command. `None` keeps the legacy placement
    /// in the note menu; `Some([])` places it nowhere.
    #[serde(default)]
    pub menus: Option<Vec<CommandMenu>>,
}

impl CommandSpec {
    pub fn new(id: impl Into<CommandId>, title: impl Into<String>) -> Self {
        CommandSpec {
            id: id.into(),
            title: title.into(),
            ribbon: false,
            menus: None,
        }
    }

    pub fn ribbon(mut self, ribbon: bool) -> Self {
        self.ribbon = ribbon;
        self
    }

    pub fn menus(mut self, menus: Option<Vec<CommandMenu>>) -> Self {
        self.menus = menus;
        self
    }

    /// Whether the command is listed in `menu`.
    pub fn shown_in(&self, menu: CommandMenu) -> bool {
        match &self.menus {
            None => menu == CommandMenu::Note,
            Some(menus) => menus.contains(&menu),
        }
    }

    pub fn command_id(&self) -> CommandId {
        self.id.clone()
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct KeybindingSpec {
    pub command: String,
    pub key: String,
    #[serde(default)]
    pub when: Option<String>,
}

impl KeybindingSpec {
    pub fn command_id(&self) -> crate::CommandId {
        crate::CommandId::from(self.command.as_str())
    }
}

#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ViewSpec {
    pub id: ViewId,
    pub kind: BaseViewKind,
}

impl ViewSpec {
    pub fn view_id(&self) -> ViewId {
        self.id.clone()
    }

    pub fn kind_id(&self) -> BaseViewKind {
        self.kind.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::API_VERSION;

    const SAMPLE: &str = r#"
id = "milly.bases"
name = "Bases"
version = "0.1.0"
api_version = 15
entry = "native"
description = "Таблицы Obsidian Bases"
author = "Milly"
repo = "https://github.com/example/bases"
homepage = "https://example.com/bases"
funding_url = "https://example.com/sponsor"

[permissions]
vault_read = true
vault_write = false

[[commands]]
id = "bases.open"
title = "Bases: открыть"

[[keybindings]]
command = "bases.open"
key = "Ctrl+Shift+B"
when = "editor && !reading"

[[views]]
id = "bases.table"
kind = "table"
"#;

    #[test]
    fn a_manifest_reads_commands_keybindings_and_views() {
        let manifest = Manifest::parse(SAMPLE).unwrap();
        assert_eq!(manifest.id, "milly.bases");
        assert_eq!(manifest.api_version, API_VERSION);
        assert_eq!(manifest.author.as_deref(), Some("Milly"));
        assert_eq!(manifest.repo.as_deref(), Some("https://github.com/example/bases"));
        assert_eq!(manifest.homepage.as_deref(), Some("https://example.com/bases"));
        assert_eq!(manifest.funding_url.as_deref(), Some("https://example.com/sponsor"));
        assert!(manifest.permissions.vault_read);
        assert!(!manifest.permissions.vault_write);
        assert_eq!(manifest.commands[0].id.as_str(), "bases.open");
        assert_eq!(
            manifest.keybindings[0].when.as_deref(),
            Some("editor && !reading")
        );
        assert_eq!(manifest.views[0].kind.as_str(), "table");
        manifest.check(API_VERSION).unwrap();
    }

    #[test]
    fn command_metadata_reads_ribbon_and_menus_with_legacy_defaults() {
        let manifest = Manifest::parse(
            "id = \"demo\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 5\n\n[[commands]]\nid = \"demo.a\"\ntitle = \"A\"\nribbon = true\nmenus = [\"note\", \"file\"]\n\n[[commands]]\nid = \"demo.b\"\ntitle = \"B\"\n",
        )
        .unwrap();
        assert!(manifest.commands[0].ribbon);
        assert!(manifest.commands[0].shown_in(crate::CommandMenu::Note));
        assert!(manifest.commands[0].shown_in(crate::CommandMenu::File));
        assert!(!manifest.commands[1].ribbon);
        assert!(
            manifest.commands[1].shown_in(crate::CommandMenu::Note),
            "commands without menus keep the legacy note-menu placement"
        );
        assert!(!manifest.commands[1].shown_in(crate::CommandMenu::File));
        let hidden = CommandSpec::new("demo.c", "C").menus(Some(Vec::new()));
        assert!(!hidden.shown_in(crate::CommandMenu::Note));
        assert!(!hidden.shown_in(crate::CommandMenu::File));
    }

    #[test]
    fn defaults_keep_a_minimal_manifest_valid() {
        let manifest =
            Manifest::parse("id = \"x\"\nname = \"X\"\nversion = \"0.1\"\napi_version = 1\n")
                .unwrap();
        assert_eq!(manifest.entry, "native");
        assert!(manifest.author.is_none());
        assert!(manifest.repo.is_none());
        assert!(manifest.homepage.is_none());
        assert!(manifest.funding_url.is_none());
        assert_eq!(manifest.permissions, Permissions::default());
        assert!(!manifest.permissions.microphone);
        assert!(manifest.commands.is_empty());
    }

    #[test]
    fn a_foreign_api_version_is_rejected_with_both_numbers() {
        let mut manifest = Manifest::parse(SAMPLE).unwrap();
        manifest.api_version = API_VERSION + 1;
        let error = manifest.check(API_VERSION).unwrap_err();
        assert!(matches!(
            error,
            Error::ApiVersion {
                found,
                expected
            } if found == API_VERSION + 1 && expected == API_VERSION
        ));
        assert!(error.to_string().contains(&(API_VERSION + 1).to_string()));
        assert!(error.to_string().contains(&API_VERSION.to_string()));
    }

    #[test]
    fn older_api_versions_still_load_on_a_newer_host() {
        for version in [0, 1, 2, 3, API_VERSION] {
            let manifest = Manifest::parse(&format!(
                "id = \"x\"\nname = \"X\"\nversion = \"0.1\"\napi_version = {version}\n"
            ))
            .unwrap();
            manifest.check(API_VERSION).unwrap();
        }
    }

    #[test]
    fn broken_toml_is_a_manifest_error() {
        assert!(matches!(Manifest::parse("id = "), Err(Error::Manifest(_))));
    }

    #[test]
    fn the_legacy_repository_key_is_read_as_repo() {
        let manifest = Manifest::parse(
            "id = \"x\"\nname = \"X\"\nversion = \"0.1\"\napi_version = 3\n\
             repository = \"https://github.com/example/x\"\n",
        )
        .unwrap();
        assert_eq!(
            manifest.repo.as_deref(),
            Some("https://github.com/example/x")
        );
    }
}

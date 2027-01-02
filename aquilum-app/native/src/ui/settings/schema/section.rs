use crate::i18n::t;
use crate::ui::icons::{self, Icon};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Ui,
    Editor,
    Mermaid,
    Reader,
    Data,
    Analysis,
    BuiltinPlugins,
    ThirdPartyPlugins,
    Plugins,
    Mcp,
    History,
    Trash,
    Sync,
    Dictation,
    System,
    Shortcuts,
}

impl Section {
    /// Application settings shown under the "Settings" sidebar group.
    pub const APP_SECTIONS: &'static [Section] = &[
        Section::System,
        Section::Ui,
        Section::Editor,
        Section::Mermaid,
        Section::Data,
        Section::Analysis,
        Section::History,
        Section::Trash,
        Section::Sync,
        Section::Mcp,
        Section::Shortcuts,
        Section::BuiltinPlugins,
        Section::ThirdPartyPlugins,
    ];

    pub const ALL: &[Section] = &[
        Section::Ui,
        Section::Editor,
        Section::Mermaid,
        Section::Reader,
        Section::Data,
        Section::Analysis,
        Section::BuiltinPlugins,
        Section::ThirdPartyPlugins,
        Section::Plugins,
        Section::Mcp,
        Section::History,
        Section::Trash,
        Section::Sync,
        Section::Dictation,
        Section::Shortcuts,
        Section::System,
    ];

    /// Native settings page owned by a built-in plugin, if any. Built-in
    /// plugins without a page are toggled from the built-in plugins list only.
    pub fn for_builtin_plugin(id: &str) -> Option<Section> {
        match id {
            "milly.speech" => Some(Section::Dictation),
            "milly.books" => Some(Section::Reader),
            _ => None,
        }
    }

    /// The built-in plugin that owns this settings page, if any.
    pub fn builtin_plugin_id(self) -> Option<&'static str> {
        match self {
            Section::Dictation => Some("milly.speech"),
            Section::Reader => Some("milly.books"),
            _ => None,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Section::Ui => "ui",
            Section::Editor => "editor",
            Section::Mermaid => "mermaid",
            Section::Reader => "reader",
            Section::Data => "data",
            Section::Analysis => "analysis",
            Section::BuiltinPlugins => "builtin-plugins",
            Section::ThirdPartyPlugins => "third-party-plugins",
            Section::Plugins => "plugins",
            Section::Mcp => "mcp",
            Section::History => "history",
            Section::Trash => "trash",
            Section::Sync => "sync",
            Section::Dictation => "dictation",
            Section::System => "system",
            Section::Shortcuts => "shortcuts",
        }
    }

    pub fn from_key(key: &str) -> Option<Section> {
        let key = match key {
            "templates" | "files" => "data",
            "search" => "analysis",
            "reading" => "editor",
            key => key,
        };
        Section::ALL.iter().copied().find(|s| s.key() == key)
    }

    pub fn label(self) -> String {
        match self {
            Section::BuiltinPlugins => t("settings.nav.builtinPlugins"),
            Section::ThirdPartyPlugins => t("settings.nav.thirdPartyPlugins"),
            Section::Mcp if !crate::system::DESKTOP => t("settings.nav.apps"),
            _ => t(&format!("settings.nav.{}", self.key())),
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Section::Ui => icons::MONITOR,
            Section::Editor => icons::TYPE,
            Section::Mermaid => icons::WORKFLOW,
            Section::Reader => icons::BOOK_OPEN,
            Section::Data => icons::FOLDER,
            Section::Analysis => icons::GRAPH_ANALYSIS,
            Section::BuiltinPlugins => icons::PLUG,
            Section::ThirdPartyPlugins => icons::PLUG,
            Section::Plugins => icons::PLUG,
            Section::Mcp => icons::NETWORK,
            Section::History => icons::HISTORY,
            Section::Trash => icons::TRASH,
            Section::Sync => icons::CLOUD,
            Section::Dictation => icons::MIC,
            Section::System => icons::POWER,
            Section::Shortcuts => icons::KEYBOARD,
        }
    }
}

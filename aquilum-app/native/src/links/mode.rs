use crate::i18n::t;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Properties,
    Outline,
    Footnotes,
    Backlinks,
    Outgoing,
    Analysis,
    History,
    Path,
    Bookmarks,
    Tags,
    Figures,
    Git,
}

impl Mode {
    pub const ALL: [Mode; 12] = [
        Mode::Properties,
        Mode::Outline,
        Mode::Footnotes,
        Mode::Backlinks,
        Mode::Outgoing,
        Mode::Figures,
        Mode::Analysis,
        Mode::History,
        Mode::Path,
        Mode::Bookmarks,
        Mode::Tags,
        Mode::Git,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Mode::Properties => "properties",
            Mode::Outline => "outline",
            Mode::Footnotes => "footnotes",
            Mode::Backlinks => "backlinks",
            Mode::Outgoing => "outgoing",
            Mode::Analysis => "analysis",
            Mode::History => "history",
            Mode::Path => "path",
            Mode::Bookmarks => "bookmarks",
            Mode::Tags => "tags",
            Mode::Figures => "figures",
            Mode::Git => "git",
        }
    }

    pub fn from_key(key: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.key() == key)
    }

    pub fn label(self) -> String {
        let key = match self {
            Mode::Properties => "propertiesTab",
            Mode::Outline => "outlineTab",
            Mode::Footnotes => "footnotesTab",
            Mode::Backlinks => "backlinksTab",
            Mode::Outgoing => "outgoingTab",
            Mode::Analysis => "tab",
            Mode::History => "historyTab",
            Mode::Path => "pathTab",
            Mode::Bookmarks => "bookmarksTab",
            Mode::Tags => "tagsTab",
            Mode::Figures => "figuresTab",
            Mode::Git => "gitTab",
        };
        t(&format!("{}.{key}", if self == Mode::Analysis { "analysis" } else { "backlinks" }))
    }

    /// Tabs enabled in Settings -> Interface, in canonical panel order.
    pub fn visible(config: &aquilum_core::settings::models::AppConfig) -> Vec<Mode> {
        let selected = &config.ui.panel_tabs;
        let modes: Vec<Mode> = if selected.is_empty() {
            Mode::ALL.to_vec()
        } else {
            Mode::ALL.into_iter().filter(|mode| selected.iter().any(|key| key == mode.key())).collect()
        };
        if modes.is_empty() { Mode::ALL.to_vec() } else { modes }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    Bm25f,
    AdamicAdar,
    Wikixiv,
}

impl Method {
    pub const ORDER: [Method; 3] = [Method::Bm25f, Method::AdamicAdar, Method::Wikixiv];

    pub fn key(self) -> &'static str {
        match self {
            Method::Bm25f => "bm25f",
            Method::AdamicAdar => "adamicAdar",
            Method::Wikixiv => "wixiv",
        }
    }

    pub fn from_key(key: &str) -> Option<Method> {
        Method::ORDER.into_iter().find(|m| m.key() == key)
    }

    pub fn label(self) -> String {
        t(&format!("analysis.methods.{}", self.key()))
    }

    pub fn enabled(config: &aquilum_core::settings::models::AppConfig) -> Vec<Method> {
        let a = &config.analysis;
        Method::ORDER
            .into_iter()
            .filter(|m| match m {
                Method::Bm25f => a.enable_bm25f,
                Method::AdamicAdar => a.enable_adamic_adar,
                Method::Wikixiv => a.enable_wikixiv,
            })
            .collect()
    }
}

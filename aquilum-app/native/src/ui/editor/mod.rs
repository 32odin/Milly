mod caret;
pub mod change;
mod document;
mod embed;
mod grip;
mod highlight;
mod history;
mod markdown;
pub mod resolve;
mod table;
mod rename;
mod sheet;
pub mod slash;
mod widget;

#[cfg(test)]
mod tests;

pub use rename::rename_editor;
pub use table::Command as TableCommand;
pub use embed::media::media_line;
pub use change::Change;
pub use widget::{Search, Smart, Status, TextEditor};
#[cfg(any(target_os = "android", test))]
pub use widget::is_bare_url;

/// How the note is drawn: live preview or raw Markdown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Live,
    Source,
}

impl Mode {
    pub fn from_setting(value: &str) -> Self {
        if value.trim().eq_ignore_ascii_case("source") {
            Mode::Source
        } else {
            Mode::Live
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Mode::Live => Mode::Source,
            Mode::Source => Mode::Live,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Edit {
    pub range: std::ops::Range<usize>,
    pub inserted: usize,
    pub head: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TextAction {
    Changed(String),
    Edited(Vec<Edit>),
    Outside(Vec<(std::ops::Range<usize>, String)>),
    Entered(String),
    Cancelled,
    Page { down: bool, extend: bool },
    Line { down: bool },
    Menu(Option<ContextMenu>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContextMenu {
    pub around: masonry::kurbo::Rect,
    pub selected: bool,
    pub inserts: bool,
    pub media: bool,
}

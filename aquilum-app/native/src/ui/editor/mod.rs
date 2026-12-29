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

pub use markdown::Mark;
pub use rename::rename_editor;
pub use table::{CommandUi, Command as TableCommand};
pub use embed::media::media_line;
pub(crate) use embed::{appearance_from_settings, set_appearance_from_settings};
pub use change::Change;
pub use widget::{Search, Smart, Status, TextEditor};

#[cfg(any(target_os = "android", test))]
pub use widget::is_bare_url;

/// Optional dimming of text outside the caret's paragraph or sentence.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FocusScope {
    #[default]
    Off,
    Paragraph,
    Sentence,
}

impl FocusScope {
    pub fn from_key(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "paragraph" => FocusScope::Paragraph,
            "sentence" => FocusScope::Sentence,
            _ => FocusScope::Off,
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            FocusScope::Off => "off",
            FocusScope::Paragraph => "paragraph",
            FocusScope::Sentence => "sentence",
        }
    }
}

/// How the note is drawn: live preview, raw Markdown or a read-only render.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Live,
    Source,
    Reading,
}

impl Mode {
    pub fn from_setting(value: &str) -> Self {
        match value.trim().to_ascii_lowercase().as_str() {
            "source" => Mode::Source,
            "reading" => Mode::Reading,
            _ => Mode::Live,
        }
    }

    pub fn toggled(self) -> Self {
        match self {
            Mode::Live => Mode::Source,
            Mode::Source => Mode::Live,
            Mode::Reading => Mode::Live,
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
    VimCommand(String),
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
    pub formatting: bool,
    /// Selected image block: `Some(has_caption)` for images, `None` otherwise.
    pub image: Option<bool>,
    /// Misspelled word under the pointer, as absolute byte offsets.
    pub spell: Option<(usize, usize)>,
}

pub fn highlight_label(color: milly_content::highlight::HighlightColor) -> String {
    use milly_content::highlight::HighlightColor as C;
    let key = match color {
        C::Default => "highlight.default",
        C::Red => "highlight.red",
        C::Orange => "highlight.orange",
        C::Yellow => "highlight.yellow",
        C::Blue => "highlight.blue",
        C::Green => "highlight.green",
        C::Purple => "highlight.purple",
        C::Custom(_) => "highlight.custom",
    };
    crate::i18n::t(key)
}

mod footnotes;
mod mode;
mod notes;
mod outline;
mod panel;
mod tags;

use std::ops::Range;
use std::path::PathBuf;

pub use aquilum_core::markdown::reader_link as reader;
pub use footnotes::footnotes;
pub use mode::{Method, Mode};
pub use notes::{base_warning, linked_file_path};
pub use outline::outline;
pub use panel::run;
pub use tags::matches as tag_matches;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Note(PathBuf, Option<usize>),
    Wiki(String),
    Url(String),
    Spot(Range<usize>),
    Tag(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub title: String,
    pub counter: Option<String>,
    pub target: Target,
    pub reasons: Vec<String>,
    pub depth: usize,
    /// Original markdown heading level for outline rows (`1..=6`).
    pub level: Option<u8>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MentionEdit {
    pub path: PathBuf,
    pub range: Range<usize>,
    pub matched: String,
    pub replacement: String,
    pub offset: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MentionItem {
    pub title: String,
    pub target: Target,
    pub edit: MentionEdit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Listing {
    pub generation: u64,
    pub items: Vec<Item>,
    pub mentions: Vec<MentionItem>,
    pub notice: Option<String>,
}

pub struct Request {
    pub generation: u64,
    pub workspace: PathBuf,
    pub document: PathBuf,
    pub mode: Mode,
    pub method: Method,
    pub text: String,
    pub bookmarks: Vec<PathBuf>,
}

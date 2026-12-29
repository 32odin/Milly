use std::collections::HashMap;
use std::sync::Arc;

use masonry::kurbo::Point;
use masonry::peniko::ImageBrush;
use milly_content::highlight::HighlightColor;

use super::table::Command;

pub type Unresolved = HashMap<String, Option<String>>;

#[derive(Clone, Debug, PartialEq)]
pub enum Fetch<T> {
    Pending,
    Ready(T),
    Missing(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Part {
    Text(String),
    Link { text: String, target: String },
    Progress(f64),
    Check { done: bool, target: String, line: usize },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Table,
    List,
    Tasks,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grid {
    pub shape: Shape,
    pub title: Option<String>,
    pub columns: Vec<String>,
    pub rows: Arc<[Vec<Vec<Part>>]>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Book {
    pub title: String,
    pub linked: bool,
    pub author: String,
    pub cover: Option<ImageBrush>,
    pub pages: Option<(u32, u32)>,
    pub file: Option<std::path::PathBuf>,
    pub page: Option<std::path::PathBuf>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Media {
    pub image: Option<ImageBrush>,
    pub natural: (u32, u32),
    pub video: bool,
    pub path: Option<std::path::PathBuf>,
}

/// Preview card for a `![[note]]` page embed.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    pub title: String,
    pub excerpt: String,
}

#[derive(Clone, Debug)]
pub enum Request {
    TableMenu { at: Point, commands: Vec<(Command, bool)> },
    Open { target: String, wiki: bool, new_tab: bool },
    View(ImageBrush, Option<std::path::PathBuf>),
    Watch { video: std::path::PathBuf, editor: masonry::core::WidgetId },
    ToggleTask { target: String, line: usize },
    InboxMove { target: String, folder: String },
    InboxTag { target: String, tag: String },
    InboxNew { folder: String },
    InboxUndo,
    CardReview { target: String, rating: String },
    Read { file: std::path::PathBuf, page: Option<std::path::PathBuf> },
    Suggest(Option<Suggestions>),
    Commands { editor: masonry::core::WidgetId, caret: masonry::kurbo::Rect, slash: usize },
    LinkTitle { editor: masonry::core::WidgetId, placeholder: String, url: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Suggestions {
    pub editor: masonry::core::WidgetId,
    pub caret: masonry::kurbo::Rect,
    pub query: String,
    pub items: Vec<String>,
    /// Optional theme-token swatch for each item (parallel to `items`; empty
    /// for ordinary title/field suggestions).
    pub colors: Vec<Option<HighlightColor>>,
    pub selected: usize,
}

pub trait Resolver: Send + Sync {
    fn dataview(&self, query: &str) -> (Fetch<Grid>, u64);
    fn media(&self, source: &str, wiki: bool) -> (Fetch<Media>, u64);
    fn book(&self, target: &str) -> (Fetch<Book>, u64);
    fn request(&self, request: Request);
    fn sweep(&self) {}
    fn suggest(&self, _query: &str) -> Option<Vec<String>> {
        None
    }
    fn suggest_min(&self) -> Option<usize> {
        None
    }
    fn unresolved(&self) -> (Arc<Unresolved>, u64) {
        (Arc::default(), 0)
    }
    fn resolve(&self, _targets: Vec<String>) {}
    /// One-line preview for a link target (title and first line).
    fn preview(&self, _target: &str) -> Option<String> {
        None
    }
    /// Page card for a `![[note]]` embed; `None` falls back to the source line.
    fn page(&self, _target: &str) -> Option<Page> {
        None
    }
    /// Changes when cached page cards must be rebuilt.
    fn page_stamp(&self) -> u64 {
        0
    }
    fn video_memory(&self, _video: &std::path::Path) -> Option<crate::video::Memory> {
        None
    }
    /// True when a plugin renders this fence language.
    fn can_render(&self, _language: &str) -> bool {
        false
    }
    /// True when the plugin owning a built-in fence language is active.
    /// Standalone resolvers keep the built-in preview paths enabled.
    fn plugin_active(&self, _language: &str) -> bool {
        true
    }
    /// True when the user selected the Next Mermaid preview engine.
    fn mermaid_next(&self) -> bool {
        false
    }
    /// Scene for a fenced block; `None` leaves the source visible.
    fn render_block(
        &self,
        _language: &str,
        _body: &str,
        _width: f64,
        _font_size: f32,
    ) -> Option<milly_api::Scene> {
        None
    }
    /// Changes when cached plugin block scenes must be rendered again.
    fn block_stamp(&self, _language: &str) -> u64 {
        0
    }
}

mod align;
#[cfg(test)]
mod cell_tests;
mod checkpoints;
mod classify;
mod edges;
mod edit;
#[cfg(test)]
mod embed_tests;
mod embeds;
mod estimate;
mod full;
mod geometry;
mod heights;
mod laid;
mod layout;
mod lines;
mod paragraph;
#[cfg(feature = "memory-probe")]
mod probe;
mod runs;
#[cfg(test)]
mod corpus_blocks;
#[cfg(test)]
mod corpus_inline;
#[cfg(test)]
mod reveal_tests;
mod source;
mod scan;
mod sparse;
#[cfg(test)]
mod style_tests;
#[cfg(test)]
mod tests;
mod text;
mod window;
#[cfg(test)]
mod window_tests;

use std::ops::Range;
use std::sync::Arc;

use super::embed::View;
use super::markdown::{self, Fonts};
use super::resolve::{Resolver, Unresolved};
pub use milly_editor::document::Fold;
pub use paragraph::Paragraph;

/// Real-font layout factory for Mermaid/embed geometry tests.
#[cfg(test)]
pub(crate) fn real_layout() -> impl FnMut(&super::embed::Spec) -> masonry::parley::Layout<masonry::core::BrushIndex> {
    let mut fcx = masonry::parley::FontContext::default();
    let mut lcx = masonry::parley::LayoutContext::new();
    let styles = masonry::core::StyleSet::new(16.0);
    let fonts = Fonts::new(16.0, true, true);
    move |spec| text::spec_layout(&mut fcx, &mut lcx, &styles, &fonts, spec)
}

const NO_RUN: (usize, usize, usize) = (1, 0, 0);

pub struct Embed {
    key: u64,
    pub view: View,
    pub x: f64,
}

pub struct Document {
    full: crop::Rope,
    base: usize,
    text: String,
    entry: markdown::State,
    windowed: bool,
    points: checkpoints::Checkpoints,
    above: f64,
    below: f64,
    view: (f64, f64),
    jump: Option<(usize, f64, f64)>,
    grew: bool,
    lines: lines::Lines,
    blocks: classify::Blocks,
    heights: heights::Heights,
    laid: sparse::Sparse<laid::Laid>,
    embeds: sparse::Sparse<Embed>,
    width: Option<f32>,
    pub markdown: Option<Fonts>,
    saved_markdown: Option<Fonts>,
    plain: bool,
    /// Keep empty lines as vertical spacing (off: collapse them).
    double_break: bool,
    pub resolver: Option<Arc<dyn Resolver>>,
    /// Figure labels/numbers for the whole document, refreshed on layout after
    /// an edit. Shared by every line so references and captions cannot drift.
    figures: Option<Arc<milly_content::FigureIndex>>,
    unresolved: (Arc<Unresolved>, u64),
    pub editing: Option<(usize, (usize, usize), f64)>,
    pub cell: bool,
    pub header: bool,
    pub align: masonry::parley::Alignment,
    /// Show row numbers and column letters around tables.
    pub coordinates: bool,
    slots: Vec<(f64, f64)>,
    spare: std::collections::HashMap<String, Vec<super::table::Laid>>,
    pub uncropped: Option<usize>,
    pub resized: Option<(usize, f64)>,
    pub source: Option<usize>,
    pub keep: (f64, f64),
    pub pins: Vec<usize>,
    pub print: bool,
    edits: Option<Vec<super::Edit>>,
    pub outside: Vec<(Range<usize>, String)>,
    anchor: Option<(usize, f64)>,
    entered: Option<(usize, usize)>,
    pub scrolls: Vec<(usize, usize, f64)>,
    gutters: std::cell::Cell<(usize, usize, usize)>,
    front: usize,
    dirty: Option<Range<usize>>,
    pub rebroke: bool,
    placed: bool,
    shift: f64,
    line: f64,
}

impl Document {
    pub fn new(text: &str) -> Self {
        Document::entire(crop::Rope::from(text))
    }

    pub fn windowed(text: crop::Rope) -> Self {
        Document::of(text, true)
    }

    pub fn entire(text: crop::Rope) -> Self {
        Document::of(text, false)
    }

    fn of(full: crop::Rope, windowed: bool) -> Self {
        let mut doc = Document {
            full,
            base: 0,
            text: String::new(),
            entry: markdown::State::default(),
            windowed,
            points: Default::default(),
            above: 0.0,
            below: 0.0,
            view: (0.0, 0.0),
            jump: None,
            grew: false,
            lines: lines::Lines::new(""),
            blocks: classify::Blocks::new(1),
            heights: heights::Heights::new(1),
            laid: Default::default(),
            embeds: Default::default(),
            width: None,
            markdown: None,
            saved_markdown: None,
            plain: false,
            double_break: false,
            resolver: None,
            figures: None,
            unresolved: (Arc::default(), 0),
            editing: None,
            cell: false,
            header: false,
            align: masonry::parley::Alignment::Start,
            coordinates: true,
            slots: Vec::new(),
            spare: Default::default(),
            uncropped: None,
            resized: None,
            source: None,
            keep: (0.0, 0.0),
            pins: Vec::new(),
            print: false,
            edits: None,
            outside: Vec::new(),
            anchor: None,
            entered: None,
            scrolls: Vec::new(),
            gutters: std::cell::Cell::new(NO_RUN),
            front: 0,
            dirty: None,
            rebroke: false,
            placed: false,
            shift: 0.0,
            line: 0.0,
        };
        doc.rescan();
        doc.load(0, None);
        doc
    }

    fn mark(&mut self, range: Range<usize>) {
        self.gutters.set(NO_RUN);
        self.dirty = Some(match self.dirty.take() {
            Some(dirty) => dirty.start.min(range.start)..dirty.end.max(range.end),
            None => range,
        });
    }
}

#[cfg(test)]
impl Document {
    pub fn double_break(&self) -> bool {
        self.double_break
    }

    /// Number of fenced blocks drawn by a plugin renderer.
    pub fn scene_drawings(&self) -> usize {
        self.embeds
            .iter()
            .filter(|(_, embed)| matches!(embed.view, crate::ui::editor::embed::View::Drawing(_)))
            .count()
    }
}

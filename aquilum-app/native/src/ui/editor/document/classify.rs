use std::borrow::Cow;

pub(super) use milly_editor::document::Blocks;
use super::super::markdown::{self, Block, Fonts, Frame};
use super::{Document, text};

impl Document {
    pub fn set_flavors(&mut self, callouts: bool, tags: bool, double_break: bool) {
        let mut relayout = self.double_break != double_break;
        self.double_break = double_break;
        if let Some(fonts) = self.markdown.as_mut().or(self.saved_markdown.as_mut())
            && (fonts.callouts != callouts || fonts.tags != tags)
        {
            fonts.callouts = callouts;
            fonts.tags = tags;
            relayout |= !self.plain;
        }
        if relayout {
            self.invalidate_all();
        }
    }

    /// Empty source lines are hidden in Markdown preview unless the user
    /// allows double line separators between paragraphs.
    pub fn set_table_coordinates(&mut self, on: bool) {
        if self.coordinates != on {
            self.coordinates = on;
            self.invalidate_all();
        }
    }

    pub(super) fn collapses_blank(&self, line: usize, selection: Option<&std::ops::Range<usize>>) -> bool {
        if !(self.markdown.is_some()
            && !self.plain
            && !self.double_break
            && matches!(self.blocks.get(line).1, Block::Text)
            && self.text[self.lines.range(line)].trim().is_empty())
        {
            return false;
        }
        let span = self.span(line);
        let holds = |at: usize| span.start <= at && at <= span.end;
        let at_selection = selection.is_some_and(|selection| holds(selection.start) || holds(selection.end));
        let at_caret = self.pins.iter().any(|&pin| holds(pin));
        !(at_selection || at_caret)
    }

    pub(in crate::ui::editor) fn ensure_fonts(&mut self, fcx: &mut masonry::parley::FontContext, lcx: &mut masonry::parley::LayoutContext<masonry::core::BrushIndex>, styles: &masonry::core::StyleSet) {
        if let Some(fonts) = self.markdown.as_mut().or(self.saved_markdown.as_mut())
            && fonts.ch == 0.0
        {
            text::measure(fcx, lcx, styles, fonts);
        }
    }

    pub(in crate::ui::editor) fn number_fonts(&self) -> Option<&Fonts> {
        self.markdown.as_ref().or(self.saved_markdown.as_ref())
    }

    pub fn set_markdown(&mut self, fonts: Option<Fonts>) {
        if self.plain {
            self.saved_markdown = fonts;
            return;
        }
        let _zone = aq_trace::zone("документ: разбор блоков");
        self.markdown = fonts;
        self.invalidate_all();
        self.classify();
    }

    /// Draw the note as raw Markdown instead of live preview, or back.
    ///
    /// The source text, caret and history stay untouched: only block classes,
    /// embeds and folds are dropped while the document is plain.
    pub fn set_plain(&mut self, plain: bool) {
        if self.plain == plain {
            return;
        }
        self.plain = plain;
        if plain {
            self.saved_markdown = self.markdown.take();
            self.blocks = Blocks::new(self.lines.count().max(1));
            self.heights = super::heights::Heights::new(self.lines.count().max(1));
            self.embeds = Default::default();
            self.entry = markdown::State::default();
            self.front = 0;
            self.source = None;
        } else {
            self.markdown = self.saved_markdown.take();
        }
        self.invalidate_all();
        self.classify();
    }

    pub fn is_plain(&self) -> bool {
        self.plain
    }

    pub(super) fn classify(&mut self) {
        self.classify_from(0, self.lines.count());
    }

    fn following(&self, j: usize) -> Option<Cow<'_, str>> {
        if j + 1 < self.lines.count() {
            return Some(Cow::Borrowed(&self.text[self.lines.range(j + 1)]));
        }
        (self.end() < self.len()).then(|| Cow::Owned(self.full.line(self.line_of(self.end() + 1)).chunks().collect()))
    }

    pub(super) fn classify_from(&mut self, from: usize, until: usize) {
        if self.markdown.is_none() {
            return;
        }
        let count = self.lines.count();
        let front = if self.base == 0 { crate::frontmatter::end(&self.text).unwrap_or(0) } else { 0 };
        let (from, until) = if front == self.front { (from, until) } else { (0, count) };
        self.front = front;
        let mut state = from.checked_sub(1).and_then(|i| self.blocks.state(i)).unwrap_or(self.entry);
        for j in from..count {
            let line = &self.text[self.lines.range(j)];
            let next = self.following(j);
            let block = if self.lines.start(j) >= front {
                state.step(line, next.as_deref())
            } else if crate::frontmatter::fence(line) {
                (Frame::default(), Block::Rule)
            } else {
                (Frame::default(), Block::Meta)
            };
            drop(next);
            let (changed, same) = self.blocks.set(j, state, block);
            if changed {
                self.laid.remove(j);
            }
            if j + 1 >= until && same {
                self.mark(from..j + 1);
                return;
            }
        }
        self.mark(from..count);
    }
}

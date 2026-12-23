use super::*;
use crate::ui::editor::markdown::{self, Mark};
use milly_content::highlight::HighlightColor;

impl TextEditor {
    pub fn format_mark(this: &mut WidgetMut<'_, Self>, mark: Mark) {
        if this.widget.toggle_mark(mark) {
            this.widget.follow_caret = true;
            Self::edited(this);
        }
    }

    pub fn format_highlight(this: &mut WidgetMut<'_, Self>, color: HighlightColor) {
        if this.widget.apply_highlight(color) {
            this.widget.follow_caret = true;
            Self::edited(this);
        }
    }

    fn in_code_block(&self, at: usize) -> bool {
        let p = self.doc.paragraph(self.doc.at_offset(at));
        p.block.is_code() || matches!(p.block, crate::ui::editor::markdown::Block::Meta)
    }

    pub(super) fn in_code(&self, range: &Range<usize>) -> bool {
        if self.in_code_block(range.start) {
            return true;
        }
        let i = self.doc.at_offset(range.start);
        let p = self.doc.paragraph(i);
        let line = self.doc.line(i);
        let start = range.start.saturating_sub(p.start).min(line.len());
        let end = range.end.saturating_sub(p.start).min(line.len());
        super::markdown::inline_spans(line).into_iter().any(|span| {
            let overlap = if start == end {
                span.whole.start < start && start < span.whole.end
            } else {
                span.whole.start < end && start < span.whole.end
            };
            overlap && matches!(span.kind, milly_editor::markdown::Kind::Code | milly_editor::markdown::Kind::Math)
        })
    }

    pub fn can_format(&self) -> bool {
        self.doc.markdown.is_some() && !self.single_line && !self.readonly && self.relay.is_none() && !self.in_code(&self.selection())
    }

    pub fn preview_highlight(this: &mut WidgetMut<'_, Self>, color: HighlightColor) {
        if this.widget.preview_highlight_color(color) {
            this.widget.follow_caret = true;
            Self::edited(this);
        }
    }

    pub fn finish_highlight_preview(this: &mut WidgetMut<'_, Self>) {
        this.widget.highlight_preview = None;
    }

    pub fn cancel_highlight_preview(this: &mut WidgetMut<'_, Self>) {
        if this.widget.cancel_highlight_preview_state() {
            this.widget.follow_caret = true;
            Self::edited(this);
        }
    }

    pub fn highlight_at_selection(&self) -> Option<HighlightColor> {
        self.highlight_span_at_selection().map(|(_, _, color)| color)
    }

    fn selection_line(&self) -> (Range<usize>, Range<usize>, usize, String) {
        let range = self.selection();
        let (line_start, line_end) = (self.doc.line_at(range.start).start, self.doc.line_at(range.end).end);
        let text = self.doc.copy(line_start..line_end);
        let local = range.start - line_start..range.end - line_start;
        (range, local, line_start, text)
    }

    fn highlight_target(&self, text: &str, local: &Range<usize>, line_start: usize, range: Range<usize>) -> Option<Range<usize>> {
        let target = if range.is_empty() {
            let word = markdown::word_at(text, local.start)?;
            line_start + word.start..line_start + word.end
        } else {
            range
        };
        self.highlight_allowed(&target).then_some(target)
    }

    fn highlight_span_at_selection(&self) -> Option<(Range<usize>, Range<usize>, HighlightColor)> {
        let (_, local, line_start, text) = self.selection_line();
        markdown::highlight_at(&text, local).map(|(whole, inner, color)| {
            (line_start + whole.start..line_start + whole.end, line_start + inner.start..line_start + inner.end, color)
        })
    }

    pub(super) fn cancel_highlight_preview_state(&mut self) -> bool {
        if self.highlight_preview.take().is_none() {
            return false;
        }
        let reverted = self.rewind(false);
        self.history.clear_redo();
        reverted
    }

    pub(super) fn preview_highlight_color(&mut self, color: HighlightColor) -> bool {
        if self.highlight_at_selection() == Some(color) {
            return false;
        }
        if self.highlight_preview.is_none() {
            let (range, local, line_start, text) = self.selection_line();
            let (start, removed) = if let Some((whole, _, _)) = markdown::highlight_at(&text, local.clone()) {
                let whole = line_start + whole.start..line_start + whole.end;
                (whole.start, self.doc.copy(whole))
            } else {
                let Some(target) = self.highlight_target(&text, &local, line_start, range) else { return false };
                (target.start, self.doc.copy(target))
            };
            self.highlight_preview = Some(super::state::HighlightPreview {
                history_len: self.history.len(),
                start,
                removed,
                before: (self.anchor, self.focus),
            });
        }
        if !self.apply_highlight(color) {
            return false;
        }
        let Some((whole, _, _)) = self.highlight_span_at_selection() else { return true };
        let Some(session) = self.highlight_preview.as_ref() else { return true };
        let (start, history_len, removed, before) = (session.start, session.history_len, session.removed.clone(), session.before);
        if whole.start != start || whole.end > self.doc.len() {
            return true;
        }
        let inserted = self.doc.copy(start..whole.end);
        if inserted == removed {
            self.highlight_preview = None;
            self.history.truncate(history_len);
            return true;
        }
        super::replace_highlight_step(&mut self.history, history_len, start, removed, inserted, before, (self.anchor, self.focus));
        true
    }

    pub(super) fn toggle_highlight(&mut self) -> bool {
        let color = self.highlight_at_selection().unwrap_or(HighlightColor::Default);
        self.apply_highlight(color)
    }

    fn remove_span(&mut self, line_start: usize, whole: Range<usize>, inside: Range<usize>) {
        let (whole, inside) = (line_start + whole.start..line_start + whole.end, line_start + inside.start..line_start + inside.end);
        self.dispatch(vec![(whole.start..inside.start, String::new()), (inside.end..whole.end, String::new())], None, Kind::Other);
    }

    pub(super) fn apply_highlight(&mut self, color: HighlightColor) -> bool {
        let (_, local, line_start, text) = self.selection_line();
        let allowed = |target: &Range<usize>| self.highlight_allowed(&(line_start + target.start..line_start + target.end));
        match markdown::highlight_change(&text, &local, color, allowed) {
            Some(markdown::HighlightChange::Remove { whole, inside }) => self.remove_span(line_start, whole, inside),
            Some(markdown::HighlightChange::Recolor { whole, inside, marker }) => {
                let (whole, inside) = (line_start + whole.start, line_start + inside.start);
                self.dispatch(vec![(whole + 2..inside, marker)], None, Kind::Other);
            }
            Some(markdown::HighlightChange::Wrap { target, open }) => {
                let target = line_start + target.start..line_start + target.end;
                let shift = open.len();
                let selection = (self.anchor + shift, self.focus + shift);
                self.dispatch(vec![(target.start..target.start, open), (target.end..target.end, "==".to_owned())], Some(selection), Kind::Other);
            }
            None => return false,
        }
        true
    }

    pub(super) fn toggle_mark(&mut self, mark: Mark) -> bool {
        let range = self.selection();
        if self.in_code_block(range.start) {
            return false;
        }
        let (line_start, line_end) = (self.doc.line_at(range.start).start, self.doc.line_at(range.end).end);
        let text = &self.doc.copy(line_start..line_end);
        let local = range.start - line_start..range.end - line_start;
        match markdown::toggle(text, &local, mark) {
            Some(markdown::Toggle::Remove { whole, inside }) => self.remove_span(line_start, whole, inside),
            Some(markdown::Toggle::Wrap { target, marker }) => {
                if self.in_code(&range) {
                    return false;
                }
                let range = line_start + target.start..line_start + target.end;
                let shift = |at: usize| at + marker.len();
                self.dispatch(vec![(range.start..range.start, marker.to_owned()), (range.end..range.end, marker.to_owned())], Some((shift(self.anchor), shift(self.focus))), Kind::Other);
            }
            None => return false,
        }
        true
    }
}

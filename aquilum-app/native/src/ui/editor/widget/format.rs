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

    pub fn can_format(&self) -> bool {
        self.doc.markdown.is_some() && !self.single_line && !self.readonly && self.relay.is_none()
    }

    pub fn highlight_at_selection(&self) -> Option<HighlightColor> {
        let range = self.selection();
        let (line_start, line_end) = (self.doc.line_at(range.start).start, self.doc.line_at(range.end).end);
        let text = self.doc.copy(line_start..line_end);
        let local = range.start - line_start..range.end - line_start;
        markdown::highlight_at(&text, local).map(|(_, _, color)| color)
    }

    pub(super) fn toggle_highlight(&mut self) -> bool {
        let color = self.highlight_at_selection().unwrap_or(HighlightColor::Default);
        self.apply_highlight(color)
    }

    pub(super) fn apply_highlight(&mut self, color: HighlightColor) -> bool {
        let range = self.selection();
        let (line_start, line_end) = (self.doc.line_at(range.start).start, self.doc.line_at(range.end).end);
        let text = self.doc.copy(line_start..line_end);
        let local = range.start - line_start..range.end - line_start;
        if let Some((whole, inner, current)) = markdown::highlight_at(&text, local) {
            let (whole_start, whole_end) = (line_start + whole.start, line_start + whole.end);
            let (inner_start, inner_end) = (line_start + inner.start, line_start + inner.end);
            if current == color {
                self.dispatch(
                    vec![
                        (whole_start..inner_start, String::new()),
                        (inner_end..whole_end, String::new()),
                    ],
                    None,
                    Kind::Other,
                );
            } else {
                let existing = self.doc.copy(whole_start + 2..inner_start);
                let marker = if color == HighlightColor::Default {
                    String::new()
                } else {
                    color.marker(existing.starts_with('{')).unwrap_or_default()
                };
                self.dispatch(vec![(whole_start + 2..inner_start, marker)], None, Kind::Other);
            }
            return true;
        }
        let target = if range.is_empty() {
            match markdown::word_at(&text, range.start - line_start) {
                Some(word) => line_start + word.start..line_start + word.end,
                None => return false,
            }
        } else {
            range
        };
        if !self.highlight_allowed(&target) {
            return false;
        }
        let open = match color.marker(false) {
            Some(marker) => format!("=={marker}"),
            None => "==".to_owned(),
        };
        let shift = open.len();
        let selection = (self.anchor + shift, self.focus + shift);
        self.dispatch(
            vec![
                (target.start..target.start, open),
                (target.end..target.end, "==".to_owned()),
            ],
            Some(selection),
            Kind::Other,
        );
        true
    }

    pub(super) fn toggle_mark(&mut self, mark: Mark) -> bool {
        let range = self.selection();
        let (line_start, line_end) = (self.doc.line_at(range.start).start, self.doc.line_at(range.end).end);
        let text = &self.doc.copy(line_start..line_end);
        let local = range.start - line_start..range.end - line_start;
        match markdown::enclosing(text, mark, local) {
            Some((whole, inside)) => {
                let (whole, inside) = (line_start + whole.start..line_start + whole.end, line_start + inside.start..line_start + inside.end);
                self.dispatch(vec![(whole.start..inside.start, String::new()), (inside.end..whole.end, String::new())], None, Kind::Other);
            }
            None => {
                let range = match range.is_empty() {
                    false => range,
                    true => match markdown::word_at(text, range.start - line_start) {
                        Some(word) => line_start + word.start..line_start + word.end,
                        None => return false,
                    },
                };
                let marker = mark.marker();
                let shift = |at: usize| at + marker.len();
                self.dispatch(vec![(range.start..range.start, marker.to_owned()), (range.end..range.end, marker.to_owned())], Some((shift(self.anchor), shift(self.focus))), Kind::Other);
            }
        }
        true
    }
}

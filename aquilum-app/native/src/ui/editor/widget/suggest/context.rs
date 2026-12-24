use super::*;

use milly_editor::suggest::{self, key_char};

impl TextEditor {
    fn in_frontmatter(&self) -> bool {
        self.focus < self.doc.front()
    }

    fn typed_before(&self, line_start: usize) -> std::borrow::Cow<'_, str> {
        match (self.doc.slice(line_start..self.focus), self.composed_text()) {
            (typed, "") => typed.into(),
            (typed, composing) => [typed, composing].concat().into(),
        }
    }

    pub(super) fn property_suggest(&self) -> Option<Suggest> {
        if self.single_line || !self.selection().is_empty() || !self.in_frontmatter() {
            return None;
        }
        let caret = self.focus;
        let Range { start: line_start, end: line_end } = self.doc.line_at(caret);
        let before = self.typed_before(line_start);
        let (start, to, items, source) = match before.split_once(':') {
            Some((key, value)) if crate::frontmatter::is_key(key, crate::frontmatter::PAGE_COVER) => {
                let start = key.len() + 1 + (value.len() - value.trim_start().len());
                (start, line_end, crate::cover::suggest_patterns(&before[start..]), Source::Value)
            }
            Some(_) => return None,
            None => {
                let key = before.trim_start();
                if key.is_empty() || !key.starts_with(char::is_alphanumeric) || !key.chars().all(key_char) || !self.doc.slice(caret..line_end).trim().is_empty() {
                    return None;
                }
                (before.len() - key.len(), caret, crate::frontmatter::suggest_keys(key), Source::Key)
            }
        };
        Some(Suggest { from: line_start + start, to, query: before[start..].to_owned(), items, selected: 0, source, choices: Vec::new() })
    }

    pub(in crate::ui::editor::widget) fn slash_typed(&self) -> Option<usize> {
        if self.single_line || self.doc.markdown.is_none() || !self.selection().is_empty() || self.in_frontmatter() || self.compose.is_some() {
            return None;
        }
        let caret = self.focus;
        let paragraph = self.doc.paragraph(self.doc.at_offset(caret));
        if paragraph.block.is_code() || matches!(paragraph.block, Block::Table { .. }) {
            return None;
        }
        let line_start = paragraph.range().start;
        let before = self.doc.slice(line_start..caret);
        let slash = suggest::slash_offset(before, self.in_code(&(caret..caret)))?;
        Some(line_start + slash)
    }

    pub(super) fn suggest_context(&self) -> Option<(usize, usize, String, Source)> {
        if self.single_line || self.doc.markdown.is_none() || !self.selection().is_empty() || self.in_frontmatter() {
            return None;
        }
        let caret = self.focus;
        let paragraph = self.doc.paragraph(self.doc.at_offset(caret));
        if paragraph.block.is_code() {
            return None;
        }
        let Range { start: line_start, end: line_end } = paragraph.range();
        let before = self.typed_before(line_start);
        if self.in_code(&(caret..caret)) {
            return None;
        }
        let after = self.doc.slice(caret..line_end);
        let link = suggest::link_context(&before, after)?;
        Some((line_start + link.start, caret + link.end_shift, link.query, Source::Link { close: link.needs_close }))
    }
}

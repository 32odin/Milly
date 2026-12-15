//! Автозакрытие скобок и кавычек, обрамление выделения.

use super::TextEditor;
use super::state::HighlightSession;
use aquilum_core::markdown::indent::Indent;
use crate::ui::editor::history::Kind;
use super::suggest::HighlightStyle;

pub fn pair_close(c: char) -> Option<char> {
    match c {
        '(' => Some(')'),
        '[' => Some(']'),
        '{' => Some('}'),
        '"' => Some('"'),
        '\'' => Some('\''),
        '`' => Some('`'),
        '«' => Some('»'),
        _ => None,
    }
}

pub fn is_closing(c: char) -> bool {
    matches!(c, ')' | ']' | '}' | '"' | '\'' | '`' | '»')
}

pub fn is_matching_pair(open: char, close: char) -> bool {
    pair_close(open) == Some(close)
}

impl TextEditor {
    pub(super) fn highlight_allowed(&self, range: &std::ops::Range<usize>) -> bool {
        if self.single_line || self.doc.markdown.is_none() {
            return false;
        }
        if range.start < self.doc.front() {
            return false;
        }
        let i = self.doc.at_offset(range.start);
        let paragraph = self.doc.paragraph(i);
        if paragraph.block.is_code() || matches!(paragraph.block, super::Block::Image) || range.end > paragraph.end() {
            return false;
        }
        let text = self.doc.copy(paragraph.range());
        let local = range.start - paragraph.start..range.end - paragraph.start;
        !super::markdown::literal_ranges(&text).into_iter().any(|span| {
            if local.is_empty() {
                span.start < local.start && local.start < span.end
            } else {
                span.start < local.end && local.start < span.end
            }
        })
    }

    pub(super) fn handle_pair_typing(&mut self, text: &str) -> bool {
        let mut chars = text.chars();
        let Some(c) = chars.next() else { return false };
        if chars.next().is_some() {
            return false;
        }

        if self.highlight_session.as_ref().is_some_and(|session| !session.opened) && c != '=' {
            self.highlight_session = None;
        }

        let range = self.selection();
        if !range.is_empty() {
            if c == '=' && self.highlight_allowed(&range) {
                let before = self.doc.before(range.start);
                let after = self.doc.after(range.end);
                let single = before.ends_with('=')
                    && !before.ends_with("==")
                    && after.starts_with('=')
                    && !after.starts_with("==");
                let selected = self.doc.copy(range.clone());
                if single {
                    if let Some(session) = self.highlight_session.as_mut()
                        && !session.opened
                        && session.start + 1 == range.start
                        && session.selected == selected
                    {
                        session.opened = true;
                    }
                } else {
                    self.highlight_session = Some(HighlightSession {
                        history_len: self.history.len(),
                        start: range.start,
                        before: (self.anchor, self.focus),
                        selected,
                        opened: false,
                    });
                }
                let after_wrap = (range.start + 1, range.end + 1);
                self.dispatch(
                    vec![
                        (range.start..range.start, "=".to_owned()),
                        (range.end..range.end, "=".to_owned()),
                    ],
                    Some(after_wrap),
                    Kind::Other,
                );
                if single {
                    self.highlight_request = Some(HighlightStyle::Emoji);
                }
                return true;
            }
            if let Some(close) = pair_close(c) {
                let start = range.start + c.len_utf8();
                self.dispatch(vec![(range.start..range.start, c.to_string()), (range.end..range.end, close.to_string())], Some((start, start + range.len())), Kind::Typing);
                return true;
            }
            return false;
        }

        if c.is_whitespace() && self.empty_highlight_pair(self.focus) {
            let end = self.focus + 2;
            let caret = self.focus + c.len_utf8();
            self.dispatch(vec![(self.focus..end, c.to_string())], Some((caret, caret)), Kind::Other);
            self.highlight_request = None;
            self.highlight_session = None;
            return true;
        }

        if c == '{' && self.empty_highlight_pair(self.focus) && self.highlight_allowed(&(self.focus..self.focus)) {
            let caret = self.focus + 1;
            self.dispatch(vec![(self.focus..self.focus, "{".to_owned())], Some((caret, caret)), Kind::Other);
            self.highlight_request = Some(HighlightStyle::Brace);
            return true;
        }

        if c == '=' {
            let before = self.doc.before(self.focus);
            if before.ends_with('=') && !before.ends_with("==") && self.highlight_allowed(&(self.focus..self.focus)) {
                let next = self.doc.after(self.focus).chars().next();
                if !next.is_some_and(|ch| ch.is_whitespace() || ch == '=') {
                    let start = self.focus - 1;
                    let caret = start + 2;
                    if let Some(session) = self.highlight_session.as_mut()
                        && !session.opened
                        && session.start == start
                    {
                        session.opened = true;
                    }
                    self.dispatch(vec![(self.focus..self.focus, "===".to_owned())], Some((caret, caret)), Kind::Other);
                    self.highlight_request = Some(HighlightStyle::Emoji);
                    return true;
                }
            }
            if before.ends_with('=') && !before.ends_with("==") {
                self.highlight_session = None;
                return false;
            }
            if self.highlight_allowed(&(self.focus..self.focus)) {
                self.highlight_session = Some(HighlightSession {
                    history_len: self.history.len(),
                    start: self.focus,
                    before: (self.anchor, self.focus),
                    selected: String::new(),
                    opened: false,
                });
                let caret = self.focus + 1;
                self.dispatch(vec![(self.focus..self.focus, "=".to_owned())], Some((caret, caret)), Kind::Other);
                return true;
            }
        }

        if is_closing(c) {
            let next_char = self.doc.after(self.focus).chars().next();
            if next_char == Some(c) {
                let next_pos = self.focus + c.len_utf8();
                (self.anchor, self.focus) = (next_pos, next_pos);
                return true;
            }
        }

        if let Some(close) = pair_close(c) {
            let before = self.doc.before(self.focus);
            if (c == '\'' || c == '"' || c == '`') && before.chars().next_back().is_some_and(char::is_alphanumeric) {
                return false;
            }
            let fence = c == '`' && before.strip_suffix("``").is_some_and(|rest| !rest.ends_with(|p: char| p == '`' || p.is_alphanumeric()));
            let i = self.doc.at_offset(self.focus);
            let p = self.doc.paragraph(i);
            let line = self.doc.line(i);
            let prefix = &line[..p.frame.lead + Indent::of(&line[p.frame.lead..]).bytes];
            let block = fence && self.focus == p.start + prefix.len() + 2 && !p.block.is_code() && self.doc.slice(self.focus..p.end()).trim().is_empty();
            let (insert, inside) = match (block, fence) {
                (true, _) => (format!("`\n{prefix}```"), 1),
                (false, true) => ("````".to_owned(), 1),
                (false, false) => (format!("{c}{close}"), c.len_utf8()),
            };
            let inside = self.focus + inside;
            self.dispatch(vec![(self.focus..self.focus, insert)], Some((inside, inside)), Kind::Typing);
            return true;
        }

        false
    }

    pub(super) fn handle_pair_backspace(&mut self) -> bool {
        if !self.selection().is_empty() || self.focus == 0 {
            return false;
        }
        let before = self.doc.before(self.focus);
        let after = self.doc.after(self.focus);
        if before.ends_with("==")
            && after.starts_with("==")
            && !before[..before.len() - 2].ends_with('=')
            && !after[2..].starts_with('=')
        {
            let from = self.focus - 2;
            let to = self.focus + 2;
            self.replace(from..to, "", Kind::Deleting);
            return true;
        }
        let prev = before.chars().next_back();
        let next = after.chars().next();
        if let (Some(p), Some(n)) = (prev, next)
            && is_matching_pair(p, n)
        {
            let from = self.focus - p.len_utf8();
            let to = self.focus + n.len_utf8();
            self.replace(from..to, "", Kind::Deleting);
            return true;
        }
        false
    }
}

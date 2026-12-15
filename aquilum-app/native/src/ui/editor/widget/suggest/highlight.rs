use super::*;
use milly_content::highlight::HighlightColor;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::ui::editor::widget) enum HighlightStyle {
    Emoji,
    Brace,
}

const CHOICES: [HighlightColor; 7] = [
    HighlightColor::Default,
    HighlightColor::Red,
    HighlightColor::Orange,
    HighlightColor::Yellow,
    HighlightColor::Blue,
    HighlightColor::Green,
    HighlightColor::Purple,
];

fn label(color: HighlightColor) -> String {
    match color {
        HighlightColor::Custom([r, g, b]) => {
            format!("{} #{r:02x}{g:02x}{b:02x}", crate::ui::editor::highlight_label(color))
        }
        _ => crate::ui::editor::highlight_label(color),
    }
}

fn custom_hex(query: &str) -> Option<HighlightColor> {
    let digits = query.strip_prefix('#')?;
    if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
    Some(HighlightColor::Custom([byte(0)?, byte(2)?, byte(4)?]))
}

fn filtered(query: &str) -> Vec<HighlightColor> {
    let query = query.trim().to_lowercase();
    CHOICES
        .into_iter()
        .filter(|color| {
            if query.is_empty() {
                return true;
            }
            color
                .aliases()
                .iter()
                .any(|alias| alias.to_lowercase().starts_with(&query))
                || label(*color).to_lowercase().starts_with(&query)
        })
        .collect()
}

impl TextEditor {
    pub(super) fn finish_highlight_session(&mut self, marker_len: usize) {
        let Some(session) = self.highlight_session.take() else {
            return;
        };
        if !session.opened {
            return;
        }
        let whole_len = 2 + marker_len + session.selected.len() + 2;
        let Some(end) = session.start.checked_add(whole_len) else {
            return;
        };
        if end > self.doc.len() {
            return;
        }
        let inserted = self.doc.copy(session.start..end);
        let step = crate::ui::editor::history::Step {
            changes: vec![crate::ui::editor::change::Change {
                at: session.start,
                removed: session.selected,
                inserted,
            }],
            before: session.before,
            after: (self.anchor, self.focus),
            kind: Kind::Other,
            time: std::time::Instant::now(),
        };
        self.history.replace_since(session.history_len, step);
    }

    /// True when the caret sits inside an empty `==|==` pair.
    pub(in crate::ui::editor::widget) fn empty_highlight_pair(&self, caret: usize) -> bool {
        caret >= 2
            && self.doc.before(caret).ends_with("==")
            && self.doc.after(caret).starts_with("==")
    }

    fn emoji_context(&self) -> Option<(usize, usize, Vec<HighlightColor>)> {
        let selection = self.selection();
        if selection.is_empty() {
            if !self.empty_highlight_pair(self.focus) {
                return None;
            }
            return Some((self.focus, self.focus, CHOICES.to_vec()));
        }
        if self.doc.before(selection.start).ends_with("==")
            && self.doc.after(selection.end).starts_with("==")
        {
            return Some((selection.start, selection.start, CHOICES.to_vec()));
        }
        None
    }

    fn brace_context(&self) -> Option<(usize, usize, String, Vec<HighlightColor>)> {
        if !self.selection().is_empty() {
            return None;
        }
        let caret = self.focus;
        let before = self.doc.before(caret);
        let open = before.rfind("=={")?;
        if open > 0 && self.doc.before(open).ends_with('=') {
            return None;
        }
        let query = &before[open + 3..];
        if query.contains('}') || query.contains("==") {
            return None;
        }
        if !self.doc.after(caret).starts_with("==") {
            return None;
        }
        let mut choices = filtered(query);
        if let Some(color) = custom_hex(query) {
            choices.push(color);
        }
        Some((open + 3, caret, query.to_owned(), choices))
    }

    pub(super) fn highlight_suggest(&mut self, _inserted: bool) -> Option<Suggest> {
        let trigger = self.highlight_request.take();
        let current = match self.suggest.as_ref().map(|suggest| suggest.source) {
            Some(Source::Highlight { style }) => Some(style),
            _ => None,
        };
        let style = trigger.or(current)?;
        let (from, to, query, choices) = match style {
            HighlightStyle::Emoji => {
                let (from, to, choices) = self.emoji_context()?;
                (from, to, String::new(), choices)
            }
            HighlightStyle::Brace => self.brace_context()?,
        };
        let items: Vec<String> = choices.iter().map(|color| label(*color)).collect();
        let selected = self
            .suggest
            .as_ref()
            .filter(|suggest| {
                suggest.source == (Source::Highlight { style }) && suggest.query == query
            })
            .map_or(0, |suggest| {
                suggest.selected.min(items.len().saturating_sub(1))
            });
        Some(Suggest {
            from,
            to,
            query,
            items,
            selected,
            source: Source::Highlight { style },
            choices,
        })
    }
}

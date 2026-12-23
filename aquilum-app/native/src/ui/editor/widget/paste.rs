use super::*;
use crate::ui::editor::resolve::Request;
use aquilum_core::markdown::escape;

#[derive(Clone, Copy, PartialEq)]
pub struct Smart {
    pub links: bool,
    pub dashes: bool,
    pub callouts: bool,
    pub tags: bool,
    pub matches: bool,
    pub pairs: bool,
    pub line_numbers: bool,
    pub indent_guides: bool,
    pub double_line_break: bool,
    pub spellcheck: bool,
    pub table_coordinates: bool,
}

impl Default for Smart {
    fn default() -> Self {
        Self {
            links: true,
            dashes: true,
            callouts: true,
            tags: true,
            matches: false,
            pairs: true,
            line_numbers: false,
            indent_guides: true,
            double_line_break: false,
            spellcheck: true,
            table_coordinates: true,
        }
    }
}

impl Smart {
    pub fn from_config(config: &aquilum_core::settings::models::AppConfig) -> Self {
        let editor = &config.editor;
        Self {
            links: editor.auto_link_title,
            dashes: editor.smart_dashes,
            callouts: editor.list_callouts,
            tags: editor.colored_tags,
            matches: editor.selection_matches,
            pairs: editor.auto_pairs,
            line_numbers: editor.line_numbers,
            indent_guides: editor.indent_guides,
            double_line_break: editor.double_line_break,
            spellcheck: editor.spellcheck,
            table_coordinates: editor.table_coordinates,
        }
    }
}

pub fn separate_pasted_frontmatter(text: &str) -> std::borrow::Cow<'_, str> {
    use std::borrow::Cow::{Borrowed, Owned};
    let Some(end) = crate::frontmatter::end(text) else { return Borrowed(text) };
    match text[end..].strip_prefix('\n') {
        None if end == text.len() => Owned(format!("{text}\n\n")),
        Some(rest) if !rest.starts_with('\n') => Owned(format!("{}\n\n{rest}", &text[..end])),
        _ => Borrowed(text),
    }
}

/// Текст — одна голая ссылка: такую вставку (и присланное через «Поделиться») подписывают заголовком страницы.
pub fn is_bare_url(text: &str) -> bool {
    markdown::bare_urls(text).first().is_some_and(|url| *url == (0..text.len()))
}

impl TextEditor {
    pub fn with_smart(mut self, smart: Smart) -> Self {
        self.smart = smart;
        self.doc.set_flavors(smart.callouts, smart.tags, smart.double_line_break);
        self.doc.set_table_coordinates(smart.table_coordinates);
        self
    }

    pub fn set_smart(this: &mut WidgetMut<'_, Self>, smart: Smart) {
        if this.widget.smart != smart {
            this.widget.smart = smart;
            this.widget.doc.set_flavors(smart.callouts, smart.tags, smart.double_line_break);
            this.widget.doc.set_table_coordinates(smart.table_coordinates);
            Self::repaint(this);
        }
    }

    /// Whether `range` overlaps one of line-local `spans` (caret inside a span
    /// when empty).
    pub(super) fn overlapping_spans(&self, range: &std::ops::Range<usize>, spans: impl Iterator<Item = std::ops::Range<usize>>) -> bool {
        let i = self.doc.at_offset(range.start);
        let p = self.doc.paragraph(i);
        let line = self.doc.line(i);
        let start = range.start.saturating_sub(p.start).min(line.len());
        let end = range.end.saturating_sub(p.start).min(line.len());
        spans.into_iter().any(|span| {
            if start == end {
                span.start < start && start < span.end
            } else {
                span.start < end && start < span.end
            }
        })
    }

    /// Whether `range` sits in code, metadata or another inline literal where
    /// prose smart transformations must not rewrite the user's text.
    pub(super) fn literal_context(&self, range: &std::ops::Range<usize>) -> bool {
        if self.in_code_block(range.start) {
            return true;
        }
        let line = self.doc.line(self.doc.at_offset(range.start));
        self.overlapping_spans(range, super::markdown::literal_ranges(line).into_iter())
    }

    pub(super) fn smart_dash(&mut self, text: &str) -> bool {
        let at = self.focus;
        let before = self.doc.before(at);
        if !self.smart.dashes || self.doc.markdown.is_none() || text != " " || self.anchor != at || !before.ends_with("--") || before.ends_with("---") {
            return false;
        }
        if self.in_code(&(at..at)) {
            return false;
        }
        self.replace(at - 2..at, "— ", Kind::Typing);
        true
    }

    pub(super) fn paste_link(&mut self, id: masonry::core::WidgetId, text: &str) -> bool {
        let url = text.trim();
        if !self.smart.links || self.doc.markdown.is_none() || !is_bare_url(url) || crate::images::kind(url) == Some(crate::images::MediaKind::Image) {
            return false;
        }
        let range = self.selection();
        if self.literal_context(&range) {
            return false;
        }
        let before = self.doc.copy(self.doc.floor(range.start.saturating_sub(64))..range.start);
        if before.rfind("](").is_some_and(|i| !before[i..].contains([')', ' '])) {
            return false;
        }
        let selected = self.doc.copy(range).trim().to_owned();
        if !selected.is_empty() {
            self.insert(&format!("[{}]({url})", escape::label(&selected)), Kind::Other);
            return true;
        }
        let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        let placeholder = format!("Fetching Title#{stamp:x}");
        self.insert(&format!("[{placeholder}]({url})"), Kind::Other);
        if let Some(resolver) = &self.doc.resolver {
            resolver.request(Request::LinkTitle { editor: id, placeholder, url: url.to_owned() });
        }
        true
    }

    pub fn resolve_link_title(this: &mut WidgetMut<'_, Self>, placeholder: &str, title: &str) {
        let Some(at) = this.widget.doc.find(placeholder) else { return };
        this.widget.dispatch(vec![(at..at + placeholder.len(), escape::label(title))], None, Kind::Other);
        Self::edited(this);
    }
}

#[cfg(test)]
mod tests {
    use super::TextEditor;
    use super::separate_pasted_frontmatter;

    #[test]
    fn pasted_frontmatter_gets_a_blank_line_after_the_closing_fence() {
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---\nтекст"), "---\na: 1\n---\n\nтекст");
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---"), "---\na: 1\n---\n\n");
        assert_eq!(separate_pasted_frontmatter("---\na: 1\n---  \nтекст"), "---\na: 1\n---  \n\nтекст");
    }

    #[test]
    fn only_a_real_fence_line_counts() {
        for text in ["---\na: 1\n---\n\nтекст", "---\na: 1\n----\nтекст", "---\na: 1\n---abc\nтекст", "текст\n---\na: 1\n---\nтекст", "----\na: 1\n---\nтекст"] {
            assert!(matches!(separate_pasted_frontmatter(text), std::borrow::Cow::Borrowed(_)), "{text}");
        }
    }

    #[test]
    fn smart_dashes_stay_out_of_code() {
        let mut block = TextEditor::new("```\nx-- y\n```").markdown();
        let at = block.doc.whole().find("x-- ").unwrap() + 3;
        (block.anchor, block.focus) = (at, at);
        assert!(!block.smart_dash(" "), "dashes stay intact in code blocks");
        assert_eq!(block.doc.whole(), "```\nx-- y\n```");

        let mut inline = TextEditor::new("`x--`").markdown();
        let at = inline.doc.whole().find("--`").unwrap() + 2;
        (inline.anchor, inline.focus) = (at, at);
        assert!(!inline.smart_dash(" "), "dashes stay intact in inline code");
        assert_eq!(inline.doc.whole(), "`x--`");

        let mut link = TextEditor::new("[x--y](https://example.com)").markdown();
        let at = link.doc.whole().find("x--y").unwrap() + 3;
        (link.anchor, link.focus) = (at, at);
        assert!(link.smart_dash(" "), "link label is prose");
        assert_eq!(link.doc.whole(), "[x— y](https://example.com)");
    }
}

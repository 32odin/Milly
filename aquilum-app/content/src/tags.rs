//! Inline `#tag` scanning shared by the editor and the Tags panel.
//!
//! The input is a Markdown body (without YAML frontmatter). Code blocks,
//! inline code, math, links, images, raw HTML markup and Obsidian `%%`
//! comments are skipped. A tag must be preceded by whitespace (or the start
//! of the text).

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

fn is_tag_char(c: char) -> bool {
    c.is_alphanumeric() || matches!(c, '_' | '-' | '/')
}

/// Return the source ranges of inline tags, including their leading `#`.
pub fn hashtags(text: &str) -> Vec<Range<usize>> {
    let mut protected = protected_ranges(text);
    let comments = comment_ranges(text, &protected);
    protected.extend(comments);

    let mut found = Vec::new();
    let mut at = 0;
    let mut prev = None;
    while at < text.len() {
        let c = text[at..].chars().next().expect("in bounds");
        if c == '#' && prev.is_none_or(char::is_whitespace) && !blocked(&protected, at, at + 1) {
            let end = text[at + 1..]
                .char_indices()
                .find(|(_, c)| !is_tag_char(*c))
                .map_or(text.len(), |(offset, _)| at + 1 + offset);
            let name = text[at + 1..end].trim_end_matches(['-', '/']);
            if !name.is_empty() {
                let tag_end = at + 1 + name.len();
                if !blocked(&protected, at, tag_end) {
                    found.push(at..tag_end);
                }
                at = tag_end;
                prev = text[..tag_end].chars().next_back();
                continue;
            }
        }
        prev = Some(c);
        at += c.len_utf8();
    }
    found
}

fn blocked(ranges: &[Range<usize>], start: usize, end: usize) -> bool {
    ranges
        .iter()
        .any(|range| range.start < end && start < range.end)
}

fn protected_ranges(text: &str) -> Vec<Range<usize>> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_WIKILINKS);
    options.insert(Options::ENABLE_MATH);

    let mut ranges = Vec::new();
    let mut code_blocks = Vec::new();
    let mut linked = Vec::new();
    for (event, range) in Parser::new_ext(text, options).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => code_blocks.push(range.start),
            Event::End(TagEnd::CodeBlock) => {
                if let Some(start) = code_blocks.pop() {
                    ranges.push(start..range.end);
                }
            }
            Event::Code(_)
            | Event::InlineMath(_)
            | Event::DisplayMath(_)
            | Event::Html(_)
            | Event::InlineHtml(_) => ranges.push(range),
            Event::Start(Tag::Link { .. } | Tag::Image { .. }) => linked.push(range.start),
            Event::End(TagEnd::Link | TagEnd::Image) => {
                if let Some(start) = linked.pop() {
                    ranges.push(start..range.end);
                }
            }
            _ => {}
        }
    }
    ranges
}

fn comment_ranges(text: &str, protected: &[Range<usize>]) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut at = 0;
    'outer: while at < text.len() {
        if let Some(range) = protected
            .iter()
            .find(|range| range.start <= at && at < range.end)
        {
            at = range.end;
            continue;
        }
        if text[at..].starts_with("%%") {
            let mut search = at + 2;
            while let Some(found) = text[search..].find("%%").map(|offset| search + offset) {
                if blocked(protected, found, found + 2) {
                    search = found + 2;
                    continue;
                }
                ranges.push(at..found + 2);
                at = found + 2;
                continue 'outer;
            }
        }
        at += text[at..].chars().next().map_or(1, char::len_utf8);
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::hashtags;

    fn tags(text: &str) -> Vec<&str> {
        hashtags(text)
            .into_iter()
            .map(|range| &text[range])
            .collect()
    }

    #[test]
    fn a_tag_is_letters_digits_and_three_joiners_after_whitespace() {
        assert_eq!(
            tags("#тег #tag #вложенный/тег #tag-with-dash #tag_with_underscore"),
            [
                "#тег",
                "#tag",
                "#вложенный/тег",
                "#tag-with-dash",
                "#tag_with_underscore"
            ]
        );
        assert_eq!(
            tags("#2026 #2026a #1/2"),
            ["#2026", "#2026a", "#1/2"],
            "тег из цифр тоже тег"
        );
        assert_eq!(
            tags("#проект/задача/подзадача"),
            ["#проект/задача/подзадача"]
        );
        assert_eq!(
            tags("Конец #тег. И #тег, и #тег!"),
            ["#тег", "#тег", "#тег"]
        );
        assert_eq!(
            tags("# пробел, C# или http://example.com/#anchor, a#no #"),
            Vec::<&str>::new()
        );
        assert_eq!(tags("#tag- и #path/"), ["#tag", "#path"]);
    }

    #[test]
    fn code_math_links_images_html_and_comments_are_not_tags() {
        let text = "\
            ` #inline` $a #math$ [label #link](url) ![alt #image](pic.png) <span data-x=\"#html\"> %%#comment%%\n\
            after #real\n\
            ```\n#fenced\n```\n";
        assert_eq!(tags(text), ["#real"]);
    }
}

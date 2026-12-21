//! Pure Markdown grammar primitives shared by core, editor and content helpers.

use std::ops::Range;

use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub mod indent;
pub mod fence;
pub mod line;
pub mod list;
pub mod quote;

/// Source ranges of code, math, HTML, links and images that plain-text
/// scanners must skip.
pub fn protected_ranges(text: &str) -> Vec<Range<usize>> {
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

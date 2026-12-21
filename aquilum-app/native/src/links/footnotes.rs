use std::ops::Range;

use aquilum_core::markdown::fence::Fence;

use super::{Item, Listing, Target};
use crate::i18n::t;

const LIMIT: usize = 2000;

/// Footnote definitions (`[^id]: text`, with indented continuation lines)
/// outside frontmatter and fenced code.
pub fn footnotes(generation: u64, text: &str) -> Listing {
    let body = aquilum_core::search::analyzer::frontmatter_body(text);
    let base = text.len() - body.len();
    let mut found: Vec<(String, String, Range<usize>)> = Vec::new();
    let mut current: Option<(String, String, Range<usize>)> = None;
    let mut fence = None;
    let mut at = 0usize;
    for raw in body.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\n', '\r']);
        let start = at;
        at += raw.len();
        let inside = fence.is_some();
        fence = Fence::step(fence, line, usize::MAX);
        if inside || fence.is_some() {
            if let Some(definition) = current.take() {
                found.push(definition);
            }
            continue;
        }
        if found.len() + usize::from(current.is_some()) >= LIMIT {
            break;
        }
        let leading = line.len() - line.trim_start_matches([' ', '\t']).len();
        let trimmed = &line[leading..];
        if leading <= 3
            && let Some((id, content)) = definition(trimmed)
        {
            if let Some(definition) = current.take() {
                found.push(definition);
            }
            let range = base + start + leading..base + start + line.trim_end().len();
            current = Some((id, content, range));
            continue;
        }
        if let Some((_, content, range)) = &mut current {
            if trimmed.is_empty() {
                continue;
            }
            if leading >= 2 {
                if !content.is_empty() {
                    content.push(' ');
                }
                content.push_str(trimmed.trim_end());
                range.end = base + start + line.trim_end().len();
                continue;
            }
            if let Some(definition) = current.take() {
                found.push(definition);
            }
        }
    }
    if let Some(definition) = current.take() {
        found.push(definition);
    }
    let items = found
        .into_iter()
        .map(|(id, content, range)| {
            let title = if content.trim().is_empty() {
                format!("[^{id}]")
            } else {
                content.trim().to_owned()
            };
            Item {
                title,
                counter: Some(format!("[^{id}]")),
                target: Target::Spot(range),
                reasons: Vec::new(),
                depth: 0,
                level: None,
            }
        })
        .collect::<Vec<_>>();
    let notice = items.is_empty().then(|| t("backlinks.footnotesEmpty"));
    Listing {
        generation,
        items,
        mentions: Vec::new(),
        notice,
    }
}

fn definition(trimmed: &str) -> Option<(String, String)> {
    let rest = trimmed.strip_prefix("[^")?;
    let close = rest.find("]:")?;
    let id = &rest[..close];
    if id.is_empty() || id.chars().any(char::is_whitespace) {
        return None;
    }
    let content = rest[close + 2..].trim_start();
    Some((id.to_owned(), content.trim_end().to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn definitions_outside_frontmatter_and_code_keep_continuation_lines() {
        let text = "---\nnote: \"[^x]: ignored\"\n---\nText[^1] and[^note].\n\n[^1]: First line\n    continued line\n\n```\n[^code]: hidden\n```\n\n[^note]: Second note\n";
        let listing = footnotes(3, text);
        let rows: Vec<_> = listing
            .items
            .iter()
            .map(|item| {
                let range = match &item.target {
                    Target::Spot(range) => range.clone(),
                    other => panic!("{other:?}"),
                };
                let shown = text[range.clone()].to_owned();
                (item.title.as_str(), item.counter.as_deref(), range, shown)
            })
            .collect();
        assert_eq!(listing.generation, 3);
        assert_eq!(listing.notice, None);
        let first = text.find("[^1]:").unwrap();
        let first_end = text.find("continued line").unwrap() + "continued line".len();
        let note = text.find("[^note]:").unwrap();
        assert_eq!(
            rows,
            [
                (
                    "First line continued line",
                    Some("[^1]"),
                    first..first_end,
                    "[^1]: First line\n    continued line".to_owned()
                ),
                (
                    "Second note",
                    Some("[^note]"),
                    note..note + "[^note]: Second note".len(),
                    "[^note]: Second note".to_owned()
                ),
            ]
        );
    }

    #[test]
    fn a_note_without_footnotes_says_so() {
        let listing = footnotes(7, "просто текст");
        assert_eq!(
            (
                listing.generation,
                listing.items.len(),
                listing.notice.is_some()
            ),
            (7, 0, true)
        );
    }

    #[test]
    fn definitions_allow_up_to_three_spaces_and_empty_bodies() {
        let text = "  [^a]: Indented\n[^b]:\n";
        let listing = footnotes(1, text);
        assert_eq!(
            listing
                .items
                .iter()
                .map(|item| (item.title.as_str(), item.counter.as_deref()))
                .collect::<Vec<_>>(),
            [("Indented", Some("[^a]")), ("[^b]", Some("[^b]"))]
        );
    }
}

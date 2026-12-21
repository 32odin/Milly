use std::collections::BTreeSet;
use std::ops::Range;
use std::path::{Path, PathBuf};

use milly_content::markdown::protected_ranges;

use super::parser::link_ranges;
use super::LINK_LIST_LIMIT;
use crate::search::analyzer::frontmatter;
use crate::search::error::SearchError;
use crate::search::fields::{note_fields, FieldKind};
use crate::search::models::UnlinkedMention;
use crate::search::paths::{markdown_files, same_path, title};
use crate::text::utf16::utf16_len;

#[derive(Clone, Debug, PartialEq, Eq)]
struct Found {
    start: usize,
    end: usize,
    offset: usize,
    matched: String,
}

/// Frontmatter aliases from a note head, both inline/block lists and a scalar.
pub fn aliases(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for field in note_fields(text) {
        if !field.key.eq_ignore_ascii_case("aliases") && !field.key.eq_ignore_ascii_case("alias") {
            continue;
        }
        let values: Vec<String> = if field.kind == FieldKind::List {
            field.items
        } else {
            field
                .text
                .split(',')
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_owned)
                .collect()
        };
        found.extend(
            values
                .into_iter()
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty()),
        );
    }
    found
}

/// Unlinked occurrences of `document`'s title or frontmatter aliases in the
/// other Markdown notes of `root`. Frontmatter, code, math, HTML, Markdown
/// links/images and existing `[[wiki]]` links are excluded.
pub fn unlinked_mentions(
    root: &Path,
    document: &Path,
) -> Result<Vec<UnlinkedMention>, SearchError> {
    let target_text = crate::files::document::read_text(document)?;
    let target_title = title(document);
    let mut terms = vec![target_title];
    terms.extend(aliases(&target_text));
    let mut seen = BTreeSet::new();
    terms.retain(|term| !term.trim().is_empty() && seen.insert(term.to_lowercase()));
    if terms.is_empty() {
        return Ok(Vec::new());
    }

    let mut sources: Vec<PathBuf> = markdown_files(root)
        .filter(|path| !same_path(path, document))
        .collect();
    sources.sort_by(|left, right| {
        title(left)
            .to_lowercase()
            .cmp(&title(right).to_lowercase())
            .then_with(|| left.cmp(right))
    });

    let mut found = Vec::new();
    for source in sources {
        if found.len() >= LINK_LIST_LIMIT {
            break;
        }
        let Ok(text) = crate::files::document::read_text(&source) else {
            continue;
        };
        let source_title = title(&source);
        let path = source.to_string_lossy().into_owned();
        for item in matching(&text, &terms) {
            found.push(UnlinkedMention {
                path: path.clone(),
                title: source_title.clone(),
                offset: item.offset,
                start: item.start,
                end: item.end,
                matched: item.matched,
            });
            if found.len() >= LINK_LIST_LIMIT {
                break;
            }
        }
    }
    Ok(found)
}

fn matching(text: &str, terms: &[String]) -> Vec<Found> {
    let body_start = frontmatter::bounds(text).map_or(0, |bounds| bounds.body);
    let protected = excluded_ranges(text, body_start);
    let (lower, map) = lower_map(text);
    let mut found = Vec::new();
    for term in terms {
        let needle = term.to_lowercase();
        if needle.is_empty() {
            continue;
        }
        for (start, _) in lower.match_indices(&needle) {
            let end = start + needle.len();
            let orig_start = map[start];
            let orig_end = map[end];
            if orig_start < body_start
                || orig_end <= orig_start
                || !boundary(text, orig_start, orig_end)
            {
                continue;
            }
            if protected
                .iter()
                .any(|range| range.start < orig_end && orig_start < range.end)
            {
                continue;
            }
            found.push(Found {
                start: orig_start,
                end: orig_end,
                offset: utf16_len(&text[..orig_start]),
                matched: text[orig_start..orig_end].to_owned(),
            });
        }
    }
    found.sort_by(|left, right| {
        left.start
            .cmp(&right.start)
            .then_with(|| right.end.cmp(&left.end))
    });
    let mut unique = Vec::new();
    for item in found {
        if unique
            .last()
            .is_some_and(|last: &Found| item.start < last.end)
        {
            continue;
        }
        unique.push(item);
    }
    unique
}

/// Map each byte offset in the lowercased copy back to the original character
/// start, so matching stays correct for Cyrillic and other Unicode text.
fn lower_map(text: &str) -> (String, Vec<usize>) {
    let mut lower = String::with_capacity(text.len());
    let mut map = Vec::with_capacity(text.len() + 1);
    for (index, ch) in text.char_indices() {
        for lower_ch in ch.to_lowercase() {
            let start = lower.len();
            lower.push(lower_ch);
            map.extend(std::iter::repeat_n(index, lower.len() - start));
        }
    }
    map.push(text.len());
    (lower, map)
}

fn boundary(text: &str, start: usize, end: usize) -> bool {
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    !text[..start].chars().next_back().is_some_and(word)
        && !text[end..].chars().next().is_some_and(word)
}

fn excluded_ranges(text: &str, body_start: usize) -> Vec<Range<usize>> {
    let body = &text[body_start..];
    let mut ranges: Vec<Range<usize>> = protected_ranges(body)
        .into_iter()
        .map(|range| range.start + body_start..range.end + body_start)
        .collect();
    ranges.extend(
        link_ranges(body)
            .into_iter()
            .map(|range| range.start + body_start..range.end + body_start),
    );
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matches(text: &str, terms: &[&str]) -> Vec<(String, usize, usize)> {
        let terms: Vec<String> = terms.iter().map(|term| (*term).to_owned()).collect();
        matching(text, &terms)
            .into_iter()
            .map(|item| (item.matched, item.start, item.end))
            .collect()
    }

    #[test]
    fn matches_latin_and_cyrillic_case_insensitively_with_word_boundaries() {
        let text = "Проект «Мильн» и Project Milly, но не Millys.";
        let found = matches(text, &["мильн", "project", "milly"]);
        assert_eq!(
            found
                .iter()
                .map(|(matched, ..)| matched.as_str())
                .collect::<Vec<_>>(),
            ["Мильн", "Project", "Milly"]
        );
        assert_eq!(&text[found[0].1..found[0].2], "Мильн");
        assert_eq!(&text[found[1].1..found[1].2], "Project");
        assert_eq!(&text[found[2].1..found[2].2], "Milly");
    }

    #[test]
    fn skips_frontmatter_code_math_links_and_existing_wiki_links() {
        let text = "---\naliases: [Target]\nnote: Target\n---\nTarget and `Target` and $Target$\n\n```\nTarget\n```\n\n[[Target]] [[Other|Target]] [Target](https://example.com) <span data-x=\"Target\">ok</span>";
        let at = text.find("\nTarget").unwrap() + 1;
        assert_eq!(
            matches(text, &["Target"]),
            vec![("Target".to_owned(), at, at + "Target".len())]
        );
    }

    #[test]
    fn reads_alias_lists_and_scalars() {
        assert_eq!(
            aliases("---\naliases: [Карта, Map]\n---\nBody"),
            ["Карта", "Map"]
        );
        assert_eq!(aliases("---\nalias: Map, План\n---\nBody"), ["Map", "План"]);
    }

    #[test]
    fn scans_vault_notes_and_skips_the_target_note() {
        let vault = tempfile::tempdir().unwrap();
        let target = vault.path().join("Цель.md");
        let source = vault.path().join("source.md");
        let code = vault.path().join("code.md");
        std::fs::write(
            &target,
            "---\naliases: [Target]\n---\nЦель упоминает сама себя",
        )
        .unwrap();
        std::fs::write(&source, "Цель и target, но не код.\n").unwrap();
        std::fs::write(&code, "`Target`\n```\nЦель\n```\n").unwrap();

        let found = unlinked_mentions(vault.path(), &target).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].title, "source");
        assert_eq!(found[0].matched, "Цель");
        assert_eq!(found[0].offset, 0);
        assert_eq!(
            &std::fs::read_to_string(&source).unwrap()[found[0].start..found[0].end],
            "Цель"
        );
        assert_eq!(found[1].matched, "target");
        assert_eq!(found[1].offset, "Цель и ".encode_utf16().count());
        assert!(found
            .iter()
            .all(|item| item.title != "Цель" && item.title != "code"));
    }
}

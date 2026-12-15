use std::path::Path;

use aquilum_core::files::document::read_text;
use aquilum_core::search::analyzer::frontmatter;
use aquilum_core::search::error::SearchError;
use aquilum_core::search::models::{SearchIndexStatus, SearchResponse, SearchResult};
use aquilum_core::search::paths::{markdown_files, title};
use aquilum_core::text::cancel::Cancel;
use aquilum_core::text::utf16::utf16_len;
use regex::{Regex, RegexBuilder};

const LIMIT: usize = 50;
const BEFORE: usize = 72;
const AFTER: usize = 188;

pub(in crate::app) fn compile(pattern: &str) -> Result<Regex, String> {
    RegexBuilder::new(pattern)
        .case_insensitive(true)
        .multi_line(true)
        .build()
        .map_err(|error| error.to_string())
}

pub(super) fn search(
    root: &Path,
    pattern: &str,
    cancel: &Cancel,
) -> Result<SearchResponse, SearchError> {
    let regex = compile(pattern).map_err(|message| SearchError::Query { message })?;
    let mut results = Vec::new();
    for path in markdown_files(root) {
        if cancel.is_cancelled() {
            return Err(SearchError::Cancelled);
        }
        let Ok(text) = read_text(&path) else { continue };
        let start = frontmatter::bounds(&text).map_or(0, |bounds| bounds.body);
        let body = &text[start..];
        let mut count = 0;
        let mut first = None;
        for found in regex.find_iter(body) {
            first.get_or_insert(found.start());
            count += 1;
            if count % 512 == 0 && cancel.is_cancelled() {
                return Err(SearchError::Cancelled);
            }
        }
        let Some(first) = first else { continue };
        let extension = path
            .extension()
            .and_then(|value| value.to_str())
            .unwrap_or_default()
            .to_owned();
        results.push(SearchResult {
            path: path.to_string_lossy().into_owned(),
            title: title(&path),
            extension,
            snippet: excerpt(body, first),
            match_count: count,
            match_offset: utf16_len(&text[..start + first]),
            heading: None,
            matched_terms: Vec::new(),
        });
    }
    results.sort_by(|left, right| {
        left.title
            .to_lowercase()
            .cmp(&right.title.to_lowercase())
            .then_with(|| left.path.cmp(&right.path))
    });
    let has_more = results.len() > LIMIT;
    results.truncate(LIMIT);
    Ok(SearchResponse {
        query_terms: Vec::new(),
        results,
        has_more,
        status: SearchIndexStatus::idle(),
    })
}

fn excerpt(text: &str, at: usize) -> String {
    let start = text[..at]
        .char_indices()
        .rev()
        .nth(BEFORE - 1)
        .map_or(0, |(index, _)| index);
    let end = text[at..]
        .char_indices()
        .nth(AFTER)
        .map_or(text.len(), |(index, _)| at + index);
    let shown = text[start..end]
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let before = if start > 0 { "..." } else { "" };
    let after = if end < text.len() { "..." } else { "" };
    format!("{before}{shown}{after}")
}

#[cfg(test)]
mod tests {
    use super::search;
    use aquilum_core::search::error::SearchError;
    use aquilum_core::text::cancel::Cancel;
    use aquilum_core::text::utf16::utf16_len;

    #[test]
    fn regex_search_matches_bodies_and_ignores_frontmatter() {
        let folder = crate::test_dir::tempdir();
        let first = "---\ntags: [needle]\n---\nПервый NEEDLE и ещё needle";
        let second = "---\ntitle: other\n---\nВторой needle";
        std::fs::write(folder.path().join("a.md"), first).unwrap();
        std::fs::write(folder.path().join("b.md"), second).unwrap();
        std::fs::write(folder.path().join("c.md"), "Без совпадений").unwrap();

        let response = search(folder.path(), "needle", &Cancel::never()).unwrap();
        assert_eq!(response.results.len(), 2);
        assert!(response.results[0].snippet.contains("NEEDLE"));
        assert_eq!(response.results[0].match_count, 2);
        assert_eq!(
            response.results[0].match_offset,
            utf16_len(&first[..first.find("NEEDLE").unwrap()])
        );
        assert_eq!(response.results[1].match_count, 1);
    }

    #[test]
    fn an_invalid_pattern_is_a_query_error() {
        let folder = crate::test_dir::tempdir();
        assert!(matches!(
            search(folder.path(), "[", &Cancel::never()),
            Err(SearchError::Query { .. })
        ));
    }
}

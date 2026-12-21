//! Reader source links: `[label](aquilum-reader:book=…&cfi=…)` in book notes.
//!
//! These are ordinary Markdown links, so the editor, export and the core
//! reference rewrite (on book rename) work with them unchanged.

use std::ops::Range;

use crate::links::reader::{href, parse_href};
use aquilum_core::markdown::fence::Fence;

#[derive(Clone, Debug, PartialEq)]
pub struct SourceLink {
    /// Full line range in the note.
    pub line: Range<usize>,
    /// Visible link label (e.g. `p. 12`, `Chapter 2`).
    pub label: String,
    pub cfi: String,
    pub book: Option<String>,
}

pub fn format_link(label: &str, cfi: &str, book: Option<&str>) -> String {
    let label = label.trim();
    let label = if label.is_empty() { "link" } else { label };
    format!(
        "[{}]({})\n",
        aquilum_core::markdown::escape::label(label),
        href(cfi, book)
    )
}

/// Find plain Markdown reader links outside frontmatter and code fences.
pub fn find(text: &str) -> Vec<SourceLink> {
    let body = aquilum_core::search::analyzer::frontmatter_body(text);
    let base = text.len() - body.len();
    let mut found = Vec::new();
    let mut fence: Option<Fence> = None;
    let mut at = base;
    for raw in body.split_inclusive('\n') {
        let line = raw.trim_end_matches(['\n', '\r']);
        let start = at;
        at += raw.len();
        let was = fence.is_some();
        fence = Fence::step(fence, line, usize::MAX);
        if was || fence.is_some() {
            continue;
        }
        links_in_line(line, start, &mut found);
    }
    found
}

fn links_in_line(line: &str, start: usize, out: &mut Vec<SourceLink>) {
    let mut cursor = 0;
    while let Some(open_rel) = line[cursor..].find("](") {
        let open = cursor + open_rel;
        let href_start = open + 2;
        let Some(close_rel) = line[href_start..].find(')') else {
            break;
        };
        let href = &line[href_start..href_start + close_rel];
        if let Some(label_open) = line[..open].rfind('[')
            && !(label_open > 0 && line.as_bytes()[label_open - 1] == b'!')
            && let Some((cfi, book)) = parse_href(href)
        {
            let label = line[label_open + 1..open].trim().to_owned();
            out.push(SourceLink {
                line: start..start + line.len(),
                label,
                cfi,
                book,
            });
        }
        cursor = href_start + close_rel + 1;
    }
}

/// Format an EPUB CFI temporal value (`~seconds`) as `mm:ss` or `hh:mm:ss`.
pub fn timestamp_label(cfi: &str) -> Option<String> {
    let start = cfi.find('~')? + 1;
    let digits: String = cfi[start..]
        .chars()
        .take_while(|ch| ch.is_ascii_digit() || *ch == '.')
        .collect();
    if digits.is_empty() {
        return None;
    }
    let seconds = digits.parse::<f64>().ok()?.max(0.0).floor() as u64;
    let (hours, minutes, seconds) = (seconds / 3600, (seconds % 3600) / 60, seconds % 60);
    Some(if hours > 0 {
        format!("{hours:02}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes:02}:{seconds:02}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::reader::{encode, parse_href};

    #[test]
    fn source_links_are_found_with_labels_and_ignored_in_code_or_frontmatter() {
        let cfi = "epubcfi(/6/4!/4/2/1:0)";
        let link = format_link("p. 12", cfi, Some("Files/book 1.pdf"));
        let doc = format!(
            "---\nlink: [meta](aquilum-reader:cfi=meta)\n---\nOne {link}\nTwo [chapter](aquilum-reader:cfi=chapter)\n![](aquilum-reader:cfi=image)\n```\n[code](aquilum-reader:cfi=code)\n```\n"
        );
        let found = find(&doc);
        assert_eq!(found.len(), 2, "{found:?}");
        assert_eq!(found[0].label, "p. 12");
        assert_eq!(found[0].cfi, cfi);
        assert_eq!(found[0].book.as_deref(), Some("Files/book 1.pdf"));
        assert_eq!(
            &doc[found[0].line.clone()],
            "One [p. 12](aquilum-reader:book=Files%2Fbook+1.pdf&cfi=epubcfi%28%2F6%2F4%21%2F4%2F2%2F1%3A0%29)"
        );
        assert_eq!(found[1].label, "chapter");
        assert_eq!(found[1].cfi, "chapter");
        assert_eq!(found[1].book, None);
    }

    #[test]
    fn formatted_links_round_trip_and_escape_the_label() {
        let line = format_link("part [1]", "epubcfi(/6/2)", Some("Files/book.epub"));
        assert_eq!(
            line,
            "[part \\[1\\]](aquilum-reader:book=Files%2Fbook.epub&cfi=epubcfi%28%2F6%2F2%29)\n"
        );
        let href = line
            .rsplit_once("](")
            .unwrap()
            .1
            .trim_end()
            .trim_end_matches(')');
        assert_eq!(
            parse_href(href),
            Some((
                "epubcfi(/6/2)".to_owned(),
                Some("Files/book.epub".to_owned())
            ))
        );
        assert!(line.contains(&encode("Files/book.epub")));
    }

    #[test]
    fn timestamps_come_from_temporal_cfi_parts() {
        assert_eq!(
            timestamp_label("epubcfi(/6/2!/4~65.5)"),
            Some("01:05".to_owned())
        );
        assert_eq!(
            timestamp_label("epubcfi(/6/2!/4~3661)"),
            Some("01:01:01".to_owned())
        );
        assert_eq!(timestamp_label("epubcfi(/6/2!/4)"), None);
        assert_eq!(timestamp_label("epubcfi(/6/2!/4~bad)"), None);
    }
}

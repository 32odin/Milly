//! Pure wiki-link target parsing shared by core, editor and native adapters.

use std::ops::Range;
use std::path::Path;

const ATTACHMENTS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "bmp", "svg", "webp", "avif", "ico", "tif", "tiff", "heic", "mp3",
    "wav", "m4a", "ogg", "oga", "flac", "opus", "aac", "mp4", "webm", "mkv", "mov", "avi", "m4v",
    "ogv", "pdf", "epub", "fb2", "mobi", "azw", "azw3", "prc", "djvu", "cbz", "cbr", "zip", "docx",
    "xlsx", "pptx",
];

pub struct Parts {
    pub note: Range<usize>,
    pub anchor: Option<Range<usize>>,
    pub label: Option<Range<usize>>,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Target<'a> {
    pub note: &'a str,
    pub anchor: Option<&'a str>,
    pub label: Option<&'a str>,
}

pub fn trimmed(raw: &str, range: Range<usize>) -> Range<usize> {
    let part = &raw[range.clone()];
    let start = range.start + part.len() - part.trim_start().len();
    start..(range.end - (part.len() - part.trim_end().len())).max(start)
}

pub fn parts(raw: &str) -> Parts {
    let (head, label) = match raw.find('|') {
        Some(at) => {
            let end = if raw[..at].ends_with('\\') {
                at - 1
            } else {
                at
            };
            (0..end, Some(trimmed(raw, at + 1..raw.len())))
        }
        None => (0..raw.len(), None),
    };
    let (note, anchor) = match raw[head.clone()].find('#') {
        Some(at) => (
            head.start..head.start + at,
            Some(trimmed(raw, head.start + at + 1..head.end)),
        ),
        None => (head, None),
    };
    Parts {
        note: trimmed(raw, note),
        anchor: anchor.filter(|range| !range.is_empty()),
        label: label.filter(|range| !range.is_empty()),
    }
}

pub fn split(raw: &str) -> Target<'_> {
    let parts = parts(raw);
    Target {
        note: &raw[parts.note],
        anchor: parts.anchor.map(|range| &raw[range]),
        label: parts.label.map(|range| &raw[range]),
    }
}

pub fn base_ranges(raw: &str) -> Option<(Range<usize>, Range<usize>)> {
    let note = parts(raw).note;
    let colon = note.start + raw[note.clone()].find(':')?;
    let name = trimmed(raw, note.start..colon);
    (!name.is_empty()).then(|| (name, trimmed(raw, colon + 1..note.end)))
}

pub fn base_part(raw: &str) -> Option<(&str, &str)> {
    let (name, inner) = base_ranges(raw)?;
    Some((&raw[name], &raw[inner.start..]))
}

pub fn is_attachment(note: &str) -> bool {
    Path::new(note)
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            ATTACHMENTS
                .iter()
                .any(|attachment| extension.eq_ignore_ascii_case(attachment))
        })
}

pub fn strip_markdown_extension(value: &str) -> &str {
    for suffix in [".markdown", ".md"] {
        if value.len() >= suffix.len()
            && value
                .get(value.len() - suffix.len()..)
                .is_some_and(|end| end.eq_ignore_ascii_case(suffix))
        {
            return value.get(..value.len() - suffix.len()).unwrap_or(value);
        }
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target<'a>(note: &'a str, anchor: Option<&'a str>, label: Option<&'a str>) -> Target<'a> {
        Target {
            note,
            anchor,
            label,
        }
    }

    #[test]
    fn splits_note_anchor_and_label() {
        assert_eq!(split("Note"), target("Note", None, None));
        assert_eq!(
            split("  Note # Heading | Alias "),
            target("Note", Some("Heading"), Some("Alias"))
        );
        assert_eq!(split("#Heading"), target("", Some("Heading"), None));
        assert_eq!(split("Note#^abc123"), target("Note", Some("^abc123"), None));
        assert_eq!(
            split("Folder/Note#a#b"),
            target("Folder/Note", Some("a#b"), None)
        );
        assert_eq!(
            split("image.png|610"),
            target("image.png", None, Some("610"))
        );
        assert_eq!(
            split("document.pdf#page=3"),
            target("document.pdf", Some("page=3"), None)
        );
        assert_eq!(split("Note#|Alias"), target("Note", None, Some("Alias")));
        assert_eq!(split("Note|"), target("Note", None, None));
    }

    #[test]
    fn escaped_pipe_separates_the_label() {
        assert_eq!(split(r"Note\|Alias"), target("Note", None, Some("Alias")));
        assert_eq!(
            split(r"Note#Heading\|Alias"),
            target("Note", Some("Heading"), Some("Alias"))
        );
    }

    #[test]
    fn a_colon_in_the_note_part_names_another_base() {
        assert_eq!(base_part("NeuroNet:Notes"), Some(("NeuroNet", "Notes")));
        assert_eq!(
            base_part("NeuroNet:Notes#Heading|Alias"),
            Some(("NeuroNet", "Notes#Heading|Alias"))
        );
        assert_eq!(
            base_part("  Workspace Name :  Folder/Note "),
            Some(("Workspace Name", "Folder/Note "))
        );
        assert_eq!(base_part("NeuroNet:"), Some(("NeuroNet", "")));
        assert_eq!(
            base_part("NeuroNet:#Heading"),
            Some(("NeuroNet", "#Heading"))
        );
        assert_eq!(base_part("A:B:C"), Some(("A", "B:C")));
        assert_eq!(
            base_part(r"NeuroNet:Note\|Alias"),
            Some(("NeuroNet", r"Note\|Alias"))
        );
    }

    #[test]
    fn a_colon_outside_the_note_part_or_without_a_name_is_not_a_base() {
        for raw in [
            "Note",
            "",
            ":Note",
            "  :Note",
            "Note#Heading: problem",
            "Note|Alias: text",
            "#Heading:1",
            r"Note\|A:B",
        ] {
            assert_eq!(base_part(raw), None, "{raw}");
        }
    }

    #[test]
    fn attachments_are_recognised_by_extension_only() {
        assert!(is_attachment("image.PNG"));
        assert!(is_attachment("Files/document.pdf"));
        assert!(!is_attachment("Research.v2"));
        assert!(!is_attachment("v1.2 note"));
        assert!(!is_attachment("Note"));
    }

    #[test]
    fn markdown_extension_is_stripped_case_insensitively() {
        assert_eq!(strip_markdown_extension("Folder/Note.MD"), "Folder/Note");
        assert_eq!(
            strip_markdown_extension("Folder/Note.MARKDOWN"),
            "Folder/Note"
        );
        assert_eq!(strip_markdown_extension("image.png"), "image.png");
        assert_eq!(strip_markdown_extension("md"), "md");
    }
}

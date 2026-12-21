//! Pure helpers for the Inbox triage fenced-block actions (E3, API v12).
//!
//! Native applies these edits through the file gate and journals them for
//! undo; the helpers only compute the text change or validate path fragments.

use std::ops::Range;

const MAX_TAG_CHARS: usize = 64;

/// Normalize a tag to its bare form (`#tag` input accepted). Returns `None`
/// when the tag is empty, too long or contains whitespace/control/hash marks.
pub fn normalize_tag(input: &str) -> Option<String> {
    let tag = input.trim().trim_start_matches('#').trim();
    if tag.is_empty() || tag.chars().count() > MAX_TAG_CHARS {
        return None;
    }
    if tag.chars().any(|ch| {
        ch.is_whitespace() || ch.is_control() || ch == '#' || ch == ',' || ch == '[' || ch == ']'
    }) {
        return None;
    }
    Some(tag.to_owned())
}

fn is_tag_char(ch: char) -> bool {
    ch.is_alphanumeric() || matches!(ch, '_' | '-' | '/')
}

fn has_tag(text: &str, tag: &str) -> bool {
    let needle = format!("#{tag}");
    let mut offset = 0;
    while let Some(found) = text[offset..].find(&needle) {
        let start = offset + found;
        let end = start + needle.len();
        let before = text[..start]
            .chars()
            .next_back()
            .is_none_or(|ch| !is_tag_char(ch));
        let after = text[end..].chars().next().is_none_or(|ch| !is_tag_char(ch));
        if before && after {
            return true;
        }
        offset = end;
    }
    false
}

/// Append an inline `#tag` line to a note unless the tag is already present.
/// Frontmatter, code blocks and inline code are left untouched.
pub fn tag_note(text: &str, tag: &str) -> Option<(Range<usize>, String)> {
    let tag = normalize_tag(tag)?;
    if has_tag(text, &tag) {
        return None;
    }
    let prefix = if text.is_empty() {
        ""
    } else if text.ends_with("\n\n") {
        ""
    } else if text.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    Some((text.len()..text.len(), format!("{prefix}#{tag}\n")))
}

/// Validate a vault-relative destination folder (no absolute, parent or
/// hidden `.milly` segments). Returns the normalized `/`-separated path.
pub fn normalize_folder(input: &str) -> Option<String> {
    let folder = input.trim().replace('\\', "/");
    if folder.is_empty() || folder.starts_with('/') {
        return None;
    }
    let mut parts = Vec::new();
    for part in folder.split('/') {
        let part = part.trim();
        if part.is_empty() || part == "." {
            continue;
        }
        if part == ".." || part.eq_ignore_ascii_case(".milly") || part.contains(':') {
            return None;
        }
        parts.push(part);
    }
    (!parts.is_empty()).then(|| parts.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tags_are_normalized_and_reject_empty_or_unsafe_values() {
        assert_eq!(normalize_tag("  #reading ").as_deref(), Some("reading"));
        assert_eq!(normalize_tag("проект/2026").as_deref(), Some("проект/2026"));
        for bad in [
            "",
            "   ",
            "#",
            "two words",
            "bad,tag",
            "a[b]",
            &"x".repeat(65),
        ] {
            assert_eq!(normalize_tag(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn tagging_appends_once_and_keeps_spacing() {
        let (range, insert) = tag_note("Body", "reading").unwrap();
        assert_eq!(range, 4..4);
        assert_eq!(insert, "\n\n#reading\n");
        assert_eq!(tag_note("Body\n", "reading").unwrap().1, "\n#reading\n");
        assert_eq!(tag_note("Body\n\n", "reading").unwrap().1, "#reading\n");
        assert_eq!(tag_note("", "reading").unwrap().1, "#reading\n");
        assert_eq!(tag_note("Body #reading more", "reading"), None);
        assert_eq!(
            tag_note("Body #reading2", "reading"),
            Some((14..14, "\n\n#reading\n".into()))
        );
        assert!(tag_note("Body", "two words").is_none());
    }

    #[test]
    fn folders_are_relative_and_never_escape_the_vault() {
        assert_eq!(normalize_folder(" Archive ").as_deref(), Some("Archive"));
        assert_eq!(
            normalize_folder("Projects\\2026/").as_deref(),
            Some("Projects/2026")
        );
        for bad in [
            "",
            "/abs",
            "../escape",
            "a/../b",
            "a//../b",
            ".milly",
            "x/.milly/y",
            "C:/tmp",
        ] {
            assert_eq!(normalize_folder(bad), None, "{bad:?}");
        }
    }
}

use super::target::{is_attachment, parts};
use crate::text::utf16::utf16_len;
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
use std::ops::Range;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WikiLink {
    pub target: String,
    pub note_range: Range<usize>,
    pub offset_utf16: usize,
}

pub fn extract(source: &str) -> Vec<WikiLink> {
    let (mut found, mut prior, mut offset_utf16) = (Vec::new(), 0, 0);
    scan(source, |cursor, end, embed| {
        let inner = &source[cursor + 2..end];
        let split = parts(inner);
        let note = &inner[split.note.clone()];
        if note.is_empty() || (embed && is_attachment(note)) {
            return;
        }
        let target_end = split.anchor.as_ref().map_or(split.note.end, |anchor| anchor.end);
        offset_utf16 += utf16_len(&source[prior..cursor]);
        prior = cursor;
        found.push(WikiLink {
            target: inner[split.note.start..target_end].to_owned(),
            note_range: cursor + 2 + split.note.start..cursor + 2 + split.note.end,
            offset_utf16,
        });
    });
    found
}

pub(crate) fn link_ranges(source: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    scan(source, |cursor, end, _| ranges.push(cursor..end + 2));
    ranges
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttachmentRef {
    pub reference: String,
    pub range: Range<usize>,
}

/// Reference text and exact byte range for every embedded attachment.
pub fn attachment_refs(source: &str) -> Vec<AttachmentRef> {
    let mut found = Vec::new();
    scan(source, |cursor, end, embed| {
        let inner = &source[cursor + 2..end];
        let note = parts(inner).note;
        if embed && is_attachment(&inner[note.clone()]) {
            let range = cursor + 2 + note.start..cursor + 2 + note.end;
            found.push(AttachmentRef {
                reference: source[range.clone()].to_owned(),
                range,
            });
        }
    });
    for (event, range) in
        Parser::new_ext(source, Options::all().difference(Options::ENABLE_WIKILINKS))
            .into_offset_iter()
    {
        let Event::Start(Tag::Image { dest_url, .. }) = event else {
            continue;
        };
        if dest_url.contains(':') {
            continue;
        }
        let Some(destination) = image_destination_range(source, range, &dest_url) else {
            continue;
        };
        found.push(AttachmentRef {
            reference: dest_url.into_string(),
            range: destination,
        });
    }
    found.sort_by_key(|found| found.range.start);
    found
}

pub fn attachments(source: &str) -> Vec<String> {
    attachment_refs(source)
        .into_iter()
        .map(|found| found.reference)
        .collect()
}

fn image_destination_range(
    source: &str,
    image: Range<usize>,
    dest_url: &str,
) -> Option<Range<usize>> {
    let slice = source.get(image.clone())?;
    let open = slice.find("](")? + image.start + 2;
    let bytes = source.as_bytes();
    let angle = bytes.get(open) == Some(&b'<');
    let start = open + usize::from(angle);
    let mut end = start;
    if angle {
        while end < image.end && bytes[end] != b'>' {
            end += 1;
        }
    } else {
        let mut depth = 0usize;
        while end < image.end {
            match bytes[end] {
                b'\\' => end += 2,
                b'(' => {
                    depth += 1;
                    end += 1;
                }
                b')' if depth > 0 => {
                    depth -= 1;
                    end += 1;
                }
                b')' | b' ' | b'\t' | b'\n' | b'\r' => break,
                _ => end += 1,
            }
        }
    }
    let end = end.min(image.end);
    let range = start.min(end)..end;
    (source.get(range.clone()) == Some(dest_url)).then_some(range)
}

fn scan(source: &str, mut visit: impl FnMut(usize, usize, bool)) {
    if !source.contains("[[") {
        return;
    }
    let excluded = excluded_ranges(source);
    let bytes = source.as_bytes();
    let (mut cursor, mut excluded_at) = (0, 0);
    while cursor + 3 < bytes.len() {
        if bytes[cursor] != b'[' || bytes[cursor + 1] != b'[' || escaped(bytes, cursor) {
            cursor += 1;
            continue;
        }
        let Some(end) = find_close(bytes, cursor + 2) else {
            cursor += 2;
            continue;
        };
        while excluded_at < excluded.len() && excluded[excluded_at].end <= cursor {
            excluded_at += 1;
        }
        if !excluded.get(excluded_at).is_some_and(|range| overlaps(range, &(cursor..end + 2))) {
            visit(cursor, end, cursor > 0 && bytes[cursor - 1] == b'!' && !escaped(bytes, cursor - 1));
        }
        cursor = end + 2;
    }
}

fn excluded_ranges(source: &str) -> Vec<Range<usize>> {
    let (mut ranges, mut block) = (Vec::new(), None);
    for (event, range) in Parser::new_ext(source, Options::all()).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(_)) => block = Some(range.start),
            Event::End(TagEnd::CodeBlock) => ranges.extend(block.take().map(|start| start..range.end)),
            Event::Code(_) | Event::Html(_) | Event::InlineHtml(_) => ranges.push(range),
            _ => {}
        }
    }
    ranges.sort_by_key(|range| range.start);
    ranges
}

fn find_close(bytes: &[u8], mut cursor: usize) -> Option<usize> {
    while cursor + 1 < bytes.len() {
        if bytes[cursor] == b'\n' || bytes[cursor] == b'\r' {
            return None;
        }
        if bytes[cursor] == b']' && bytes[cursor + 1] == b']' && !escaped(bytes, cursor) {
            return Some(cursor);
        }
        cursor += 1;
    }
    None
}

fn escaped(bytes: &[u8], at: usize) -> bool {
    let mut count = 0;
    let mut cursor = at;
    while cursor > 0 && bytes[cursor - 1] == b'\\' {
        count += 1;
        cursor -= 1;
    }
    count % 2 == 1
}

fn overlaps(left: &Range<usize>, right: &Range<usize>) -> bool {
    left.start < right.end && right.start < left.end
}

#[cfg(test)]
mod tests {
    use super::extract;

    fn targets(source: &str) -> Vec<String> {
        extract(source).into_iter().map(|link| link.target).collect()
    }

    #[test]
    fn extracts_targets_and_ignores_code() {
        let source = "[[Note]] [[Folder/Name|alias]] `[[Code]]`\n```\n[[Block]]\n```";
        assert_eq!(targets(source), ["Note", "Folder/Name"]);
    }

    #[test]
    fn continues_after_an_unclosed_link() {
        let links = extract("[[broken\n[[Note]]");
        assert_eq!(links[0].target, "Note");
    }

    #[test]
    fn keeps_the_anchor_in_the_target_but_not_in_the_note_range() {
        let source = "см. [[Заметка#Заголовок|подпись]]";
        let link = &extract(source)[0];
        assert_eq!(link.target, "Заметка#Заголовок");
        assert_eq!(&source[link.note_range.clone()], "Заметка");
        assert_eq!(link.offset_utf16, "см. ".encode_utf16().count());
    }

    #[test]
    fn links_to_the_current_note_are_not_edges() {
        assert!(extract("[[#Заголовок]] и [[ #^abc ]]").is_empty());
    }

    #[test]
    fn table_cell_alias_does_not_leak_a_backslash_into_the_target() {
        let source = r"| [[Note\|alias]] | [[Folder/Note#H\|a]] |";
        let links = extract(source);
        assert_eq!(links.iter().map(|link| link.target.as_str()).collect::<Vec<_>>(), ["Note", "Folder/Note#H"]);
        assert_eq!(&source[links[0].note_range.clone()], "Note");
    }

    #[test]
    fn embedded_files_are_not_links_but_embedded_notes_are() {
        let source = "![[image.png|610]] ![[document.pdf#page=3]] ![[Заметка]] ![[Заметка#Раздел]] [[image.png]]";
        assert_eq!(targets(source), ["Заметка", "Заметка#Раздел", "image.png"]);
    }

    #[test]
    fn escaped_bang_keeps_a_plain_link() {
        assert_eq!(targets(r"\![[image.png]]"), ["image.png"]);
    }

    #[test]
    fn attachments_are_embedded_files_and_local_images() {
        let text = "![[кадр.png|300]] [[Заметка]] ![[Вставленная заметка]] ![a](<Files/схема 1.png>) ![b](https://x/y.png) `![[код.png]]`";
        assert_eq!(super::attachments(text), ["кадр.png", "Files/схема 1.png"]);
    }

    #[test]
    fn attachment_ranges_cover_only_the_reference_text() {
        let text = "Files/pic.png в тексте; ![[кадр.png|300]] ![a](Files/pic.png \"title\") ![b](<Files/схема 1.png>)";
        let refs = super::attachment_refs(text);
        let ranges: Vec<&str> = refs.iter().map(|found| &text[found.range.clone()]).collect();
        assert_eq!(ranges, ["кадр.png", "Files/pic.png", "Files/схема 1.png"]);
        assert_eq!(refs[0].reference, "кадр.png");
        assert_eq!(refs[1].reference, "Files/pic.png");
    }
}

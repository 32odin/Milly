//! Shared Markdown content primitives.
//!
//! The editor and exporters must agree on how an image line is parsed: alt/label
//! text is the caption, while size/alignment/crop tokens stay parameters.

use std::collections::HashMap;

pub mod content;
pub mod diff;
pub mod highlight;
pub mod markdown;
pub mod media;
pub mod tags;
pub mod wiki;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ImageSpec {
    pub src: String,
    pub wiki: bool,
    pub caption: Option<String>,
    /// Cross-reference anchor from a `{#fig:name}` token in the caption.
    pub label: Option<String>,
    pub width: Option<f64>,
    pub height: Option<f64>,
    pub align: Align,
    pub crop: Option<[f64; 4]>,
    pub title: String,
}

impl Default for ImageSpec {
    fn default() -> Self {
        ImageSpec {
            src: String::new(),
            wiki: false,
            caption: None,
            label: None,
            width: None,
            height: None,
            align: Align::Center,
            crop: None,
            title: String::new(),
        }
    }
}

impl ImageSpec {
    pub fn resize(&mut self, width: f64) {
        self.height = self.height.zip(self.width).map(|(height, old)| height * width / old);
        self.width = Some(width);
    }
}

/// Parse standard `![...](...)`, wiki `![[...]]` or `<img>`.
pub fn parse_image(line: &str) -> ImageSpec {
    let line = line.trim();
    let wiki = line.starts_with("![[");
    let (src, parts, title, html_caption) = if is_html_image(line) {
        let size = [attribute(line, "width"), attribute(line, "height")]
            .map(|value| value.unwrap_or_default().trim_end_matches("px"));
        let parts = if size[0].is_empty() {
            Vec::new()
        } else {
            vec![if size[1].is_empty() {
                size[0].to_owned()
            } else {
                size.join("x")
            }]
        };
        (
            attribute(line, "src").unwrap_or_default().to_owned(),
            parts,
            attribute(line, "title").unwrap_or_default(),
            attribute(line, "alt")
                .filter(|alt| !alt.trim().is_empty())
                .map(str::to_owned),
        )
    } else if let Some(inner) = line.strip_prefix("![[").and_then(|line| line.strip_suffix("]]")) {
        let (target, label) = split_label(inner);
        (
            target.to_owned(),
            label.map_or_else(Vec::new, |label| label.split('|').map(str::to_owned).collect()),
            "",
            None,
        )
    } else {
        let close = line.find("](").unwrap_or(line.len());
        let alt = &line[2.min(line.len())..close.min(line.len())];
        let body = line[(close + 2).min(line.len())..].trim_end_matches(')').trim();
        let (url, title) = match body.strip_prefix('<') {
            Some(rest) => rest.split_once('>').unwrap_or((rest, "")),
            None => body.split_once(char::is_whitespace).unwrap_or((body, "")),
        };
        (
            url.to_owned(),
            alt.split('|').map(str::to_owned).collect(),
            title.trim(),
            None,
        )
    };
    let (width, height, align, crop, parsed_caption) = parse_parts(parts);
    let (caption, label) = split_figure_label(html_caption.or(parsed_caption));
    ImageSpec {
        src,
        wiki,
        caption,
        label,
        width,
        height,
        align,
        crop,
        title: title.to_owned(),
    }
}

/// Strip a `{#fig:name}` label token from the caption.
///
/// The token is metadata, never caption text: it is removed wherever it appears,
/// surrounding spaces are collapsed, and an empty remainder becomes `None`.
/// A label without a caption is kept but does not make the image a numbered
/// figure; labels attach to captions.
fn split_figure_label(caption: Option<String>) -> (Option<String>, Option<String>) {
    let Some(caption) = caption else {
        return (None, None);
    };
    let mut kept = String::with_capacity(caption.len());
    let mut label = None;
    let mut rest = caption.as_str();
    while let Some(start) = rest.find("{#") {
        kept.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        match after.find('}') {
            Some(end) => {
                let inner = after[..end].trim();
                if is_figure_label(inner) {
                    label.get_or_insert_with(|| inner.to_owned());
                } else {
                    kept.push_str(&rest[start..start + 2 + end + 1]);
                }
                rest = &after[end + 1..];
            }
            None => {
                kept.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    kept.push_str(rest);
    let caption = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    (Some(caption).filter(|text| !text.is_empty()), label)
}

fn is_figure_label(inner: &str) -> bool {
    inner.strip_prefix("fig:").is_some_and(|name| {
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    })
}

/// One numbered figure in document order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FigureEntry {
    pub number: usize,
    pub label: Option<String>,
    pub caption: String,
    /// Byte offset of the image line in the source.
    pub offset: usize,
}

impl FigureEntry {
    /// HTML anchor for this figure (`fig-name`), when it has a label.
    pub fn anchor(&self) -> Option<String> {
        self.label.as_deref().map(figure_anchor)
    }
}

/// Stable HTML anchor for a `fig:name` label.
pub fn figure_anchor(label: &str) -> String {
    format!("fig-{}", label.strip_prefix("fig:").unwrap_or(label).replace(':', "-"))
}

/// Labels and numbers for one document, computed from the source on every render.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FigureIndex {
    labels: HashMap<String, usize>,
    entries: Vec<FigureEntry>,
    count: usize,
}

impl FigureIndex {
    /// Scan Markdown lines the same way the editor numbers figures: fenced code
    /// is skipped, and only images with a caption are numbered.
    pub fn scan(body: &str) -> Self {
        let mut index = FigureIndex::default();
        let mut fence: Option<(u8, usize)> = None;
        let mut offset = 0;
        for line in body.split_inclusive('\n') {
            let start = offset;
            offset += line.len();
            let trimmed = line_content(line).trim();
            if let Some((ch, len)) = fence {
                if closes_fence(trimmed, (ch, len)) {
                    fence = None;
                }
                continue;
            }
            if let Some(marker) = fence_marker(trimmed) {
                fence = Some(marker);
                continue;
            }
            if let Some(image) = figure_image(line) {
                index.count += 1;
                let caption = image.caption.unwrap_or_default();
                index.entries.push(FigureEntry { number: index.count, label: image.label.clone(), caption, offset: start });
                if let Some(label) = image.label {
                    index.labels.entry(label).or_insert(index.count);
                }
            }
        }
        index
    }

    pub fn count(&self) -> usize {
        self.count
    }

    /// Figures in document order, with cleaned captions and optional labels.
    pub fn entries(&self) -> &[FigureEntry] {
        &self.entries
    }

    /// Number of the first figure with this label (`fig:name`), if any.
    pub fn number(&self, label: &str) -> Option<usize> {
        self.labels.get(label.trim()).copied()
    }

    /// First figure with this label (`fig:name`), if any.
    pub fn entry(&self, label: &str) -> Option<&FigureEntry> {
        self.number(label).and_then(|number| self.entries.iter().find(|entry| entry.number == number))
    }

    /// Replace `[[#fig:name]]` using the resolved figure entry (for example
    /// its caption), outside fenced code. Unknown labels stay literal so a
    /// typo is visible, not silently dropped.
    pub fn replace_references_with(&self, body: &str, format: &dyn Fn(&FigureEntry) -> String) -> String {
        let mut out = String::with_capacity(body.len());
        let mut fence: Option<(u8, usize)> = None;
        for line in body.split_inclusive('\n') {
            let trimmed = line_content(line).trim_start();
            if let Some((ch, len)) = fence {
                if closes_fence(trimmed, (ch, len)) {
                    fence = None;
                }
                out.push_str(line);
                continue;
            }
            if let Some(marker) = fence_marker(trimmed) {
                fence = Some(marker);
                out.push_str(line);
                continue;
            }
            self.replace_line(line, format, &mut out);
        }
        out
    }

    fn replace_line(&self, line: &str, format: &dyn Fn(&FigureEntry) -> String, out: &mut String) {
        let code = code_ranges(line);
        let mut at = 0;
        while let Some(found) = line[at..].find("[[#fig:") {
            let start = at + found;
            if code.iter().any(|span| span.start <= start && start < span.end) {
                out.push_str(&line[at..start + 2]);
                at = start + 2;
                continue;
            }
            let after = &line[start + 2..];
            let Some(end) = after.find("]]") else {
                out.push_str(&line[at..]);
                return;
            };
            out.push_str(&line[at..start]);
            let label = &after[..end];
            let label = label.trim().strip_prefix('#').unwrap_or(label.trim());
            match self.entry(label) {
                Some(entry) => out.push_str(&format(entry)),
                None => out.push_str(&line[start..start + 2 + end + 2]),
            }
            at = start + 2 + end + 2;
        }
        out.push_str(&line[at..]);
    }
}

/// Byte ranges of inline code spans (matching backtick runs) on one line.
pub fn code_ranges(line: &str) -> Vec<std::ops::Range<usize>> {
    let bytes = line.as_bytes();
    let mut ranges = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] != b'`' {
            at += 1;
            continue;
        }
        let mut run = 1;
        while at + run < bytes.len() && bytes[at + run] == b'`' {
            run += 1;
        }
        let open = at;
        let mut scan = at + run;
        let mut close = None;
        while scan < bytes.len() {
            if bytes[scan] != b'`' {
                scan += 1;
                continue;
            }
            let mut found = 1;
            while scan + found < bytes.len() && bytes[scan + found] == b'`' {
                found += 1;
            }
            if found == run {
                close = Some(scan);
                break;
            }
            scan += found;
        }
        match close {
            Some(close) => {
                ranges.push(open..close + run);
                at = close + run;
            }
            None => at = open + run,
        }
    }
    ranges
}

/// Opening Markdown code fence marker (` ``` ` or `~~~`) on a trimmed line.
pub fn fence_marker(trimmed: &str) -> Option<(u8, usize)> {
    let byte = *trimmed.as_bytes().first()?;
    if byte != b'`' && byte != b'~' {
        return None;
    }
    let len = trimmed.bytes().take_while(|candidate| *candidate == byte).count();
    (len >= 3).then_some((byte, len))
}

/// Whether a trimmed line closes an open code fence.
pub fn closes_fence(trimmed: &str, (byte, len): (u8, usize)) -> bool {
    trimmed.len() >= len && trimmed.bytes().take(len).all(|candidate| candidate == byte)
}

/// Standalone Markdown image line (`![alt](src)` or `![[embed]]`).
pub fn is_image_line(trimmed: &str) -> bool {
    (trimmed.starts_with("![") && trimmed.ends_with(')'))
        || (trimmed.starts_with("![[") && trimmed.ends_with("]]"))
}

/// Line content after any blockquote markers, matching the editor frame lead.
fn line_content(line: &str) -> &str {
    let (marker, _) = crate::markdown::quote::markers(line, usize::MAX);
    &line[marker..]
}

/// A standalone captioned image line that counts as a numbered figure, with any
/// blockquote prefix before its content.
///
/// Wiki page embeds (`![[note|alias]]`) look like wiki images but render as
/// page cards, so they are never figures even when they carry an alias.
pub fn figure_line(line: &str) -> Option<(&str, ImageSpec)> {
    let (marker, _) = crate::markdown::quote::markers(line, usize::MAX);
    let (prefix, content) = line.split_at(marker);
    let trimmed = content.trim();
    if is_page_embed(trimmed) || !is_image_line(trimmed) {
        return None;
    }
    let image = parse_image(trimmed);
    image.caption.as_deref().filter(|caption| !caption.trim().is_empty())?;
    Some((prefix, image))
}

pub fn figure_image(line: &str) -> Option<ImageSpec> {
    figure_line(line).map(|(_, image)| image)
}

pub fn format_image(spec: &ImageSpec) -> String {
    let caption = caption_with_label(spec);
    let mut params = Vec::new();
    match (spec.width, spec.height) {
        (Some(width), Some(height)) => params.push(format!(
            "{}x{}",
            width.round() as i64,
            height.round() as i64
        )),
        (Some(width), None) => params.push(format!("{}", width.round() as i64)),
        _ => {}
    }
    match spec.align {
        Align::Start => params.push("left".into()),
        Align::End => params.push("right".into()),
        Align::Center => {}
    }
    if let Some([left, top, right, bottom]) = spec.crop.filter(|crop| *crop != [0.0, 0.0, 100.0, 100.0]) {
        params.push(format!(
            "crop={},{},{},{}",
            number(left),
            number(top),
            number(right),
            number(bottom)
        ));
    }
    if spec.wiki {
        let mut parts = vec![spec.src.clone()];
        parts.extend(params);
        if let Some(caption) = caption {
            parts.push(caption);
        }
        format!("![[{}]]", parts.join("|"))
    } else {
        let src = if spec.src.chars().any(char::is_whitespace) {
            format!("<{}>", spec.src)
        } else {
            spec.src.clone()
        };
        let title = if spec.title.is_empty() {
            String::new()
        } else {
            format!(" {}", spec.title)
        };
        let mut parts = Vec::new();
        if let Some(caption) = caption {
            parts.push(caption);
        }
        parts.extend(params);
        format!("![{}]({src}{title})", parts.join("|"))
    }
}

fn caption_with_label(spec: &ImageSpec) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(caption) = spec.caption.as_deref().filter(|caption| !caption.trim().is_empty()) {
        parts.push(caption.to_owned());
    }
    if let Some(label) = &spec.label {
        parts.push(format!("{{#{label}}}"));
    }
    (!parts.is_empty()).then(|| parts.join(" "))
}

type ParsedParts = (Option<f64>, Option<f64>, Align, Option<[f64; 4]>, Option<String>);

fn parse_parts(parts: Vec<String>) -> ParsedParts {
    let mut width = None;
    let mut height = None;
    let mut align = Align::Center;
    let mut crop = None;
    let mut caption = Vec::new();
    let size = |part: &str| {
        part.parse::<f64>()
            .ok()
            .filter(|value| *value > 0.0 && part.bytes().all(|byte| byte.is_ascii_digit()))
    };
    for part in parts {
        match part.trim() {
            "left" => align = Align::Start,
            "right" => align = Align::End,
            "center" => align = Align::Center,
            part => {
                if let Some(value) = part.strip_prefix("crop=") {
                    let values: Vec<f64> = value
                        .split(',')
                        .filter_map(|number| number.trim().parse::<f64>().ok())
                        .map(|number| (number.clamp(0.0, 100.0) * 10.0).round() / 10.0)
                        .collect();
                    if let [left, top, right, bottom] = values[..]
                        && right > left
                        && bottom > top
                    {
                        crop = Some([left, top, right, bottom]);
                    }
                } else if let Some(value) = size(part) {
                    width = Some(value);
                } else if let Some((w, h)) = part
                    .split_once('x')
                    .and_then(|(w, h)| size(w).zip(size(h)))
                {
                    (width, height) = (Some(w), Some(h));
                } else if !part.trim().is_empty() {
                    caption.push(part.trim().to_owned());
                }
            }
        }
    }
    (width, height, align, crop, (!caption.is_empty()).then(|| caption.join(" | ")))
}

fn split_label(inner: &str) -> (&str, Option<&str>) {
    let (target, label) = match inner.split_once('|') {
        Some((target, label)) => (target, Some(label)),
        None => (inner, None),
    };
    let target = target.split_once('#').map_or(target, |(target, _)| target).trim();
    (target, label)
}

fn embeddable(source: &str) -> bool {
    media::kind(source).is_some() || media::extension(source).is_none()
}

fn wiki_note(raw: &str) -> &str {
    let head = match raw.find('|') {
        Some(at) => &raw[..if raw[..at].ends_with('\\') { at - 1 } else { at }],
        None => raw,
    };
    head.split_once('#').map_or(head, |(note, _)| note).trim()
}

/// Whether a whole line is an image/media embed (Markdown or wiki syntax).
pub fn is_embed(line: &str) -> bool {
    let line = line.trim();
    if let Some(inner) = line.strip_prefix("![[").and_then(|l| l.strip_suffix("]]")) {
        return !inner.contains(['[', ']']) && media::kind(wiki_note(inner)).is_some();
    }
    let Some(rest) = line.strip_prefix("![") else {
        return false;
    };
    let Some(close) = rest.find(']') else {
        return false;
    };
    let Some(body) = rest[close + 1..].strip_prefix('(').and_then(|b| b.strip_suffix(')')) else {
        return false;
    };
    let body = body.trim();
    let balanced = match body.strip_prefix('<').and_then(|b| b.strip_suffix('>')) {
        Some(source) => !source.is_empty() && !source.contains(['<', '>']),
        None => !body.is_empty() && !body.contains(['(', ')']),
    };
    balanced && embeddable(&parse_image(line).src)
}

/// Whether a whole line is a `![[note]]` page embed (a wiki embed whose
/// target is not a media file).
pub fn is_page_embed(line: &str) -> bool {
    let line = line.trim();
    let Some(inner) = line.strip_prefix("![[").and_then(|l| l.strip_suffix("]]")) else {
        return false;
    };
    !inner.contains(['[', ']']) && media::kind(wiki_note(inner)).is_none()
}

/// Whether a line starts with an `<img` HTML tag (case-insensitive).
pub fn is_html_image(text: &str) -> bool {
    text.get(..4)
        .is_some_and(|start| start.eq_ignore_ascii_case("<img"))
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag
        .match_indices(name)
        .map(|(at, _)| at + name.len())
        .find(|&end| {
            let before = tag[..end - name.len()].chars().next_back();
            before.is_some_and(char::is_whitespace) && tag[end..].trim_start().starts_with('=')
        })?;
    let value = tag[at..].trim_start()[1..].trim_start();
    match value.chars().next()? {
        quote @ ('"' | '\'') => value[1..].split(quote).next(),
        _ => value
            .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
            .next(),
    }
}

fn number(value: f64) -> String {
    let value = (value * 10.0).round() / 10.0;
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn captions_and_parameters_round_trip() {
        for line in [
            "![Схема|300|right](a.png)",
            "![300|left](a.png)",
            "![[a.png|300|left|Подпись]]",
        ] {
            let spec = parse_image(line);
            assert_eq!(format_image(&spec), line);
        }
        let spec = parse_image("![Схема|300|right](a.png)");
        assert_eq!(spec.caption.as_deref(), Some("Схема"));
        assert_eq!((spec.width, spec.align), (Some(300.0), Align::End));
    }

    #[test]
    fn html_alt_is_a_caption_and_width_is_kept() {
        let spec = parse_image(
            r#"<img alt="Схема" src="Files/a b.png" width="150px" height="80" />"#,
        );
        assert_eq!(spec.src, "Files/a b.png");
        assert_eq!(spec.caption.as_deref(), Some("Схема"));
        assert_eq!((spec.width, spec.height), (Some(150.0), Some(80.0)));
    }

    #[test]
    fn a_label_token_is_removed_from_the_caption_and_round_trips() {
        let spec = parse_image("![Graph of f(x) {#fig:graph}](a.png)");
        assert_eq!(spec.caption.as_deref(), Some("Graph of f(x)"));
        assert_eq!(spec.label.as_deref(), Some("fig:graph"));
        assert_eq!(format_image(&spec), "![Graph of f(x) {#fig:graph}](a.png)");

        let wiki = parse_image("![[a.png|300|right|Plot {#fig:plot}]]");
        assert_eq!(wiki.caption.as_deref(), Some("Plot"));
        assert_eq!(wiki.label.as_deref(), Some("fig:plot"));
        assert_eq!(format_image(&wiki), "![[a.png|300|right|Plot {#fig:plot}]]");
    }

    #[test]
    fn a_malformed_label_stays_in_the_caption() {
        let spec = parse_image("![Text {#fig:}](a.png)");
        assert_eq!(spec.caption.as_deref(), Some("Text {#fig:}"));
        assert_eq!(spec.label, None);
        let spec = parse_image("![Text {#note:x}](a.png)");
        assert_eq!(spec.caption.as_deref(), Some("Text {#note:x}"));
        assert_eq!(spec.label, None);
    }

    #[test]
    fn figure_index_numbers_captions_and_resolves_labels() {
        let body = "![First {#fig:one}](a.png)\n\n![](b.png)\n\n![Second {#fig:two}](c.png)\n";
        let index = FigureIndex::scan(body);
        assert_eq!(index.count(), 2, "only captioned images are figures");
        assert_eq!(index.number("fig:one"), Some(1));
        assert_eq!(index.number("fig:two"), Some(2));
        assert_eq!(index.number("fig:missing"), None);
    }

    #[test]
    fn page_embeds_are_not_figures_even_with_an_alias() {
        let body = "![[Заметка]]\n\n![[Другая|Псевдоним]]\n\n![Real {#fig:real}](a.png)\n";
        let index = FigureIndex::scan(body);
        assert_eq!(index.count(), 1, "page embeds are cards, not numbered figures");
        assert_eq!(index.number("fig:real"), Some(1));
        assert_eq!(index.entries()[0].caption, "Real");
    }

    #[test]
    fn quoted_captioned_images_are_figures_but_quoted_code_is_not() {
        let body = "> ![Quoted {#fig:quoted}](a.png)\n\n> ```\n> ![Code](b.png)\n> ```\n\n![After](c.png)\n";
        let index = FigureIndex::scan(body);
        assert_eq!(index.count(), 2, "quoted figures count, quoted code does not");
        assert_eq!(index.number("fig:quoted"), Some(1));
        assert_eq!(index.entries()[0].caption, "Quoted");
        assert_eq!(index.entries()[1].caption, "After");
    }

    #[test]
    fn references_are_numbered_outside_fenced_code_and_unknown_ones_stay() {
        let body = "![First {#fig:one}](a.png)\n\nSee [[#fig:one]] and [[#fig:missing]].\n\n```\n[[#fig:one]]\n```\n";
        let index = FigureIndex::scan(body);
        let captions = index.replace_references_with(body, &|entry| entry.caption.clone());
        assert!(captions.contains("See First and [[#fig:missing]]."));
        let text = index.replace_references_with(body, &|entry| format!("Figure {}", entry.number));
        assert!(text.contains("See Figure 1 and [[#fig:missing]]."));
        assert!(text.contains("```\n[[#fig:one]]\n```"), "code is untouched");
    }

    #[test]
    fn references_inside_inline_code_stay_literal() {
        let body = "![First {#fig:one}](a.png)\n\nSee [[#fig:one]], `[[#fig:one]]` and ``[[#fig:one]]``.\n";
        let index = FigureIndex::scan(body);
        let text = index.replace_references_with(body, &|entry| entry.caption.clone());
        assert!(text.contains("See First, `[[#fig:one]]` and ``[[#fig:one]]``."), "{text}");
    }

    #[test]
    fn the_first_of_two_labels_wins() {
        let body = "![A {#fig:same}](a.png)\n\n![B {#fig:same}](b.png)\n";
        let index = FigureIndex::scan(body);
        assert_eq!(index.number("fig:same"), Some(1));
    }

    #[test]
    fn numbers_ignore_images_inside_fences() {
        let body = "```\n![Code {#fig:code}](a.png)\n```\n\n![Real {#fig:real}](b.png)\n";
        let index = FigureIndex::scan(body);
        assert_eq!(index.count(), 1);
        assert_eq!(index.number("fig:real"), Some(1));
        assert_eq!(index.number("fig:code"), None);
    }

    #[test]
    fn entries_keep_number_caption_and_anchor_in_order() {
        let body = "![First {#fig:one}](a.png)\n\n![Second](b.png)\n";
        let index = FigureIndex::scan(body);
        let entries = index.entries();
        assert_eq!(entries.len(), 2);
        assert_eq!((entries[0].number, entries[0].caption.as_str()), (1, "First"));
        assert_eq!(entries[0].anchor().as_deref(), Some("fig-one"));
        assert_eq!(entries[0].offset, 0);
        assert_eq!(entries[1].number, 2);
        assert_eq!(entries[1].offset, body.find("![Second").unwrap());
        assert_eq!(entries[1].anchor(), None, "an unlabeled figure has no anchor");
    }
}

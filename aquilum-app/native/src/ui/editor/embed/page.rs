use std::ops::Range;

use masonry::core::BrushIndex;
use masonry::kurbo::Point;
use masonry::parley::Layout;

use super::super::markdown::{ACCENT, MUTED};
use super::super::resolve::Page;
use super::panel::PAD;
use super::{Drawing, Font, Item, Spec, link_hits};
use crate::ui::tokens::size;

struct Line {
    text: String,
    links: Vec<(Range<usize>, String)>,
    heading: bool,
}

/// Extracts readable inline text and clickable wiki/internal links from one
/// Markdown line of an embedded note.
fn inline_markup(raw: &str) -> (String, Vec<(Range<usize>, String)>) {
    let mut out = String::new();
    let mut links = Vec::new();
    let bytes = raw.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        if raw[i..].starts_with("[[") {
            if let Some(close) = raw[i + 2..].find("]]") {
                let end = i + 2 + close;
                let inner = &raw[i + 2..end];
                let (target, label) = inner.split_once('|').map_or((inner, inner), |(t, l)| (t, l));
                let target = target.trim();
                let label = label.trim();
                if !target.is_empty() {
                    let shown = if label.is_empty() { target } else { label };
                    let start = out.len();
                    out.push_str(shown);
                    if !shown.is_empty() {
                        links.push((start..out.len(), target.to_owned()));
                    }
                    i = end + 2;
                    continue;
                }
            }
        }
        if raw[i..].starts_with('[') && !raw[i..].starts_with("[[") {
            if let Some(mid) = raw[i + 1..].find("](") {
                let label_end = i + 1 + mid;
                if let Some(close) = raw[label_end + 2..].find(')') {
                    let dest = raw[label_end + 2..label_end + 2 + close].trim();
                    let label = raw[i + 1..label_end].trim();
                    let start = out.len();
                    out.push_str(if label.is_empty() { dest } else { label });
                    if !dest.is_empty() && !dest.starts_with('#') && !dest.contains("://") {
                        links.push((start..out.len(), dest.to_owned()));
                    }
                    i = label_end + 2 + close + 1;
                    continue;
                }
            }
        }
        if raw[i..].starts_with("**") {
            i += 2;
            continue;
        }
        if bytes[i] == b'`' {
            i += 1;
            continue;
        }
        let ch = raw[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    (out, links)
}

fn parse_line(raw: &str) -> Option<Line> {
    let line = raw.trim();
    if line.is_empty() || line == "---" || line.starts_with("```") {
        return None;
    }
    if let Some(rest) = line.strip_prefix('#') {
        let rest = rest.trim_start_matches('#');
        if rest.chars().next().is_some_and(char::is_whitespace) {
            let (text, links) = inline_markup(rest.trim());
            return (!text.is_empty()).then_some(Line { text, links, heading: true });
        }
    }
    let (prefix, body) = if let Some(rest) = line.strip_prefix("> ") {
        ("▎ ", rest)
    } else if let Some(rest) = line.strip_prefix("- [ ] ").or_else(|| line.strip_prefix("* [ ] ")) {
        ("☐ ", rest)
    } else if let Some(rest) = line.strip_prefix("- [x] ").or_else(|| line.strip_prefix("- [X] ")).or_else(|| line.strip_prefix("* [x] ")) {
        ("☑ ", rest)
    } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")).or_else(|| line.strip_prefix("+ ")) {
        ("• ", rest)
    } else {
        ("", line)
    };
    let (text, mut links) = inline_markup(body);
    if text.is_empty() {
        return None;
    }
    for (range, _) in &mut links {
        *range = range.start + prefix.len()..range.end + prefix.len();
    }
    Some(Line {
        text: format!("{prefix}{text}"),
        links,
        heading: false,
    })
}

fn lines(excerpt: &str) -> Vec<Line> {
    excerpt.lines().filter_map(parse_line).collect()
}

/// Embedded page card for `![[note]]`: a clickable title followed by a short
/// rendered excerpt. Lists, headings and links inside the excerpt stay readable
/// and internal links are clickable navigation targets.
pub fn page(target: &str, page: &Page, available: f64, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Drawing {
    let inner = (available - PAD * 2.0).max(1.0);
    let title = make(&Spec { bold: true, wrap: Some(inner), ..Spec::plain(&page.title, Font::Editor, ACCENT) });
    let mut items = Vec::new();
    let mut hits = Vec::new();
    let title_h = f64::from(title.height());
    let title_text_h = title.lines().map(|line| line.text_range().end).max().unwrap_or(0).min(page.title.len());
    hits.extend(link_hits(&title, Point::new(PAD, PAD), &[(0..title_text_h, target.to_owned())]));
    items.push(Item::Text(Point::new(PAD, PAD), title, page.title.clone()));
    let mut y = PAD + title_h;
    let body = lines(&page.excerpt);
    let has_body = !body.is_empty();
    if has_body {
        y += size::SPACE_6;
    }
    for line in body {
        let ranges: Vec<Range<usize>> = line.links.iter().map(|(range, _)| range.clone()).collect();
        let layout = make(&Spec {
            wrap: Some(inner),
            bold: line.heading,
            underline: true,
            links: &ranges,
            ..Spec::plain(&line.text, Font::Editor, if line.heading { ACCENT } else { MUTED })
        });
        let h = f64::from(layout.height());
        let at = Point::new(PAD, y);
        hits.extend(link_hits(&layout, at, &line.links));
        items.push(Item::Text(at, layout, line.text));
        y += h + size::SPACE_2;
    }
    let height = y + PAD - if has_body { size::SPACE_2 } else { 0.0 };
    Drawing { hits, ..Drawing::card(available, height, items) }
}

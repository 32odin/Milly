//! Lightweight rendered-document preview for the focus-mode minimap.
//!
//! The preview keeps only block geometry and semantic kinds; Markdown syntax,
//! raw text and theme colours stay out of the cached model.

pub(super) const PREVIEW_WIDTH: f64 = 56.0;
const LINE_HEIGHT: f64 = 3.1;
const LINE_THICKNESS: f64 = 1.25;
const GAP: f64 = 3.8;
const INDENT: f64 = 4.0;
const MAX_BLOCKS: usize = 1600;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Heading(u8),
    Line,
    Bullet,
    Task(bool),
    Quote,
    Callout,
    Code,
    Table(u8),
    Image,
    Rule,
    Math,
    Diagram,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Block {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub kind: Kind,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct Preview {
    pub width: f64,
    pub height: f64,
    pub blocks: Vec<Block>,
}

impl Preview {
    pub fn build(source: &str) -> Self {
        let normalized = source.replace("\r\n", "\n").replace('\r', "\n");
        let lines: Vec<&str> = normalized.split('\n').collect();
        let mut builder = Builder::default();
        builder.parse(&lines);
        builder.finish()
    }
}

#[derive(Default)]
struct Builder {
    blocks: Vec<Block>,
    y: f64,
}

impl Builder {
    fn push(&mut self, x: f64, w: f64, h: f64, kind: Kind) {
        if self.blocks.len() >= MAX_BLOCKS {
            return;
        }
        let w = w.clamp(1.0, PREVIEW_WIDTH - x);
        self.blocks.push(Block { x, y: self.y, w, h, kind });
        self.y += h;
    }

    fn gap(&mut self, height: f64) {
        self.y += height;
    }

    fn parse(&mut self, lines: &[&str]) {
        let mut i = 0;
        if lines.first().is_some_and(|line| line.trim() == "---") {
            if let Some(end) = lines.iter().enumerate().skip(1).find_map(|(index, line)| (line.trim() == "---").then_some(index)) {
                i = end + 1;
            }
        }
        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();
            if trimmed.is_empty() {
                self.gap(GAP);
                i += 1;
                continue;
            }
            if let Some(lang) = fence_open(trimmed) {
                let start = i + 1;
                let mut end = start;
                while end < lines.len() && !fence_close(lines[end].trim()) {
                    end += 1;
                }
                let count = end.saturating_sub(start).max(1);
                let kind = match lang.to_ascii_lowercase().as_str() {
                    "math" => Kind::Math,
                    "mermaid" | "mmd" => Kind::Diagram,
                    _ => Kind::Code,
                };
                let x = 1.0;
                let w = PREVIEW_WIDTH - 2.0;
                let h = if matches!(kind, Kind::Math | Kind::Diagram) { 14.0 } else { (count as f64 * 2.2 + 4.0).min(32.0) };
                self.push(x, w, h, kind);
                self.gap(GAP);
                i = (end + 1).min(lines.len());
                continue;
            }
            if trimmed == "$$" || trimmed == "\\[" {
                let close = if trimmed == "$$" { "$$" } else { "\\]" };
                let mut end = i + 1;
                while end < lines.len() && lines[end].trim() != close {
                    end += 1;
                }
                self.push(4.0, PREVIEW_WIDTH - 8.0, 12.0, Kind::Math);
                self.gap(GAP);
                i = (end + 1).min(lines.len());
                continue;
            }
            if is_rule(trimmed) {
                self.push(0.0, PREVIEW_WIDTH, 0.8, Kind::Rule);
                self.gap(GAP);
                i += 1;
                continue;
            }
            if let Some((level, title)) = heading(trimmed) {
                let h = match level {
                    1 => 4.4,
                    2 => 3.8,
                    3 => 3.2,
                    _ => 2.8,
                };
                let width = text_width(&visible(title), 0.62, PREVIEW_WIDTH);
                self.push(0.0, width, h, Kind::Heading(level));
                self.gap(GAP);
                i += 1;
                continue;
            }
            if trimmed.starts_with('>') {
                let mut end = i;
                while end < lines.len() && lines[end].trim_start().starts_with('>') {
                    end += 1;
                }
                let count = end - i;
                let callout = is_callout(trimmed);
                let kind = if callout { Kind::Callout } else { Kind::Quote };
                let h = (count as f64 * 2.5 + 2.0).min(24.0);
                self.push(1.0, PREVIEW_WIDTH - 4.0, h, kind);
                self.gap(GAP);
                i = end;
                continue;
            }
            if is_table_row(trimmed) && lines.get(i + 1).is_some_and(|next| is_table_separator(next.trim())) {
                let mut end = i + 2;
                while end < lines.len() && is_table_row(lines[end].trim()) {
                    end += 1;
                }
                let rows = end - i;
                let cols = table_cols(trimmed).clamp(1, 8) as u8;
                let h = (rows as f64 * 3.8).min(40.0);
                self.push(0.0, PREVIEW_WIDTH, h, Kind::Table(cols));
                self.gap(GAP);
                i = end;
                continue;
            }
            if let Some((indent, kind, content)) = list_item(trimmed) {
                let x = indent + 1.0;
                let width = text_width(&visible(content), 0.62, PREVIEW_WIDTH - x - 5.0);
                let h = match kind {
                    Kind::Task(_) => 2.5,
                    _ => LINE_THICKNESS.max(2.2),
                };
                self.push(x, width + 4.0, h, kind);
                self.gap(GAP * 0.75);
                i += 1;
                continue;
            }
            if let Some((x, w, h)) = image_block(trimmed) {
                self.push(x, w, h, Kind::Image);
                self.gap(GAP);
                i += 1;
                continue;
            }
            // Paragraph: fill visual lines up to the minimap width.
            let (x, text) = paragraph_line(trimmed);
            let mut end = i + 1;
            while end < lines.len() && !lines[end].trim().is_empty() && !starts_block(lines[end].trim()) {
                end += 1;
            }
            let paragraph = lines[i..end].iter().map(|line| line.trim()).collect::<Vec<_>>().join(" ");
            let visible = visible(&paragraph);
            let chars = visible.chars().count().max(1);
            let per_line = 34usize;
            let lines = chars.div_ceil(per_line).max(1);
            for line_index in 0..lines.min(12) {
                let remaining = chars.saturating_sub(line_index * per_line).min(per_line);
                let width = text_width(&"x".repeat(remaining), 0.62, PREVIEW_WIDTH - x).max(8.0);
                self.push(x, width, LINE_THICKNESS, Kind::Line);
                if line_index + 1 < lines {
                    self.y += LINE_HEIGHT - LINE_THICKNESS;
                }
            }
            let _ = text;
            self.gap(GAP);
            i = end;
        }
    }

    fn finish(mut self) -> Preview {
        self.blocks.retain(|block| block.w > 0.0 && block.h > 0.0);
        let height = self.y.max(1.0);
        Preview { width: PREVIEW_WIDTH, height, blocks: self.blocks }
    }
}

fn fence_open(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("```").or_else(|| line.strip_prefix("~~~"))?;
    if rest.contains('`') || rest.contains('~') {
        return None;
    }
    Some(rest.trim())
}

fn fence_close(line: &str) -> bool {
    line.starts_with("```") || line.starts_with("~~~")
}

fn is_rule(line: &str) -> bool {
    let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();
    compact.len() >= 3 && (compact.chars().all(|c| c == '-') || compact.chars().all(|c| c == '*') || compact.chars().all(|c| c == '_'))
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let hashes = line.chars().take_while(|&c| c == '#').count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest = line[hashes..].strip_prefix(' ')?;
    Some((hashes as u8, rest.trim().trim_end_matches('#').trim()))
}

fn is_callout(line: &str) -> bool {
    line.trim_start_matches('>').trim_start().starts_with("[!")
}

fn is_table_row(line: &str) -> bool {
    line.starts_with('|') && line.matches('|').count() >= 2
}

fn is_table_separator(line: &str) -> bool {
    is_table_row(line)
        && line
            .trim_matches('|')
            .split('|')
            .all(|cell| {
                let cell = cell.trim();
                !cell.is_empty() && cell.chars().all(|c| matches!(c, '-' | ':'))
            })
}

fn table_cols(line: &str) -> usize {
    line.trim_matches('|').matches('|').count() + 1
}

fn list_item(line: &str) -> Option<(f64, Kind, &str)> {
    let spaces = line.chars().take_while(|c| *c == ' ' || *c == '\t').count();
    let rest = &line[spaces..];
    let (kind, content) = if let Some(rest) = rest.strip_prefix("- ").or_else(|| rest.strip_prefix("* ")).or_else(|| rest.strip_prefix("+ ")) {
        let rest = rest.trim_start();
        if let Some(done) = task(rest) {
            (Kind::Task(done), rest)
        } else {
            (Kind::Bullet, rest)
        }
    } else {
        let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
        if digits > 0 && digits <= 4 {
            let tail = &rest[digits..];
            let tail = tail.strip_prefix('.').or_else(|| tail.strip_prefix(')'))?;
            let tail = tail.strip_prefix(' ')?;
            if let Some(done) = task(tail.trim_start()) {
                (Kind::Task(done), tail.trim_start())
            } else {
                (Kind::Bullet, tail.trim_start())
            }
        } else {
            return None;
        }
    };
    Some((spaces as f64 * INDENT / 2.0, kind, content))
}

fn task(rest: &str) -> Option<bool> {
    let rest = rest.strip_prefix('[')?;
    let (mark, rest) = rest.split_once(']')?;
    rest.starts_with(' ').then_some(())?;
    match mark {
        " " => Some(false),
        "x" | "X" => Some(true),
        _ => None,
    }
}

fn image_block(line: &str) -> Option<(f64, f64, f64)> {
    if !(line.starts_with("![") || line.starts_with("![[") || line.starts_with("![")) {
        return None;
    }
    let inner = line.trim_start_matches('!').trim_start_matches('[').trim_end_matches(')').trim_end_matches(']');
    let params = inner.split('|').skip(1).map(str::trim).collect::<Vec<_>>();
    let mut width = 34.0;
    let mut height = 14.0;
    let mut align = 0u8;
    for param in params {
        let lower = param.to_ascii_lowercase();
        match lower.as_str() {
            "left" => align = 0,
            "center" => align = 1,
            "right" => align = 2,
            _ => {
                if let Ok(value) = lower.trim_end_matches("px").parse::<f64>() {
                    width = (value / 12.0).clamp(12.0, PREVIEW_WIDTH - 2.0);
                    height = (width * 0.56).clamp(8.0, 28.0);
                }
            }
        }
    }
    let x = match align {
        1 => (PREVIEW_WIDTH - width) / 2.0,
        2 => PREVIEW_WIDTH - width,
        _ => 0.0,
    };
    Some((x.max(0.0), width.min(PREVIEW_WIDTH), height))
}

fn paragraph_line(trimmed: &str) -> (f64, &str) {
    if let Some(rest) = trimmed.strip_prefix('[')
        && let Some((_, body)) = rest.split_once("]: ")
    {
        return (0.0, body);
    }
    (0.0, trimmed)
}

fn starts_block(trimmed: &str) -> bool {
    fence_open(trimmed).is_some()
        || heading(trimmed).is_some()
        || is_rule(trimmed)
        || trimmed == "$$"
        || trimmed.starts_with('>')
        || trimmed.starts_with("![")
        || list_item(trimmed).is_some()
        || (is_table_row(trimmed))
}

fn visible(text: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        match chars[i] {
            '!' if chars.get(i + 1) == Some(&'[') => {
                if let Some(end) = find_char(&chars, i + 2, ']') {
                    i = end + 1;
                    if chars.get(i) == Some(&'(') {
                        if let Some(end) = find_char(&chars, i + 1, ')') {
                            i = end + 1;
                        }
                    }
                    continue;
                }
                i += 1;
            }
            '[' if chars.get(i + 1) == Some(&'[') => {
                if let Some(end) = find_pair(&chars, i + 2, ']') {
                    let inside: String = chars[i + 2..end].iter().collect();
                    let label = inside.split('|').next_back().unwrap_or(&inside);
                    out.push_str(label);
                    i = end + 2;
                    continue;
                }
                i += 1;
            }
            '[' => {
                if let Some(end) = find_char(&chars, i + 1, ']') {
                    if chars.get(end + 1) == Some(&'(') {
                        if let Some(close) = find_char(&chars, end + 2, ')') {
                            out.extend(&chars[i + 1..end]);
                            i = close + 1;
                            continue;
                        }
                    }
                }
                i += 1;
            }
            '*' | '_' | '`' | '~' | '=' => i += 1,
            c if c == '#' || c == '|' => i += 1,
            c => {
                out.push(c);
                i += 1;
            }
        }
    }
    out
}

fn find_char(chars: &[char], from: usize, target: char) -> Option<usize> {
    (from..chars.len()).find(|&i| chars[i] == target)
}

fn find_pair(chars: &[char], from: usize, target: char) -> Option<usize> {
    (from..chars.len().saturating_sub(1)).find(|&i| chars[i] == target && chars[i + 1] == target)
}

fn text_width(text: &str, char_width: f64, max: f64) -> f64 {
    (text.chars().count() as f64 * char_width).clamp(4.0, max.max(1.0))
}

#[cfg(test)]
mod tests {
    use super::{Kind, Preview};

    #[test]
    fn markdown_becomes_rendered_blocks_instead_of_raw_lines() {
        let preview = Preview::build("# Heading\n\n- item one\n- item two\n\n```rust\nfn main() {}\n```\n\n| a | b |\n| --- | --- |\n| 1 | 2 |\n\n![alt](image.png)\n");
        assert!(preview.blocks.iter().any(|block| matches!(block.kind, Kind::Heading(1))));
        assert_eq!(preview.blocks.iter().filter(|block| matches!(block.kind, Kind::Bullet)).count(), 2);
        assert!(preview.blocks.iter().any(|block| matches!(block.kind, Kind::Code)));
        assert!(preview.blocks.iter().any(|block| matches!(block.kind, Kind::Table(2))));
        assert!(preview.blocks.iter().any(|block| matches!(block.kind, Kind::Image)));
        assert!(preview.blocks.iter().all(|block| block.h > 0.0 && block.w > 0.0));
    }

    #[test]
    fn frontmatter_is_skipped_and_callouts_stay_one_tinted_block() {
        let preview = Preview::build("---\ntags: [a]\n---\n> [!note] Title\n> body text\n");
        assert_eq!(preview.blocks.len(), 1);
        assert_eq!(preview.blocks[0].kind, Kind::Callout);
    }

    #[test]
    fn short_headings_do_not_span_the_whole_minimap_width() {
        let preview = Preview::build("# Hi\n");
        assert!(preview.blocks[0].w < preview.width * 0.5, "{:?}", preview.blocks);
    }
}

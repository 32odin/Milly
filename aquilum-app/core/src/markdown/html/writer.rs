use super::blocks::Container;
use crate::markdown::escape;

pub const BOLD: u8 = 1;
pub const ITALIC: u8 = 2;
pub const STRIKE: u8 = 4;
pub const CODE: u8 = 8;

const MARKERS: [(u8, &str); 4] = [(BOLD, "**"), (ITALIC, "*"), (STRIKE, "~~"), (CODE, "`")];

struct Link {
    url: String,
    at: Option<usize>,
}

#[derive(Default)]
pub struct Writer {
    pub(super) out: String,
    pub(super) containers: Vec<Container>,
    pub(super) lead: String,
    pub(super) blank: bool,
    pub(super) rich: bool,
    open: Vec<u8>,
    wanted: u8,
    link: Option<Link>,
    space: bool,
    line: bool,
}

fn marker(flag: u8) -> &'static str {
    MARKERS.iter().find(|(mark, _)| *mark == flag).map_or("", |(_, text)| text)
}

fn invisible(c: char) -> bool {
    matches!(c, '\u{200b}' | '\u{200e}' | '\u{200f}' | '\u{2060}' | '\u{feff}' | '\u{202a}'..='\u{202e}')
}

impl Writer {
    pub fn marks(&mut self, marks: u8) {
        self.wanted = marks;
    }

    pub(super) fn begin(&mut self) {
        if self.line {
            return;
        }
        if self.blank && !self.out.is_empty() {
            let quotes = self.containers.iter().filter(|c| matches!(c, Container::Quote)).count();
            self.out.push_str("> ".repeat(quotes).trim_end());
            self.out.push('\n');
        }
        self.blank = false;
        for container in &mut self.containers {
            match container {
                Container::Quote => self.out.push_str("> "),
                Container::List { marker, .. } => match marker.take() {
                    Some(marker) => self.out.push_str(&marker),
                    None => self.out.push('\t'),
                },
            }
        }
        self.out.push_str(&std::mem::take(&mut self.lead));
        self.line = true;
    }

    fn close_all(&mut self) {
        for flag in self.open.drain(..).rev() {
            self.out.push_str(marker(flag));
        }
    }

    pub fn end_line(&mut self) {
        self.close_all();
        self.space = false;
        self.lead.clear();
        if self.line {
            self.out.push('\n');
            self.line = false;
        }
    }

    pub fn block(&mut self) {
        self.end_line();
        if !self.containers.iter().any(|c| matches!(c, Container::List { .. })) {
            self.blank = true;
        }
    }

    pub fn newline(&mut self) {
        if self.line {
            self.end_line();
        } else {
            self.blank = true;
        }
    }

    pub fn text(&mut self, text: &str) {
        let text: String = text.chars().filter(|&c| !invisible(c)).collect();
        if text.starts_with(char::is_whitespace) {
            self.space = true;
        }
        let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
        if !words.is_empty() {
            self.write(&words);
            self.space = text.ends_with(char::is_whitespace);
        }
    }

    fn write(&mut self, words: &str) {
        let fresh = !self.line;
        let heading = !self.lead.is_empty();
        self.begin();
        let space = std::mem::take(&mut self.space) && !fresh;
        let keep = self.open.iter().position(|flag| self.wanted & flag == 0).unwrap_or(self.open.len());
        for flag in self.open.drain(keep..).rev() {
            self.out.push_str(marker(flag));
        }
        if space {
            self.out.push(' ');
        }
        if let Some(link) = self.link.as_mut().filter(|link| link.at.is_none()) {
            link.at = Some(self.out.len());
            self.out.push('[');
        }
        for (flag, text) in MARKERS {
            if self.wanted & flag != 0 && !self.open.contains(&flag) {
                self.out.push_str(text);
                self.open.push(flag);
                self.rich = true;
            }
        }
        if self.wanted & CODE != 0 {
            self.out.push_str(words);
        } else {
            let line_start = fresh && !heading && self.wanted == 0 && self.link.is_none();
            let escaped = escape::prose(words, self.out.chars().next_back(), line_start);
            self.out.push_str(&escaped);
        }
    }

    pub fn image(&mut self, alt: &str, src: &str) {
        let src = src.trim();
        if src.is_empty() {
            return;
        }
        self.close_all();
        self.begin();
        let alt = alt.trim().replace(['[', ']'], "");
        let src = if src.chars().any(char::is_whitespace) {
            format!("<{}>", src.replace('>', "%3E"))
        } else {
            src.replace('(', "%28").replace(')', "%29")
        };
        self.out.push_str(&format!("![{alt}]({src})"));
        self.rich = true;
    }

    pub fn finish_cell(mut self) -> String {
        self.unlink();
        self.close_all();
        self.end_line();
        self.out.trim().to_owned()
    }

    pub fn table(&mut self, rows: &[(bool, Vec<String>)]) {
        if rows.is_empty() {
            return;
        }
        self.block();
        let width = rows.iter().map(|(_, row)| row.len()).max().unwrap_or(1).max(1);
        let clean = |cell: &str| {
            cell.lines()
                .map(str::trim)
                .filter(|line| !line.is_empty())
                .collect::<Vec<_>>()
                .join(" ")
                .replace('|', "\\|")
        };
        let line = |row: &[String]| {
            let mut text = String::from("|");
            for index in 0..width {
                let cell = row.get(index).map(|cell| clean(cell)).unwrap_or_default();
                if cell.is_empty() {
                    text.push_str(" |");
                } else {
                    text.push_str(&format!(" {cell} |"));
                }
            }
            text
        };
        let separator = {
            let mut text = String::from("|");
            for _ in 0..width {
                text.push_str(" --- |");
            }
            text
        };
        let header = rows.iter().position(|(header, _)| *header).unwrap_or(0);
        let mut ordered: Vec<&Vec<String>> = Vec::with_capacity(rows.len());
        ordered.push(&rows[header].1);
        for (index, (_, row)) in rows.iter().enumerate() {
            if index != header {
                ordered.push(row);
            }
        }
        for (index, row) in ordered.into_iter().enumerate() {
            self.begin();
            self.out.push_str(&line(row));
            self.end_line();
            if index == 0 {
                self.begin();
                self.out.push_str(&separator);
                self.end_line();
            }
        }
        self.block();
        self.rich = true;
    }

    pub fn checkbox(&mut self, checked: bool) {
        self.begin();
        self.out.push_str(if checked { "[x]" } else { "[ ]" });
        self.space = true;
        self.rich = true;
    }

    pub fn link(&mut self, url: String) {
        self.close_all();
        self.link = Some(Link { url, at: None });
    }

    pub fn unlink(&mut self) {
        let Some(Link { url, at: Some(at) }) = self.link.take() else { return };
        self.close_all();
        if self.out[at + 1..] == url {
            self.out.truncate(at);
            self.out.push_str(&url);
        } else {
            self.out.push_str(&format!("]({})", url.replace(' ', "%20").replace('(', "%28").replace(')', "%29")));
        }
        self.rich = true;
    }

    pub fn finish(mut self) -> Option<String> {
        self.unlink();
        self.end_line();
        let text = self.out.trim_end().to_owned();
        (self.rich && !text.is_empty()).then_some(text)
    }
}

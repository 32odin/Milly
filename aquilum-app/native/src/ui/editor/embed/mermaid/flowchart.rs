//! Normalizes flowchart statements before handing them to the bundled parser.
//!
//! The vendored parser stops after the first edge when a chain continues past a
//! labelled edge (`A -->|one| B --> C`), misreads chained dotted links, and
//! sometimes swallows the rest of a node declaration into its label. Splitting
//! every chain into standalone statements keeps node declarations, labels,
//! classes, `&` groups and comments intact while producing the same graph.

use std::borrow::Cow;

pub(super) fn normalize(source: &str) -> Cow<'_, str> {
    if !is_flowchart(source) {
        return Cow::Borrowed(source);
    }
    let mut out = String::with_capacity(source.len() + 16);
    let mut changed = false;
    for (i, line) in source.lines().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        match rewrite_line(line) {
            Some(rewritten) => {
                changed = true;
                out.push_str(&rewritten);
            }
            None => out.push_str(line),
        }
    }
    if changed { Cow::Owned(out) } else { Cow::Borrowed(source) }
}

fn is_flowchart(source: &str) -> bool {
    let mut front = false;
    for line in source.lines() {
        let trimmed = line.trim();
        if trimmed == "---" {
            front = !front;
            continue;
        }
        if front || trimmed.is_empty() || trimmed.starts_with("%%") {
            continue;
        }
        let head = trimmed
            .split(|c: char| c.is_whitespace() || c == ';' || c == ':')
            .next()
            .unwrap_or_default()
            .to_lowercase();
        return matches!(head.as_str(), "flowchart" | "flowchart-elk" | "graph");
    }
    false
}

fn char_at(text: &str, at: usize) -> Option<char> {
    text.get(at..)?.chars().next()
}

fn skip_spaces(text: &str, mut at: usize) -> usize {
    while let Some(c) = char_at(text, at) {
        if !c.is_whitespace() {
            break;
        }
        at += c.len_utf8();
    }
    at
}

fn run(text: &str, mut at: usize, c: char) -> usize {
    while char_at(text, at) == Some(c) {
        at += c.len_utf8();
    }
    at
}

fn is_end(c: char) -> bool {
    matches!(c, '>' | 'o' | 'x')
}

fn bump_end(text: &str, at: usize) -> usize {
    at + usize::from(char_at(text, at).is_some_and(is_end))
}

#[derive(Default)]
struct Quote {
    active: bool,
    escaped: bool,
}

impl Quote {
    /// Consumes the next character when it belongs to a quoted label; returns
    /// false at the first character outside quotes.
    fn take(&mut self, text: &str, at: &mut usize) -> bool {
        let Some(c) = char_at(text, *at) else { return false };
        if self.active {
            if self.escaped {
                self.escaped = false;
            } else if c == '\\' {
                self.escaped = true;
            } else if c == '"' {
                self.active = false;
            }
            *at += c.len_utf8();
            return true;
        }
        if c == '"' {
            self.active = true;
            *at += c.len_utf8();
            return true;
        }
        false
    }
}

fn rewrite_line(line: &str) -> Option<String> {
    let indent_len = line.len() - line.trim_start().len();
    let indent = &line[..indent_len];
    let text = &line[indent_len..];
    if text.is_empty() || text.starts_with("%%") || text == "---" {
        return None;
    }
    let mut segments: Vec<String> = Vec::new();
    let mut changed = false;
    let mut saw_statement = false;
    let mut at = 0;
    while at < text.len() {
        at = skip_spaces(text, at);
        if at >= text.len() {
            break;
        }
        if text[at..].starts_with("%%") {
            let comment = text[at..].trim_end();
            if let Some(last) = segments.last_mut() {
                last.push(' ');
                last.push_str(comment);
            } else {
                segments.push(comment.to_owned());
            }
            break;
        }
        if text.as_bytes()[at] == b';' {
            changed = true;
            at += 1;
            continue;
        }
        let (parts, split, next) = statement(text, at)?;
        saw_statement |= !parts.is_empty();
        changed |= split;
        segments.extend(parts);
        if next <= at {
            return None;
        }
        match char_at(text, next) {
            None => break,
            Some(';') => {
                changed = true;
                at = next + 1;
            }
            Some('%') if text[next..].starts_with("%%") => at = next,
            Some(_) => return None,
        }
    }
    if !saw_statement || (!changed && segments.len() <= 1) {
        return None;
    }
    let mut out = String::with_capacity(line.len() + indent.len() * segments.len());
    for (i, segment) in segments.iter().enumerate() {
        if i > 0 {
            out.push('\n');
        }
        out.push_str(indent);
        out.push_str(segment);
    }
    Some(out)
}

/// Parses one top-level statement and returns its output lines, whether a
/// chain or statement boundary changed it, and where the statement ended.
fn statement(text: &str, start: usize) -> Option<(Vec<String>, bool, usize)> {
    let src_end = group_end(text, start);
    let src = text[start..src_end].trim();
    if src.is_empty() {
        return Some((Vec::new(), false, src_end));
    }
    if edge_at(text, src_end).is_none() {
        return Some((vec![src.to_owned()], false, src_end));
    }
    let mut chain: Vec<(String, String)> = Vec::new();
    let mut at = src_end;
    while let Some(edge_end) = edge_at(text, at) {
        let edge = text[at..edge_end].trim().to_owned();
        let dst_start = skip_spaces(text, edge_end);
        let dst_end = group_end(text, dst_start);
        let dst = text[dst_start..dst_end].trim().to_owned();
        if dst.is_empty() {
            return None;
        }
        chain.push((edge, dst));
        at = dst_end;
        match char_at(text, at) {
            None => break,
            Some(';') => break,
            Some('%') if text[at..].starts_with("%%") => break,
            Some(_) if edge_at(text, at).is_some() => {}
            Some(_) => return None,
        }
    }
    if chain.is_empty() {
        return Some((vec![src.to_owned()], false, at));
    }
    if chain.len() == 1 {
        return Some((vec![text[start..at].trim().to_owned()], false, at));
    }
    let mut parts = Vec::with_capacity(chain.len());
    parts.push(format!("{src} {} {}", chain[0].0, chain[0].1));
    for i in 1..chain.len() {
        let from = &chain[i - 1].1;
        parts.push(format!("{from} {} {}", chain[i].0, chain[i].1));
    }
    Some((parts, true, at))
}

/// Finds the end of one node group, ignoring brackets, quotes, edge labels and
/// `&` groups. Stops at a top-level edge, semicolon, comment or line end.
fn group_end(text: &str, start: usize) -> usize {
    let mut at = start;
    let mut depth = 0usize;
    let mut quote = Quote::default();
    while let Some(c) = char_at(text, at) {
        if quote.take(text, &mut at) {
            continue;
        }
        match c {
            '[' | '(' | '{' => {
                depth += 1;
                at += c.len_utf8();
                continue;
            }
            ']' | ')' | '}' => {
                depth = depth.saturating_sub(1);
                at += c.len_utf8();
                continue;
            }
            _ => {}
        }
        if depth == 0 && (c == ';' || text[at..].starts_with("%%") || edge_at(text, at).is_some()) {
            return at;
        }
        at += c.len_utf8();
    }
    text.len()
}

fn edge_at(text: &str, at: usize) -> Option<usize> {
    match char_at(text, at)? {
        '<' => {
            let (end, _) = link_at(text, at + 1, false)?;
            Some(with_pipe(text, end))
        }
        'o' | 'x' => {
            let boundary = at == 0 || text[..at].chars().next_back().is_some_and(char::is_whitespace);
            if !boundary || !text[at + 1..].starts_with("--") {
                return None;
            }
            let (end, _) = link_at(text, at + 1, false)?;
            Some(with_pipe(text, end))
        }
        '-' | '=' | '~' => {
            let (end, _) = link_at(text, at, true)?;
            Some(with_pipe(text, end))
        }
        _ => None,
    }
}

/// Matches a link token starting at `at`. Returns its end and whether it was
/// the inline-text form (`-- label -->`), which already includes the label.
fn link_at(text: &str, at: usize, text_forms: bool) -> Option<(usize, bool)> {
    let rest = &text[at..];
    if rest.starts_with("~~~") {
        return Some((run(text, at, '~'), false));
    }
    if rest.starts_with("--") {
        let end = run(text, at, '-');
        let tail = char_at(text, end);
        if end - at >= 3 || tail.is_some_and(is_end) {
            return Some((bump_end(text, end), false));
        }
        if !text_forms {
            return None;
        }
        return text_close(text, end, Kind::Solid).map(|close| (close, true));
    }
    if rest.starts_with("-.") {
        let end = run(text, at + 1, '.');
        if char_at(text, end) == Some('-') {
            return Some((bump_end(text, run(text, end, '-')), false));
        }
        if !text_forms {
            return None;
        }
        return text_close(text, end, Kind::Dotted).map(|close| (close, true));
    }
    if rest.starts_with("==") {
        let end = run(text, at, '=');
        let arrow = char_at(text, end) == Some('>');
        if end - at >= 3 || arrow {
            return Some((end + usize::from(arrow), false));
        }
        if !text_forms {
            return None;
        }
        return text_close(text, end, Kind::Thick).map(|close| (close, true));
    }
    None
}

fn rest_from(text: &str, at: usize) -> Option<&str> {
    text.get(at..)
}

#[derive(Clone, Copy)]
enum Kind {
    Solid,
    Dotted,
    Thick,
}

fn close_at(text: &str, at: usize, kind: Kind) -> Option<usize> {
    let rest = rest_from(text, at)?;
    match kind {
        Kind::Solid if rest.starts_with("--") => {
            let end = run(text, at, '-');
            (end - at >= 3 || char_at(text, end).is_some_and(is_end)).then(|| bump_end(text, end))
        }
        Kind::Dotted if rest.starts_with('.') => {
            let dots = run(text, at, '.');
            let dashes = run(text, dots, '-');
            (dashes > dots).then(|| bump_end(text, dashes))
        }
        Kind::Thick if rest.starts_with("==") => {
            let end = run(text, at, '=');
            let arrow = char_at(text, end) == Some('>');
            (end - at >= 3 || arrow).then_some(end + usize::from(arrow))
        }
        _ => None,
    }
}

fn text_close(text: &str, from: usize, kind: Kind) -> Option<usize> {
    let mut at = from;
    let mut quote = Quote::default();
    while let Some(c) = char_at(text, at) {
        if quote.take(text, &mut at) {
            continue;
        }
        if c == ';' || text[at..].starts_with("%%") {
            return None;
        }
        if let Some(end) = close_at(text, at, kind).filter(|_| !text[from..at].trim().is_empty()) {
            return Some(end);
        }
        at += c.len_utf8();
    }
    None
}

fn with_pipe(text: &str, end: usize) -> usize {
    let at = skip_spaces(text, end);
    if !text.get(at..).is_some_and(|r| r.starts_with('|')) {
        return end;
    }
    let mut i = at + 1;
    let mut quote = false;
    let mut escaped = false;
    while let Some(c) = char_at(text, i) {
        if escaped {
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            quote = !quote;
        } else if c == '|' && !quote {
            return i + 1;
        }
        i += c.len_utf8();
    }
    end
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn leaves_non_flowcharts_untouched() {
        let source = "sequenceDiagram\n    A->>B: hello\n    B-->>A: hi";
        assert!(matches!(normalize(source), std::borrow::Cow::Borrowed(_)));
    }

    #[test]
    fn splits_labelled_chains_and_preserves_labels() {
        let source = "flowchart LR\n    A[Сбор] -->|сырые данные| B[Очистка] -->|таблица| C[Анализ] -->|выводы| D[Отчёт]\n    B -->|ошибки| E[Журнал]";
        let normalized = normalize(source);
        let expected = "flowchart LR\n    A[Сбор] -->|сырые данные| B[Очистка]\n    B[Очистка] -->|таблица| C[Анализ]\n    C[Анализ] -->|выводы| D[Отчёт]\n    B -->|ошибки| E[Журнал]";
        assert_eq!(normalized.as_ref(), expected);
    }

    #[test]
    fn splits_inline_text_and_dotted_chains() {
        let source = "flowchart TD\n    A -- one --> B -. two .-> C == three ==> D";
        let normalized = normalize(source);
        assert_eq!(
            normalized.as_ref(),
            "flowchart TD\n    A -- one --> B\n    B -. two .-> C\n    C == three ==> D"
        );
    }

    #[test]
    fn ignores_edge_like_text_inside_labels() {
        let source = "flowchart TD\n    A[\"x --> y\"] -->|\"a | b\"| B[\"c -.-> d\"] --> C";
        let normalized = normalize(source);
        assert_eq!(
            normalized.as_ref(),
            "flowchart TD\n    A[\"x --> y\"] -->|\"a | b\"| B[\"c -.-> d\"]\n    B[\"c -.-> d\"] --> C"
        );
    }

    #[test]
    fn normalizes_idempotently() {
        let source = "flowchart TD\n    A -->|one| B --> C\n    C -.-> D\n    subgraph G [Group]\n    D --> E\n    end";
        let once = normalize(source).into_owned();
        let twice = normalize(&once).into_owned();
        assert_eq!(once, twice);
    }
}

use crate::search::fields::note_fields;
use crate::search::fields::value::lower;
use std::borrow::Cow;
use std::ops::Range;

pub struct Bounds {
    pub yaml: Range<usize>,
    pub end: usize,
    pub body: usize,
}

pub fn fence(line: &str) -> bool {
    line.trim_end_matches([' ', '\t']) == "---"
}

pub fn bounds(text: &str) -> Option<Bounds> {
    let first = text.find('\n')?;
    if !fence(&text[..first]) {
        return None;
    }
    let mut at = first + 1;
    for line in text[at..].split_inclusive('\n') {
        let content = line.strip_suffix('\n').unwrap_or(line);
        if fence(content) {
            return Some(Bounds { yaml: first + 1..at, end: at + content.len(), body: at + line.len() });
        }
        at += line.len();
    }
    None
}

pub fn strip_frontmatter(text: &str) -> Cow<'_, str> {
    let Some(found) = bounds(text) else {
        return Cow::Borrowed(text);
    };
    let body = text[found.body..].trim_start_matches('\n');
    match field(text, "author") {
        Some(name) if body.is_empty() => Cow::Owned(name),
        Some(name) => Cow::Owned(format!("{name}\n{body}")),
        None => Cow::Borrowed(body),
    }
}

pub fn body(text: &str) -> &str {
    bounds(text).map_or(text, |found| &text[found.body..])
}

pub fn yaml_block(text: &str) -> Option<&str> {
    bounds(text).map(|found| &text[found.yaml])
}

pub fn same_key(left: &str, right: &str) -> bool {
    lower(left) == lower(right)
}

pub fn set(head: &str, updates: &[(&str, Option<&str>)], same: impl Fn(&str, &str) -> bool) -> Result<Option<(Range<usize>, String)>, String> {
    let Some(found) = bounds(head) else {
        if head.lines().next().is_some_and(fence) {
            return Err("Блок frontmatter открыт, но не закрыт разделителем «---» — исправьте заметку вручную".to_owned());
        }
        let created: String = updates.iter().filter_map(|(key, value)| Some(format!("{key}: {}\n", (*value)?))).collect();
        return Ok((!created.is_empty()).then(|| (0..0, format!("---\n{created}---\n"))));
    };
    let mut lines = head[found.yaml.clone()].lines().map(str::to_owned).collect::<Vec<_>>();
    for (key, value) in updates {
        apply(&mut lines, key, *value, &same);
    }
    let yaml: String = lines.iter().map(|line| format!("{line}\n")).collect();
    Ok((head[found.yaml.clone()] != yaml).then_some((found.yaml, yaml)))
}

/// Replace or remove one top-level key together with its continuation lines
/// (indented values, block scalars, indented or null-indented list items).
/// Everything else — unknown keys, their order, comments and blank lines — is
/// kept as is.
fn apply(lines: &mut Vec<String>, key: &str, value: Option<&str>, same: &impl Fn(&str, &str) -> bool) {
    let keys = top_keys(lines);
    let found = keys
        .iter()
        .copied()
        .find(|&at| key_of(&lines[at]).is_some_and(|(_, name)| same(name, key)));
    let Some(at) = found else {
        if let Some(value) = value {
            lines.push(format!("{key}: {value}"));
        }
        return;
    };
    let end = keys.iter().copied().find(|&index| index > at).unwrap_or(lines.len());
    let (raw, _) = key_of(&lines[at]).expect("top-level key has a colon");
    let mut next = Vec::with_capacity(lines.len());
    next.extend_from_slice(&lines[..at]);
    if let Some(value) = value {
        let mut parts = value.split('\n');
        let first = parts.next().unwrap_or("");
        next.push(if first.is_empty() { format!("{raw}:") } else { format!("{raw}: {first}") });
        next.extend(parts.map(str::to_owned));
    }
    next.extend(lines[at + 1..end].iter().filter(|line| !continuation(line)).cloned());
    next.extend_from_slice(&lines[end..]);
    *lines = next;
}

fn top_keys(lines: &[String]) -> Vec<usize> {
    lines
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let trimmed = line.trim();
            if line.starts_with([' ', '\t']) || trimmed.is_empty() || trimmed.starts_with('#') {
                return None;
            }
            key_of(line).map(|_| index)
        })
        .collect()
}

/// Raw key spelling (quotes kept) and its unquoted name.
fn key_of(line: &str) -> Option<(&str, &str)> {
    let (raw, _) = line.split_once(':')?;
    let raw = raw.trim();
    let name = raw
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .or_else(|| raw.strip_prefix('\'').and_then(|value| value.strip_suffix('\'')))
        .unwrap_or(raw);
    (!name.is_empty()).then_some((raw, name))
}

fn continuation(line: &str) -> bool {
    line.starts_with([' ', '\t']) || line.trim_start().starts_with("- ")
}

pub fn field(text: &str, wanted: &str) -> Option<String> {
    note_fields(text).into_iter().find(|field| field.key.eq_ignore_ascii_case(wanted) && !field.text.is_empty()).map(|field| field.text)
}

pub fn unquote(value: &str) -> String {
    ['"', '\''].into_iter().find_map(|quote| value.strip_prefix(quote)?.strip_suffix(quote)).map_or(value, str::trim).to_owned()
}

#[cfg(test)]
#[path = "frontmatter_tests.rs"]
mod tests;

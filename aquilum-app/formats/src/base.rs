//! Lossless writing for `.base` files and fenced `base` blocks.
//!
//! Edits touch only the requested known keys (`filters`, first view's `type`,
//! `order`, `sort`, `limit`). Unknown keys, key order, indentation and comments
//! stay untouched; a default patch returns the source unchanged.

use yaml_rust2::YamlLoader;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SortSpec {
    pub property: String,
    pub descending: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BasePatch {
    pub filter: Option<String>,
    pub view: Option<String>,
    pub order: Option<Vec<String>>,
    pub sort: Option<Vec<SortSpec>>,
    pub limit: Option<usize>,
    pub clear_limit: bool,
}

fn validate_yaml(source: &str) -> Result<(), String> {
    let documents = YamlLoader::load_from_str(source)
        .map_err(|error| format!("Invalid base: Invalid YAML: {error}"))?;
    let document = documents
        .first()
        .ok_or_else(|| "Invalid base: Invalid YAML: document is empty".to_owned())?;
    if document.as_hash().is_none() {
        return Err("Invalid base: Base YAML must be a mapping of keys".to_owned());
    }
    Ok(())
}

/// Rewrite a `.base` YAML document without losing unknown keys or comments.
/// The edited document is validated as YAML; callers that can parse Bases
/// semantics should use [`write_base_with`] to add their own validation.
pub fn write_base(source: &str, patch: &BasePatch) -> Result<String, String> {
    write_base_with(source, patch, validate_yaml)
}

/// Rewrite a `.base` document and validate the result with `validate`.
pub fn write_base_with(
    source: &str,
    patch: &BasePatch,
    validate: impl FnOnce(&str) -> Result<(), String>,
) -> Result<String, String> {
    let eol = if source.contains("\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let ends_newline = source.ends_with('\n');
    let mut lines: Vec<String> = source.split_inclusive('\n').map(strip_eol).collect();

    if let Some(filter) = &patch.filter {
        set_top_scalar(&mut lines, "filters", filter);
    }
    edit_views(&mut lines, patch);

    let mut output = lines.join(eol);
    if (ends_newline || (source.is_empty() && !output.is_empty())) && !output.ends_with('\n') {
        output.push_str(eol);
    }
    validate(&output)?;
    Ok(output)
}

/// Rewrite the first fenced `base` block in a Markdown note. The rest of the
/// note (frontmatter, prose, other fences and line endings) is preserved.
pub fn write_fence(note: &str, patch: &BasePatch) -> Result<String, String> {
    write_fence_with(note, patch, validate_yaml)
}

/// Rewrite the first fenced `base` block and validate its YAML body.
pub fn write_fence_with(
    note: &str,
    patch: &BasePatch,
    validate: impl FnOnce(&str) -> Result<(), String>,
) -> Result<String, String> {
    let lines: Vec<&str> = note.split_inclusive('\n').collect();
    let mut active: Option<(char, usize)> = None;
    let mut base_open: Option<usize> = None;
    let mut found: Option<(usize, usize)> = None;
    for (index, line) in lines.iter().enumerate() {
        let content = line.strip_suffix('\n').unwrap_or(line);
        let content = content.strip_suffix('\r').unwrap_or(content);
        let trimmed = content.trim_start();
        if let Some((marker, length)) = active {
            if fence_close(trimmed, marker, length) {
                if let Some(open) = base_open.take() {
                    found = Some((open, index));
                    break;
                }
                active = None;
            }
            continue;
        }
        if let Some((marker, length, rest)) = fence_start(trimmed) {
            let language = rest.split_whitespace().next().unwrap_or_default();
            if language.eq_ignore_ascii_case("base") {
                base_open = Some(index);
            }
            active = Some((marker, length));
        }
    }
    if base_open.is_some() && found.is_none() {
        return Err("Unclosed ```base block".to_owned());
    }
    let (open, close) = found.ok_or_else(|| "No ```base block found in this note".to_owned())?;
    let body: String = lines[open + 1..close].concat();
    let updated = write_base_with(&body, patch, validate)?;
    let eol = if note.contains("\r\n") { "\r\n" } else { "\n" };
    let mut output = String::with_capacity(note.len() + updated.len());
    for line in &lines[..=open] {
        output.push_str(line);
    }
    output.push_str(&updated);
    if !updated.is_empty() && !updated.ends_with('\n') && close > open + 1 {
        output.push_str(eol);
    }
    for line in &lines[close..] {
        output.push_str(line);
    }
    Ok(output)
}

fn strip_eol(line: &str) -> String {
    let line = line.strip_suffix('\n').unwrap_or(line);
    line.strip_suffix('\r').unwrap_or(line).to_owned()
}

fn fence_start(trimmed: &str) -> Option<(char, usize, &str)> {
    let marker = trimmed
        .chars()
        .next()
        .filter(|ch| matches!(ch, '`' | '~'))?;
    let length = trimmed.chars().take_while(|ch| *ch == marker).count();
    if length < 3 {
        return None;
    }
    Some((marker, length, &trimmed[length..]))
}

fn fence_close(trimmed: &str, marker: char, length: usize) -> bool {
    let run = trimmed.chars().take_while(|ch| *ch == marker).count();
    run >= length && trimmed[run..].trim().is_empty()
}

fn indent(line: &str) -> usize {
    line.bytes().take_while(|byte| *byte == b' ').count()
}

fn is_blank(line: &str) -> bool {
    line.trim().is_empty()
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn top_key(line: &str) -> Option<&str> {
    if indent(line) != 0 || is_comment(line) || line.trim_start().starts_with('-') {
        return None;
    }
    line.split_once(':').map(|(key, _)| key.trim())
}

fn find_top(lines: &[String], key: &str) -> Option<usize> {
    lines
        .iter()
        .position(|line| top_key(line).is_some_and(|name| name.eq_ignore_ascii_case(key)))
}

fn split_comment(rest: &str) -> (&str, Option<&str>) {
    let mut quote: Option<char> = None;
    let mut escaped = false;
    for (index, ch) in rest.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        if ch == '\\' && quote == Some('"') {
            escaped = true;
            continue;
        }
        match quote {
            Some(active) if ch == active => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == '#' && (index == 0 || rest[..index].ends_with(char::is_whitespace)) => {
                return (rest[..index].trim_end(), Some(rest[index..].trim_end()));
            }
            _ => {}
        }
    }
    (rest.trim_end(), None)
}

fn comment_suffix(comment: Option<&str>) -> String {
    comment.map_or_else(String::new, |comment| format!(" {comment}"))
}

fn yaml_scalar(value: &str) -> String {
    let plain = !value.is_empty()
        && value.trim() == value
        && !matches!(
            value.to_ascii_lowercase().as_str(),
            "true" | "false" | "null" | "yes" | "no" | "~"
        )
        && value
            .chars()
            .all(|ch| ch.is_alphanumeric() || matches!(ch, '_' | '-' | '.' | '/' | ' '))
        && !value.contains(": ")
        && !value.contains(" #");
    if plain {
        value.to_owned()
    } else {
        format!("'{}'", value.replace('\'', "''"))
    }
}

fn set_top_scalar(lines: &mut Vec<String>, key: &str, raw_value: &str) {
    let value = yaml_scalar(raw_value);
    if let Some(index) = find_top(lines, key) {
        let line = lines[index].clone();
        let (name, rest) = line.split_once(':').unwrap_or((key, ""));
        let comment = split_comment(rest.trim_start()).1;
        let mut remove = Vec::new();
        let mut at = index + 1;
        while at < lines.len() {
            let current = &lines[at];
            if is_blank(current) || is_comment(current) {
                at += 1;
                continue;
            }
            if indent(current) == 0 {
                break;
            }
            remove.push(at);
            at += 1;
        }
        for drop in remove.into_iter().rev() {
            lines.remove(drop);
        }
        lines[index] = format!("{}: {value}{}", name.trim_end(), comment_suffix(comment));
    } else {
        lines.push(format!("{key}: {value}"));
    }
}

fn edit_views(lines: &mut Vec<String>, patch: &BasePatch) {
    let touches = patch.view.is_some()
        || patch.order.is_some()
        || patch.sort.is_some()
        || patch.limit.is_some()
        || patch.clear_limit;
    if !touches {
        return;
    }
    if let Some(views_index) = find_top(lines, "views") {
        if let Some((start, item_indent)) = first_view_item(lines, views_index) {
            if let Some(view) = &patch.view {
                set_view_scalar(lines, start, item_indent, "type", &yaml_scalar(view));
            }
            if let Some(order) = &patch.order {
                let value = order
                    .iter()
                    .map(|item| yaml_scalar(item))
                    .collect::<Vec<_>>()
                    .join(", ");
                set_view_scalar(lines, start, item_indent, "order", &format!("[{value}]"));
            }
            if let Some(limit) = patch.limit {
                set_view_scalar(lines, start, item_indent, "limit", &limit.to_string());
            } else if patch.clear_limit {
                remove_view_key(lines, start, item_indent, "limit");
            }
            if let Some(sort) = &patch.sort {
                set_view_sort(lines, start, item_indent, sort);
            }
            return;
        }
        let view = patch.view.as_deref().unwrap_or("table");
        let block = build_view_block(2, view, patch);
        let insert = (views_index + 1).min(lines.len());
        for (offset, line) in block.into_iter().enumerate() {
            lines.insert(insert + offset, line);
        }
        return;
    }
    let view = patch.view.as_deref().unwrap_or("table");
    lines.push("views:".to_owned());
    lines.extend(build_view_block(2, view, patch));
}

fn build_view_block(indent: usize, view: &str, patch: &BasePatch) -> Vec<String> {
    let pad = " ".repeat(indent);
    let child = " ".repeat(indent + 2);
    let mut lines = vec![format!("{pad}- type: {}", yaml_scalar(view))];
    if let Some(order) = &patch.order {
        let value = order
            .iter()
            .map(|item| yaml_scalar(item))
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!("{child}order: [{value}]"));
    }
    if let Some(limit) = patch.limit {
        lines.push(format!("{child}limit: {limit}"));
    }
    if let Some(sort) = &patch.sort {
        lines.extend(sort_lines(indent + 2, sort));
    }
    lines
}

fn sort_lines(indent: usize, sort: &[SortSpec]) -> Vec<String> {
    let pad = " ".repeat(indent);
    let mut lines = vec![format!("{pad}sort:")];
    for spec in sort {
        lines.push(format!(
            "{pad}  - property: {}",
            yaml_scalar(&spec.property)
        ));
        lines.push(format!(
            "{pad}    direction: {}",
            if spec.descending { "desc" } else { "asc" }
        ));
    }
    lines
}

fn first_view_item(lines: &[String], views_index: usize) -> Option<(usize, usize)> {
    let mut at = views_index + 1;
    while at < lines.len() {
        let line = &lines[at];
        if is_blank(line) || is_comment(line) {
            at += 1;
            continue;
        }
        let level = indent(line);
        if level == 0 {
            return None;
        }
        if line.trim_start().starts_with('-') {
            return Some((at, level));
        }
        at += 1;
    }
    None
}

fn view_item_end(lines: &[String], start: usize, item_indent: usize) -> usize {
    let mut at = start + 1;
    while at < lines.len() {
        let line = &lines[at];
        if is_blank(line) || is_comment(line) {
            at += 1;
            continue;
        }
        if indent(line) <= item_indent {
            return at;
        }
        at += 1;
    }
    at
}

fn view_key(line: &str) -> Option<(usize, &str, &str, bool)> {
    let leading = indent(line);
    let trimmed = line.trim_start();
    let (dash, content, offset) = match trimmed.strip_prefix('-') {
        Some(rest) => {
            let spaces = rest.len() - rest.trim_start().len();
            (true, rest.trim_start(), leading + 1 + spaces)
        }
        None => (false, trimmed, leading),
    };
    let (key, rest) = content.split_once(':')?;
    Some((offset, key.trim(), rest, dash))
}

fn find_view_key(lines: &[String], start: usize, item_indent: usize, key: &str) -> Option<usize> {
    let end = view_item_end(lines, start, item_indent);
    (start..end).find(|&index| {
        view_key(&lines[index]).is_some_and(|(_, name, _, _)| name.eq_ignore_ascii_case(key))
    })
}

fn remove_view_block(
    lines: &mut Vec<String>,
    start: usize,
    item_indent: usize,
    index: usize,
    offset: usize,
    include_key: bool,
) {
    let mut remove = Vec::new();
    if include_key {
        remove.push(index);
    }
    let mut at = index + 1;
    while at < lines.len() && at < view_item_end(lines, start, item_indent) {
        let current = &lines[at];
        if is_blank(current) || is_comment(current) {
            at += 1;
            continue;
        }
        if indent(current) <= offset {
            break;
        }
        remove.push(at);
        at += 1;
    }
    for drop in remove.into_iter().rev() {
        lines.remove(drop);
    }
}

fn set_view_scalar(
    lines: &mut Vec<String>,
    start: usize,
    item_indent: usize,
    key: &str,
    value: &str,
) {
    if let Some(index) = find_view_key(lines, start, item_indent, key) {
        let line = lines[index].clone();
        let (offset, name, rest, dash) = view_key(&line).unwrap();
        let comment = split_comment(rest.trim_start()).1;
        let body = format!("{name}: {value}{}", comment_suffix(comment));
        let replacement = if dash {
            format!("{}- {body}", " ".repeat(item_indent))
        } else {
            format!("{}{body}", " ".repeat(offset))
        };
        remove_view_block(lines, start, item_indent, index, offset, false);
        lines[index] = replacement;
    } else {
        let insert = view_item_end(lines, start, item_indent);
        lines.insert(
            insert,
            format!("{}{key}: {value}", " ".repeat(item_indent + 2)),
        );
    }
}

fn remove_view_key(lines: &mut Vec<String>, start: usize, item_indent: usize, key: &str) {
    let Some(index) = find_view_key(lines, start, item_indent, key) else {
        return;
    };
    let offset = view_key(&lines[index]).map_or(item_indent + 2, |key| key.0);
    remove_view_block(lines, start, item_indent, index, offset, true);
}

fn set_view_sort(lines: &mut Vec<String>, start: usize, item_indent: usize, sort: &[SortSpec]) {
    let found = find_view_key(lines, start, item_indent, "sort");
    let block = if sort.is_empty() {
        Vec::new()
    } else {
        sort_lines(item_indent + 2, sort)
    };
    let index = if let Some(index) = found {
        let offset = view_key(&lines[index]).map_or(item_indent + 2, |key| key.0);
        remove_view_block(lines, start, item_indent, index, offset, true);
        index
    } else if block.is_empty() {
        return;
    } else {
        view_item_end(lines, start, item_indent)
    };
    for (offset, line) in block.into_iter().enumerate() {
        lines.insert(index + offset, line);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOURCE: &str = r#"# top comment
filters: 'type == "book"' # keep me
unknownKey:
  nested: true
properties:
  rating: {}
views:
  - type: table # first view
    order: [file.name, rating]
    unknownViewKey: keep
    limit: 20
    sort:
      - property: rating
        direction: desc
  - type: list
    order: [file.name]
"#;

    #[test]
    fn a_default_patch_round_trips_an_existing_base_unchanged() {
        assert_eq!(write_base(SOURCE, &BasePatch::default()).unwrap(), SOURCE);
    }

    #[test]
    fn edits_preserve_unknown_keys_comments_order_and_crlf() {
        let source = SOURCE.replace('\n', "\r\n");
        let updated = write_base(
            &source,
            &BasePatch {
                filter: Some("rating >= 4".into()),
                view: Some("list".into()),
                order: Some(vec!["file.name".into(), "author".into(), "rating".into()]),
                sort: Some(vec![SortSpec {
                    property: "author".into(),
                    descending: false,
                }]),
                limit: Some(10),
                ..BasePatch::default()
            },
        )
        .unwrap();
        assert!(updated.contains("# top comment\r\n"));
        assert!(updated.contains("filters: 'rating >= 4' # keep me\r\n"));
        assert!(updated.contains("unknownKey:\r\n  nested: true\r\n"));
        assert!(updated.contains("  - type: list # first view\r\n"));
        assert!(updated.contains("    order: [file.name, author, rating]\r\n"));
        assert!(updated.contains("    unknownViewKey: keep\r\n"));
        assert!(updated.contains("    limit: 10\r\n"));
        assert!(
            updated.contains("    sort:\r\n      - property: author\r\n        direction: asc\r\n")
        );
        assert!(updated.contains("  - type: list\r\n    order: [file.name]\r\n"));
        assert!(!updated.contains("desc"));
        assert!(updated.ends_with("\n"));
        validate_yaml(&updated).unwrap();
    }

    #[test]
    fn missing_views_and_keys_are_created_without_touching_other_keys() {
        let updated = write_base(
            "filters: true\n# tail\n",
            &BasePatch {
                view: Some("list".into()),
                order: Some(vec!["file.name".into()]),
                limit: Some(5),
                ..BasePatch::default()
            },
        )
        .unwrap();
        assert!(updated.contains("filters: true\n"));
        assert!(updated.contains("views:\n  - type: list\n    order: [file.name]\n    limit: 5\n"));
        assert!(updated.contains("# tail\n"));
        validate_yaml(&updated).unwrap();
    }

    #[test]
    fn clearing_a_limit_removes_its_block_and_keeps_other_view_keys() {
        let updated = write_base(
            SOURCE,
            &BasePatch {
                clear_limit: true,
                ..BasePatch::default()
            },
        )
        .unwrap();
        assert!(!updated.contains("limit: 20"));
        assert!(updated.contains("unknownViewKey: keep"));
        assert!(updated.contains("  - type: list"));
        validate_yaml(&updated).unwrap();
    }

    #[test]
    fn invalid_yaml_is_rejected_with_a_clear_error() {
        let error = write_base("views: [\n", &BasePatch::default()).unwrap_err();
        assert!(error.contains("Invalid base"), "{error}");
    }

    #[test]
    fn a_custom_validator_can_reject_the_edited_document() {
        let error = write_base_with(
            SOURCE,
            &BasePatch {
                filter: Some("rating >= 4".into()),
                ..BasePatch::default()
            },
            |_| Err("semantic failure".to_owned()),
        )
        .unwrap_err();
        assert_eq!(error, "semantic failure");
    }

    #[test]
    fn fenced_base_is_rewritten_in_place_and_the_note_is_preserved() {
        let note = "---\ntitle: board\n---\n# Heading\n\n```base\nfilters: true\nviews:\n  - type: table\n    limit: 5\n```\n\nAfter text.\n";
        let updated = write_fence(
            note,
            &BasePatch {
                view: Some("list".into()),
                limit: Some(12),
                ..BasePatch::default()
            },
        )
        .unwrap();
        assert!(updated.starts_with("---\ntitle: board\n---\n# Heading\n\n```base\n"));
        assert!(updated.contains("  - type: list\n    limit: 12\n```\n\nAfter text.\n"));
        assert_eq!(updated.matches("```").count(), 2);
    }

    #[test]
    fn fences_inside_other_blocks_are_ignored_and_missing_or_unclosed_fences_error() {
        let note = "```txt\n```base\n```\n\n```base\nfilters: true\n```\n";
        let updated = write_fence(
            note,
            &BasePatch {
                view: Some("list".into()),
                ..BasePatch::default()
            },
        )
        .unwrap();
        assert!(updated.contains("```txt\n```base\n```\n"));
        assert!(updated.contains("```base\nfilters: true\nviews:\n  - type: list\n```\n"));
        assert!(
            write_fence("no fence here", &BasePatch::default())
                .unwrap_err()
                .contains("No ```base")
        );
        assert!(
            write_fence("```base\nfilters: true\n", &BasePatch::default())
                .unwrap_err()
                .contains("Unclosed")
        );
    }
}

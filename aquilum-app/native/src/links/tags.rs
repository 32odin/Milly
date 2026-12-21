use milly_api::{FieldValue, NoteEntry};

fn push(found: &mut Vec<String>, value: &str) {
    let tag = value.trim().trim_start_matches('#');
    if tag.is_empty() || found.iter().any(|known| known.eq_ignore_ascii_case(tag)) {
        return;
    }
    found.push(tag.to_owned());
}

/// Frontmatter tags plus inline `#tags` from the note text, deduplicated per note.
pub fn of(note: &NoteEntry, text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for field in note
        .fields
        .iter()
        .filter(|field| field.key.eq_ignore_ascii_case("tags"))
    {
        let values: Vec<String> = match &field.value {
            FieldValue::List(items) => items.clone(),
            FieldValue::Text(text) => text.split([',', ' ']).map(str::to_owned).collect(),
            _ => Vec::new(),
        };
        for value in values {
            push(&mut found, &value);
        }
    }
    let body = aquilum_core::search::analyzer::frontmatter_body(text);
    for range in milly_content::tags::hashtags(body) {
        push(&mut found, &body[range]);
    }
    found
}

/// Nesting follows Obsidian: `book` matches `book` and `book/fiction`.
pub fn matches(note: &NoteEntry, body: &str, wanted: &str) -> bool {
    let wanted = wanted.trim().trim_start_matches('#').to_lowercase();
    of(note, body).iter().any(|tag| {
        let tag = tag.to_lowercase();
        tag == wanted || tag.starts_with(&format!("{wanted}/"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use milly_api::NoteField;

    fn note(tags: FieldValue) -> NoteEntry {
        NoteEntry {
            path: "a.md".into(),
            title: "a".into(),
            fields: vec![NoteField {
                key: "tags".into(),
                value: tags,
            }],
            modified_ms: 0,
        }
    }

    #[test]
    fn tags_are_deduplicated_and_nested() {
        let entry = note(FieldValue::List(vec![
            "#book".into(),
            "BOOK/fiction".into(),
            "book".into(),
        ]));
        assert_eq!(of(&entry, ""), ["book", "BOOK/fiction"]);
        assert!(matches(&entry, "", "book"));
        assert!(matches(&entry, "", "book/fiction"));
        assert!(!matches(&entry, "", "note"));
    }

    #[test]
    fn a_text_tag_field_is_split() {
        let entry = note(FieldValue::Text("a, #b".into()));
        assert_eq!(of(&entry, ""), ["a", "b"]);
    }

    #[test]
    fn inline_tags_merge_with_frontmatter_and_skip_code() {
        let entry = note(FieldValue::List(vec!["book".into()]));
        let body = "В тексте #book, #new/tag и `#inline-code`, но ` #code` не тег. %%#comment%%";
        assert_eq!(of(&entry, body), ["book", "new/tag"]);
        assert!(!matches(&entry, body, "book/fiction"));
        assert!(matches(&entry, body, "new"));
    }

    #[test]
    fn frontmatter_is_not_scanned_as_inline_text() {
        let entry = note(FieldValue::List(Vec::new()));
        let text = "---\n#yaml-comment\n---\nТекст #real";
        assert_eq!(of(&entry, text), ["real"]);
    }
}

use milly_api::{FieldValue, NoteEntry};

/// Tags from the `tags` frontmatter field, trimmed and deduplicated per note.
pub fn of(note: &NoteEntry) -> Vec<String> {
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
            let tag = value.trim().trim_start_matches('#').to_owned();
            if tag.is_empty()
                || found
                    .iter()
                    .any(|known: &String| known.eq_ignore_ascii_case(&tag))
            {
                continue;
            }
            found.push(tag);
        }
    }
    found
}

/// Nesting follows Obsidian: `book` matches `book` and `book/fiction`.
pub fn matches(note: &NoteEntry, wanted: &str) -> bool {
    let wanted = wanted.trim().trim_start_matches('#').to_lowercase();
    of(note).iter().any(|tag| {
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
        }
    }

    #[test]
    fn tags_are_deduplicated_and_nested() {
        let entry = note(FieldValue::List(vec![
            "#book".into(),
            "BOOK/fiction".into(),
            "book".into(),
        ]));
        assert_eq!(of(&entry), ["book", "BOOK/fiction"]);
        assert!(matches(&entry, "book"));
        assert!(matches(&entry, "book/fiction"));
        assert!(!matches(&entry, "note"));
    }

    #[test]
    fn a_text_tag_field_is_split() {
        let entry = note(FieldValue::Text("a, #b".into()));
        assert_eq!(of(&entry), ["a", "b"]);
    }
}

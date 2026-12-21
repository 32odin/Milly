use std::path::Path;
use std::time::UNIX_EPOCH;

use aquilum_core::search::fields::{Field, FieldKind, note_fields};
use aquilum_core::search::paths::{markdown_files, slash_path};
use milly_api::{FieldValue, NoteEntry, NoteField};

/// Read every markdown note in `root` with its frontmatter fields. Hidden
/// directories are skipped. Hosts apply their own permission check before
/// calling this; the scan itself is policy-free so the editor and the kernel
/// share one implementation.
pub fn scan(root: &Path) -> Vec<NoteEntry> {
    let mut notes = Vec::new();
    for path in markdown_files(root) {
        let Ok(relative) = path.strip_prefix(root) else {
            continue;
        };
        let title = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let fields = aquilum_core::files::document::read_head(&path)
            .map(|head| note_fields(&head))
            .unwrap_or_default()
            .into_iter()
            .map(field)
            .collect();
        let modified_ms = std::fs::metadata(&path)
            .and_then(|metadata| metadata.modified())
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_millis() as u64)
            .unwrap_or(0);
        notes.push(NoteEntry {
            path: slash_path(relative),
            title,
            fields,
            modified_ms,
        });
    }
    notes.sort_by(|left, right| left.path.cmp(&right.path));
    notes
}

fn field(field: Field) -> NoteField {
    let value = match field.kind {
        FieldKind::List => FieldValue::List(field.items),
        FieldKind::Bool => FieldValue::Bool(field.text.eq_ignore_ascii_case("true")),
        FieldKind::Number => field
            .text
            .trim()
            .parse()
            .map(FieldValue::Number)
            .unwrap_or(FieldValue::Text(field.text)),
        FieldKind::Text | FieldKind::Date | FieldKind::Link => FieldValue::Text(field.text),
    };
    NoteField {
        key: field.key,
        value,
    }
}

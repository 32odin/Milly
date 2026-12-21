//! Thin Bases adapter over [`milly_formats::base`]: the lossless YAML writer
//! lives in the shared formats crate, and the plugin adds semantic validation
//! through its own Base parser.

use super::base::Base;

pub use milly_formats::base::{BasePatch, SortSpec};

fn validate(source: &str) -> Result<(), String> {
    Base::parse(source)
        .map(|_| ())
        .map_err(|error| format!("Invalid base: {error}"))
}

/// Rewrite a `.base` YAML document without losing unknown keys or comments.
pub fn write_base(source: &str, patch: &BasePatch) -> Result<String, String> {
    milly_formats::base::write_base_with(source, patch, validate)
}

/// Rewrite the first fenced `base` block in a Markdown note. The rest of the
/// note (frontmatter, prose, other fences and line endings) is preserved.
pub fn write_fence(note: &str, patch: &BasePatch) -> Result<String, String> {
    milly_formats::base::write_fence_with(note, patch, validate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semantic_errors_are_rejected_by_the_plugin_adapter() {
        let error = write_base(
            "filters: 'type =='\n",
            &BasePatch {
                view: Some("list".into()),
                ..BasePatch::default()
            },
        )
        .unwrap_err();
        assert!(error.contains("Invalid filter"), "{error}");
    }
}

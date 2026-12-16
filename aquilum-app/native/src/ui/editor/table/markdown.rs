//! Thin adapter: Markdown table parsing/serialization lives in `milly-editor`.

pub use milly_editor::table::parse_with;

#[cfg(test)]
pub fn parse(lines: &[&str]) -> Option<milly_editor::table::Table> {
    parse_with(lines, None)
}

//! Books/reader commands as a compile-time plugin (ADR-0021).
//!
//! The native reader owns pagination, PDF/EPUB parsing, quotes, source links
//! and progress. This plugin only reads the active document through
//! `DocumentApi` and reports what the reader currently shows; it never touches
//! files, tabs or the reader widget.

use milly_api::{CommandResult, CommandSpec, Error, Host, Manifest, Plugin, PluginId};

pub const MANIFEST: &str = r#"
id = "milly.books"
name = "Books"
version = "0.2.0"
api_version = 1
description = "Reader status, quotes and source links"

[[commands]]
id = "books.info"
title = "Books: show the active document"

[[commands]]
id = "books.formats"
title = "Books: list supported formats"
"#;

/// Formats the native reader can open today. Kept here so the plugin can report
/// them without depending on native code.
pub const FORMATS: [&str; 8] = ["epub", "fb2", "mobi", "azw3", "azw", "prc", "pdf", "txt"];

pub fn is_book(format: &str) -> bool {
    FORMATS.iter().any(|known| known.eq_ignore_ascii_case(format))
}

pub struct Books;

impl Plugin for Books {
    fn id(&self) -> PluginId {
        PluginId::from("milly.books")
    }

    fn activate(&mut self, host: &mut dyn Host) -> Result<(), Error> {
        let commands = host
            .commands()
            .ok_or_else(|| Error::Activation("host has no commands".into()))?;
        commands.register(
            CommandSpec::new("books.info", "Books: show the active document"),
            Box::new(info),
        );
        commands.register(
            CommandSpec::new("books.formats", "Books: list supported formats"),
            Box::new(formats),
        );
        Ok(())
    }
}

fn info(host: &mut dyn Host) -> Result<CommandResult, Error> {
    let documents = host
        .documents()
        .ok_or_else(|| Error::Document("host has no documents".into()))?;
    let Some(document) = documents.active() else {
        return Ok(CommandResult::message("No document is open"));
    };
    let kind = if is_book(&document.format) { "Book" } else { "Note" };
    let format = if document.format.is_empty() {
        "unknown".to_owned()
    } else {
        document.format.to_ascii_uppercase()
    };
    let progress = if document.pages > 0 {
        let page = (document.position.clamp(0.0, 1.0) * f64::from(document.pages)).round() as u32;
        format!(
            "{:.0}% ({}/{} pages)",
            document.position.clamp(0.0, 1.0) * 100.0,
            page.min(document.pages),
            document.pages
        )
    } else {
        format!("{:.0}%", document.position.clamp(0.0, 1.0) * 100.0)
    };
    Ok(CommandResult::message(format!(
        "{kind}: {} ({format}, {progress}) — {}",
        document.title, document.path
    )))
}

fn formats(_host: &mut dyn Host) -> Result<CommandResult, Error> {
    Ok(CommandResult::message(format!(
        "Reader formats: {}",
        FORMATS.join(", ")
    )))
}

pub fn manifest() -> Manifest {
    Manifest::parse(MANIFEST).expect("books manifest")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_manifest_declares_the_reader_commands() {
        let manifest = manifest();
        assert_eq!(manifest.version, "0.2.0");
        assert!(manifest
            .description
            .as_deref()
            .is_some_and(|description| description.contains("source links")));
        for id in ["books.info", "books.formats"] {
            assert!(
                manifest.commands.iter().any(|command| command.id.as_str() == id),
                "missing {id}"
            );
        }
    }

    #[test]
    fn book_formats_are_case_insensitive_and_reject_notes() {
        assert!(is_book("EPUB"));
        assert!(is_book("pdf"));
        assert!(!is_book("md"));
        assert!(!is_book(""));
    }
}

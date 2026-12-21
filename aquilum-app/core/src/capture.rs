//! Quick capture from `milly://capture?...` deep links (E4).
//!
//! The URI parser and Markdown builder are pure; [`create`] saves the note
//! into `<vault>/Inbox/` through the same history-aware file gate as other
//! note creation.

use crate::app_core::Core;
use crate::files::gate;
use crate::files::names::sanitize_file_name;
use crate::history::Source;
use crate::search::note_date;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const INBOX: &str = "Inbox";
const MAX_TITLE_CHARS: usize = 120;
const MAX_LINE_CHARS: usize = 80;

/// Payload carried by a `milly://capture` link or the running-instance request.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Capture {
    pub url: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
}

/// Parse a `milly://capture?...` URI. Returns `Ok(None)` for arguments that
/// are not Milly URIs and an error for malformed or unsupported Milly URIs.
pub fn parse_uri(input: &str) -> Result<Option<Capture>, String> {
    let input = input.trim();
    if !input
        .get(..6)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("milly:"))
    {
        return Ok(None);
    }
    let parsed = url::Url::parse(input).map_err(|error| format!("invalid Milly URI: {error}"))?;
    let host = parsed.host_str().unwrap_or_default();
    let path = parsed.path().trim_matches('/');
    if !(host.eq_ignore_ascii_case("capture")
        || (host.is_empty() && path.eq_ignore_ascii_case("capture")))
    {
        return Err(format!("unsupported Milly URI: {input}"));
    }
    let mut capture = Capture::default();
    for (key, value) in parsed.query_pairs() {
        let value = value.trim().to_owned();
        if value.is_empty() {
            continue;
        }
        match key.to_ascii_lowercase().as_str() {
            "url" | "source" => capture.url = Some(value),
            "title" => capture.title = Some(value),
            "text" | "content" | "body" | "note" => capture.text = Some(value),
            _ => {}
        }
    }
    if capture.url.is_none() && capture.title.is_none() && capture.text.is_none() {
        return Err("capture URI has nothing to save".to_owned());
    }
    Ok(Some(capture))
}

/// Human title: explicit title, URL host, first text line, then `Untitled`.
pub fn title(capture: &Capture) -> String {
    if let Some(title) = capture
        .title
        .as_deref()
        .map(str::trim)
        .filter(|title| !title.is_empty())
    {
        return limit(title, MAX_TITLE_CHARS);
    }
    if let Some(url) = capture
        .url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
    {
        if let Ok(parsed) = url::Url::parse(url) {
            if let Some(host) = parsed
                .host_str()
                .map(|host| host.trim_start_matches("www."))
            {
                if !host.is_empty() {
                    return host.to_owned();
                }
            }
        }
    }
    if let Some(line) = capture
        .text
        .as_deref()
        .and_then(|text| text.lines().map(str::trim).find(|line| !line.is_empty()))
    {
        return limit(line, MAX_LINE_CHARS);
    }
    "Untitled".to_owned()
}

fn limit(text: &str, max: usize) -> String {
    let mut out: String = text.chars().take(max).collect();
    if text.chars().count() > max {
        out = out.trim_end().to_owned();
    }
    out
}

fn yaml_string(text: &str) -> String {
    let escaped = text
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "");
    format!("\"{escaped}\"")
}

/// Local `YYYY-MM-DD` date for the `created` frontmatter field.
pub fn date(now_nanos: i64) -> String {
    let (year, month, day, _) = note_date::to_civil(now_nanos);
    format!("{year:04}-{month:02}-{day:02}")
}

/// Build the capture note: YAML frontmatter (`title`, `source`, `created`),
/// a heading, a source link when present and optional clipped text.
pub fn document(capture: &Capture, created: &str) -> String {
    let title = title(capture);
    let mut out = String::new();
    out.push_str("---\n");
    out.push_str(&format!("title: {}\n", yaml_string(&title)));
    if let Some(url) = capture
        .url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
    {
        out.push_str(&format!("source: {}\n", yaml_string(url)));
    }
    out.push_str(&format!("created: {created}\n---\n\n# {title}\n"));
    if let Some(url) = capture
        .url
        .as_deref()
        .map(str::trim)
        .filter(|url| !url.is_empty())
    {
        out.push_str(&format!("\n[{title}]({url})\n"));
    }
    if let Some(text) = capture
        .text
        .as_deref()
        .map(str::trim)
        .filter(|text| !text.is_empty())
    {
        out.push('\n');
        out.push_str(text);
        out.push('\n');
    }
    out
}

/// Safe file stem for the capture note.
pub fn note_name(capture: &Capture) -> String {
    let cleaned = sanitize_file_name(&title(capture));
    if cleaned.is_empty() {
        "Capture".to_owned()
    } else {
        cleaned
    }
}

/// Save a capture as `<vault>/Inbox/<title>.md`, numbering duplicates with
/// ` 2`, ` 3`, ... Returns the new note path.
pub fn create(
    core: &Core,
    vault_root: &Path,
    capture: &Capture,
    now_nanos: i64,
) -> Result<PathBuf, String> {
    let inbox = vault_root.join(INBOX);
    if !inbox.is_dir() {
        if let Err(error) = gate::make_folder(core, &inbox) {
            if !inbox.is_dir() {
                return Err(format!("{}: {error}", inbox.display()));
            }
        }
    }
    let created = date(now_nanos);
    let content = document(capture, &created);
    let base = note_name(capture);
    for number in 1..=1000 {
        let file = if number == 1 {
            format!("{base}.md")
        } else {
            format!("{base} {number}.md")
        };
        let path = inbox.join(file);
        if path.exists() {
            continue;
        }
        match gate::create(core, &path, &content, Source::Me, None) {
            Ok(_) => return Ok(path),
            Err(error) => {
                if path.exists() {
                    continue;
                }
                return Err(format!("{}: {error}", path.display()));
            }
        }
    }
    Err("could not allocate a unique capture note name".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app_core::{CoreEvent, EventSink};
    use std::sync::Arc;

    #[test]
    fn capture_uri_parses_query_fields_and_ignores_other_arguments() {
        assert_eq!(parse_uri("C:/notes/a.md").unwrap(), None);
        assert_eq!(parse_uri("https://example.test/").unwrap(), None);

        let capture = parse_uri(
            "milly://capture?url=https%3A%2F%2Fexample.test%2Fpost%3Fa%3D1&title=Hello%20World&text=first%20line%0Asecond+line&utm=ignored",
        )
        .unwrap()
        .unwrap();
        assert_eq!(
            capture.url.as_deref(),
            Some("https://example.test/post?a=1")
        );
        assert_eq!(capture.title.as_deref(), Some("Hello World"));
        assert_eq!(capture.text.as_deref(), Some("first line\nsecond line"));

        let short = parse_uri("Milly://Capture?source=https://a.test&body=note")
            .unwrap()
            .unwrap();
        assert_eq!(short.url.as_deref(), Some("https://a.test"));
        assert_eq!(short.text.as_deref(), Some("note"));

        assert!(parse_uri("milly://capture")
            .unwrap_err()
            .contains("nothing"));
        assert!(parse_uri("milly://other?x=1")
            .unwrap_err()
            .contains("unsupported"));
        assert!(
            parse_uri("milly://capture?url=%ZZ").is_ok(),
            "bad percent encoding does not crash"
        );
    }

    #[test]
    fn capture_document_has_frontmatter_and_markdown_body() {
        let capture = Capture {
            url: Some("https://example.test/post".into()),
            title: Some("A \"quoted\" title".into()),
            text: Some("Clipped text\nsecond line".into()),
        };
        let created = "2026-12-21";
        let doc = document(&capture, created);
        assert!(doc.starts_with("---\ntitle: \"A \\\"quoted\\\" title\"\n"));
        assert!(doc.contains("source: \"https://example.test/post\"\n"));
        assert!(doc.contains("created: 2026-12-21\n---\n\n# A \"quoted\" title\n"));
        assert!(doc.contains("[A \"quoted\" title](https://example.test/post)"));
        assert!(doc.contains("\nClipped text\nsecond line\n"));
        assert_eq!(note_name(&capture), "A quoted title");

        let host_only = Capture {
            url: Some("https://www.example.test/page".into()),
            ..Capture::default()
        };
        assert_eq!(title(&host_only), "example.test");
        assert_eq!(date(note_date::parse("2026-12-21").unwrap()), "2026-12-21");
        let text_only = Capture {
            text: Some("\nFirst line\nsecond".into()),
            ..Capture::default()
        };
        assert_eq!(title(&text_only), "First line");
        assert_eq!(note_name(&Capture::default()), "Untitled");
    }

    struct Noop;
    impl EventSink for Noop {
        fn emit(&self, event: CoreEvent) {
            if let CoreEvent::Settle(done) = event {
                let _ = done.send(());
            }
        }
    }

    #[test]
    fn create_writes_into_inbox_and_numbers_duplicates() {
        let directory = tempfile::tempdir().unwrap();
        let vault = directory.path().join("vault");
        let data = directory.path().join("data");
        std::fs::create_dir_all(&vault).unwrap();
        std::fs::create_dir_all(&data).unwrap();
        let core = Core::open(&data, Arc::new(Noop));
        let now = note_date::parse("2026-12-21").unwrap();
        let capture = Capture {
            url: Some("https://example.test/a".into()),
            title: Some("Clip".into()),
            text: Some("Body".into()),
        };
        let first = create(&core, &vault, &capture, now).unwrap();
        assert_eq!(first, vault.join("Inbox/Clip.md"));
        let text = std::fs::read_to_string(&first).unwrap();
        assert!(text.contains("title: \"Clip\""));
        assert!(text.contains("source: \"https://example.test/a\""));
        assert!(text.contains("created: 2026-12-21"));
        assert!(text.contains("\nBody\n"));

        let second = create(&core, &vault, &capture, now).unwrap();
        assert_eq!(second, vault.join("Inbox/Clip 2.md"));
        assert!(second.is_file());
        core.shutdown();
    }
}

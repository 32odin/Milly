use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::widgets::Flex;

use super::dialog::{
    CardSize, DialogAnswer, Modal, card, header, window_body_padding, window_card_size,
    window_footer_padding,
};
use super::editor::TextEditor;
use super::icons;
use super::scroll::ScrollArea;
use super::style;
use super::widgets::{IconButton, TextButton, Variant};
use crate::i18n::{t, t_with};

const CHANGELOG: &str = include_str!("../../../../CHANGELOG.md");

/// Latest non-empty `## [...]` section from the changelog, with deferred notes
/// removed and section headings localized.
pub fn latest_notes(changelog: &str) -> String {
    let mut section: Option<&str> = None;
    let mut offset = 0usize;
    for line in changelog.split_inclusive('\n') {
        if line.starts_with("## [") {
            if let Some(found) = section
                && !found.trim().is_empty()
            {
                break;
            }
            let start = offset + line.len();
            let rest = &changelog[start..];
            let end = rest.find("\n## [").map_or(changelog.len(), |at| start + at);
            section = Some(&changelog[start..end]);
        }
        offset += line.len();
    }
    let raw = section.unwrap_or_default();
    let raw = raw.split("\n### Deferred").next().unwrap_or(raw);
    let mut localized = String::new();
    for line in raw.lines() {
        let local = match line.trim_end() {
            "### Fixed" => Some(t("whatsNew.fixed")),
            "### Changed" => Some(t("whatsNew.changed")),
            "### Added" => Some(t("whatsNew.added")),
            "### Removed" => Some(t("whatsNew.removed")),
            "### Deprecated" => Some(t("whatsNew.deprecated")),
            "### Security" => Some(t("whatsNew.security")),
            _ => None,
        };
        if let Some(local) = local {
            localized.push_str("### ");
            localized.push_str(&local);
            localized.push('\n');
        } else {
            localized.push_str(line);
            localized.push('\n');
        }
    }
    unwrap_soft_breaks(&localized)
}

fn is_fence(line: &str) -> bool {
    line.starts_with("```") || line.starts_with("~~~")
}

fn is_list_start(line: &str) -> bool {
    let trimmed = line.trim_start();
    if trimmed.starts_with("- ") || trimmed.starts_with("* ") || trimmed.starts_with("+ ") {
        return true;
    }
    let mut chars = trimmed.chars().peekable();
    let mut digits = 0usize;
    while chars.next_if(|ch| ch.is_ascii_digit()).is_some() {
        digits += 1;
    }
    digits > 0 && chars.next() == Some('.') && chars.next() == Some(' ')
}

/// Changelog sources are often manually wrapped around 80 columns, while the
/// Milly editor treats every source newline as a paragraph break. Join wrapped
/// paragraph/list continuation lines while preserving blank lines, headings,
/// lists, tables, quotes, rules and fenced code blocks.
fn unwrap_soft_breaks(raw: &str) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut current: Option<String> = None;
    let mut fence: Option<&'static str> = None;
    let flush = |out: &mut Vec<String>, current: &mut Option<String>| {
        if let Some(line) = current.take() {
            out.push(line);
        }
    };
    for raw_line in raw.lines() {
        let line = raw_line.trim_end_matches('\r');
        let trimmed_end = line.trim_end();
        let trimmed = trimmed_end.trim_start();
        let hard_break = line.ends_with("  ") || trimmed_end.ends_with('\\');
        if let Some(marker) = fence {
            flush(&mut out, &mut current);
            out.push(trimmed_end.to_owned());
            if trimmed.starts_with(marker) {
                fence = None;
            }
            continue;
        }
        if is_fence(trimmed) {
            flush(&mut out, &mut current);
            fence = Some(if trimmed.starts_with("```") { "```" } else { "~~~" });
            out.push(trimmed_end.to_owned());
            continue;
        }
        if trimmed_end.is_empty() {
            flush(&mut out, &mut current);
            if out.last().is_some_and(|line| !line.is_empty()) {
                out.push(String::new());
            }
            continue;
        }
        if is_list_start(trimmed) {
            flush(&mut out, &mut current);
            current = Some(trimmed_end.to_owned());
            if hard_break {
                flush(&mut out, &mut current);
            }
            continue;
        }
        if trimmed.starts_with('#')
            || trimmed.starts_with('|')
            || trimmed.starts_with('>')
            || trimmed == "---"
            || trimmed.starts_with("--- ")
        {
            flush(&mut out, &mut current);
            out.push(trimmed_end.to_owned());
            continue;
        }
        match current.as_mut() {
            Some(line) => {
                line.push(' ');
                line.push_str(trimmed);
            }
            None => current = Some(trimmed.to_owned()),
        }
        if hard_break {
            flush(&mut out, &mut current);
        }
    }
    flush(&mut out, &mut current);
    while out.last().is_some_and(|line| line.is_empty()) {
        out.pop();
    }
    out.join("\n")
}

pub fn dialog(title: &str, markdown: &str, done_label: &str) -> (NewWidget<Modal>, WhatsNewIds) {
    let close = NewWidget::new(IconButton::new(icons::X, t("common.close")));
    let close_id = close.id();
    let head = header(title, Some(close));
    let editor = NewWidget::new(TextEditor::new(markdown).markdown().readonly().styled(style::reading_text))
        .with_class(style::FIELD);
    #[cfg(test)]
    let editor_id = editor.id();
    let content = NewWidget::new(
        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(editor),
    )
    .with_props(PropertySet::new().with(window_body_padding()));
    let body = NewWidget::new(ScrollArea::new(content).fill(true).announcing());
    let done = NewWidget::new(TextButton::new(done_label, Variant::Primary));
    let done_id = done.id();
    let footer = NewWidget::new(Flex::row().main_axis_alignment(MainAxisAlignment::End).with_fixed(done))
        .with_props(PropertySet::new().with(window_footer_padding()));
    let layer = Modal::new(card(head, body, footer), title, CardSize::Window(window_card_size), Role::Dialog, true);
    let ids = WhatsNewIds {
        layer: layer.id(),
        close: close_id,
        done: done_id,
        #[cfg(test)]
        editor: editor_id,
    };
    (layer, ids)
}

pub fn latest_title() -> String {
    t_with("whatsNew.titleVersion", &[("version", env!("CARGO_PKG_VERSION"))])
}

pub fn latest_markdown() -> String {
    latest_notes(CHANGELOG)
}

#[derive(Clone, Copy)]
pub struct WhatsNewIds {
    pub layer: WidgetId,
    close: WidgetId,
    done: WidgetId,
    #[cfg(test)]
    editor: WidgetId,
}

impl WhatsNewIds {
    #[cfg(test)]
    pub fn done_button(&self) -> WidgetId {
        self.done
    }

    #[cfg(test)]
    pub fn editor(&self) -> WidgetId {
        self.editor
    }

    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        super::dialog::close_answer(self.layer, self.close, self.done, id, action)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_latest_changelog_section_skips_deferred_items_and_is_localized() {
        let _lock = crate::i18n::locked("ru");
        let text = latest_notes(CHANGELOG);
        assert!(!text.contains("Deferred"), "planned items are not part of what's new: {text}");
        assert!(!text.contains("## ["), "the version heading is in the dialog title");
        assert!(text.contains("### Исправлено") || text.contains("### Изменено") || text.contains("### Добавлено"));
        let first_bullet = CHANGELOG
            .lines()
            .find(|line| line.starts_with("- "))
            .expect("the changelog has an entry");
        assert!(text.contains(first_bullet.trim()), "the current changelog content is present: {text}");
    }

    #[test]
    fn an_empty_unreleased_section_falls_back_to_the_next_section() {
        let _lock = crate::i18n::locked("en");
        let text = "## [Unreleased]\n\n## [0.4.1]\n\n### Added\n\n- Something new\n";
        assert_eq!(latest_notes(text), "### Added\n\n- Something new");
    }

    #[test]
    fn soft_wrapped_changelog_paragraphs_and_bullets_are_rejoined() {
        let _lock = crate::i18n::locked("en");
        let text = "## [1.0] - 2026-01-01\n\nFirst paragraph\nwrapped over three\nlines.\n\n### Fixed\n\n- First item\n  continues on a new line\n  and one more.\n- Second item\n  continues too.\n\n### Changed\n\n- Third item\n";
        assert_eq!(
            latest_notes(text),
            "First paragraph wrapped over three lines.\n\n### Fixed\n\n- First item continues on a new line and one more.\n- Second item continues too.\n\n### Changed\n\n- Third item"
        );
    }

    #[test]
    fn fenced_code_and_explicit_hard_breaks_keep_their_lines() {
        let _lock = crate::i18n::locked("en");
        let text = "## [1.0]\n\nLine one  \nline two\n\n```rust\nfn main() {\n    let x = 1;\n}\n```\n\n### Deferred\n\n- Later\n";
        let notes = latest_notes(text);
        assert!(notes.contains("Line one\nline two"), "hard break stays: {notes:?}");
        assert!(notes.contains("```rust\nfn main() {\n    let x = 1;\n}\n```"), "code block stays verbatim: {notes:?}");
        assert!(!notes.contains("Later"), "deferred notes stay hidden");
    }

    #[test]
    fn current_changelog_has_no_wrapped_continuation_lines_in_notes() {
        let _lock = crate::i18n::locked("en");
        let notes = latest_notes(CHANGELOG);
        let mut in_code = false;
        let mut previous_block = false;
        for line in notes.lines() {
            let trimmed = line.trim_start();
            if is_fence(trimmed) {
                in_code = !in_code;
                previous_block = false;
                continue;
            }
            if in_code || line.is_empty() || trimmed.starts_with('#') {
                previous_block = false;
                continue;
            }
            let starts_block = is_list_start(trimmed) || trimmed.starts_with('|') || trimmed.starts_with('>');
            assert!(
                !previous_block || starts_block,
                "wrapped continuation line leaked into notes: {line:?}"
            );
            previous_block = !starts_block;
        }
    }
}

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
    let mut out = String::new();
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
            out.push_str("### ");
            out.push_str(&local);
            out.push('\n');
        } else {
            out.push_str(line.trim_end());
            out.push('\n');
        }
    }
    out.trim().to_owned()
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
}

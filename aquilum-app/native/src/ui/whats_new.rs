use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, Widget, WidgetId};
use masonry::kurbo::Size;
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::Padding;
use masonry::widgets::Flex;

use super::dialog::{CardSize, DialogAnswer, Modal, card, header};
use super::editor::TextEditor;
use super::icons;
use super::scroll::ScrollArea;
use super::style;
use super::tokens::size;
use super::widgets::{IconButton, Pressed, TextButton, Variant};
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

fn card_size(room: Size) -> Size {
    let window = Size::new(room.width + size::SPACE_32, room.height + size::SPACE_32);
    if crate::interface::WidthClass::of(window.width) == crate::interface::WidthClass::Compact {
        return Size::new(window.width, (window.height * 0.88).min(room.height));
    }
    Size::new(
        room.width.min(window.width * 0.9).min(760.0),
        (window.height * 0.85).min(680.0).min(room.height),
    )
}

pub fn dialog(title: &str, markdown: &str, done_label: &str) -> (NewWidget<Modal>, WhatsNewIds) {
    let close = NewWidget::new(IconButton::new(icons::X, t("common.close")));
    let close_id = close.id();
    let head = header(title, Some(close));
    let editor = NewWidget::new(TextEditor::new(markdown).markdown().readonly().styled(style::reading_text));
    let content = NewWidget::new(
        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(editor),
    )
    .with_props(PropertySet::new().with(Padding {
        left: Length::px(size::SPACE_24),
        right: Length::px(size::SPACE_24),
        top: Length::px(size::SPACE_12),
        bottom: Length::px(size::SPACE_24),
    }));
    let body = NewWidget::new(ScrollArea::new(content).fill(true).announcing());
    let done = NewWidget::new(TextButton::new(done_label, Variant::Primary));
    let done_id = done.id();
    let footer = NewWidget::new(Flex::row().main_axis_alignment(MainAxisAlignment::End).with_fixed(done))
        .with_props(PropertySet::new().with(Padding::all(Length::px(size::DIALOG_PADDING))));
    let layer = Modal::new(card(head, body, footer), title, CardSize::Window(card_size), Role::Dialog, true);
    let ids = WhatsNewIds { layer: layer.id(), close: close_id, done: done_id };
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
}

impl WhatsNewIds {
    #[cfg(test)]
    pub fn done_button(&self) -> WidgetId {
        self.done
    }

    pub fn answer(&self, id: WidgetId, action: &ErasedAction) -> Option<DialogAnswer> {
        if let Some(answer) = super::dialog::layer_answer(self.layer, id, action) {
            return answer;
        }
        action.downcast_ref::<Pressed>()?;
        (id == self.close || id == self.done).then_some(DialogAnswer::Cancel)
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
        assert!(text.contains("Milly"), "the current changelog content is present");
    }

    #[test]
    fn an_empty_unreleased_section_falls_back_to_the_next_section() {
        let _lock = crate::i18n::locked("en");
        let text = "## [Unreleased]\n\n## [0.4.1]\n\n### Added\n\n- Something new\n";
        assert_eq!(latest_notes(text), "### Added\n\n- Something new");
    }
}

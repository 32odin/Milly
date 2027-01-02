use std::collections::BTreeSet;

use masonry::accesskit::Role;
use masonry::core::{ErasedAction, NewWidget, PropertySet, WidgetId};
use masonry::layout::Length;
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{Gap, Padding};
use masonry::widgets::Flex;

use super::{
    CardSize, DialogIds, Modal, card, header, window_body_padding, window_card_size,
    window_footer_padding,
};
use crate::i18n::{t, t_with};
use crate::ui::scroll::ScrollArea;
use crate::ui::settings::controls::{Changed, Switch};
use crate::ui::text::TextRole;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{Chip, ChipTone, Font, Label, Leading, Rule, TextButton, Variant};
use aquilum_core::mcp::{McpConfirmationRequest, McpDiffFragment, McpFileChangeKind, McpFileDiff};

/// Local review state for one pending MCP request: which fragments stay
/// accepted and which switches toggle them.
#[derive(Clone, Debug, PartialEq)]
pub struct McpReview {
    pub id: u64,
    accepted: BTreeSet<u64>,
    toggles: Vec<(WidgetId, u64)>,
    fragments: Vec<u64>,
}

impl McpReview {
    /// Review state for a binary confirmation without a diff panel.
    pub fn binary(id: u64) -> Self {
        Self {
            id,
            accepted: BTreeSet::new(),
            toggles: Vec::new(),
            fragments: Vec::new(),
        }
    }

    pub fn is_binary(&self) -> bool {
        self.fragments.is_empty()
    }

    #[cfg(test)]
    pub fn toggle_ids(&self) -> Vec<(WidgetId, u64)> {
        self.toggles.clone()
    }

    pub fn accepted(&self) -> Vec<u64> {
        self.fragments
            .iter()
            .copied()
            .filter(|id| self.accepted.contains(id))
            .collect()
    }

    pub fn all_accepted(&self) -> bool {
        self.accepted.len() == self.fragments.len()
    }

    pub fn any_accepted(&self) -> bool {
        !self.accepted.is_empty()
    }

    /// Update the selection from a fragment switch action; returns false for
    /// actions that belong to other controls.
    pub fn toggle(&mut self, id: WidgetId, action: &ErasedAction) -> bool {
        let Some((_, fragment)) = self.toggles.iter().find(|(widget, _)| *widget == id) else {
            return false;
        };
        let Some(Changed::Bool(on)) = action.downcast_ref::<Changed>() else {
            return false;
        };
        if *on {
            self.accepted.insert(*fragment);
        } else {
            self.accepted.remove(&fragment);
        }
        true
    }
}

/// Localized tool/workspace/files summary shown above the diff.
pub fn description(request: &McpConfirmationRequest) -> String {
    let files = if request.files.is_empty() {
        t("settings.mcp.noFiles")
    } else {
        request.files.join(", ")
    };
    let context = if request.context.trim().is_empty() {
        t("settings.mcp.noContext")
    } else {
        request.context.clone()
    };
    let mut text = t_with(
        "settings.mcp.confirmDescription",
        &[
            ("tool", &request.tool),
            ("files", &files),
            ("workspace", &context),
        ],
    );
    for (key, value) in &request.details {
        let value = if value.is_empty() { "—" } else { value };
        text.push_str(&format!("\n{}: {value}", t(&format!("settings.mcp.details.{key}"))));
    }
    text
}

/// Window-sized diff review panel with per-fragment switches.
pub fn dialog(request: &McpConfirmationRequest) -> (NewWidget<Modal>, DialogIds, McpReview) {
    let title = t("settings.mcp.reviewTitle");
    let head = header(&title, None::<NewWidget<Flex>>);
    let mut content = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    content = content.with_fixed(NewWidget::new(
        Label::role(&description(request), TextRole::Description).selectable(),
    ));
    let mut toggles = Vec::new();
    let mut fragment_ids = Vec::new();
    for (file_index, file) in request.changes.iter().enumerate() {
        if file_index > 0 {
            content = content.with_fixed(Rule::divider());
        }
        content = content.with_fixed(file_header(file));
        for (index, fragment) in file.fragments.iter().enumerate() {
            let label = fragment_label(index + 1, file.kind, fragment);
            let switch = Switch::new(true, &label);
            toggles.push((switch.id(), fragment.id));
            fragment_ids.push(fragment.id);
            let row = NewWidget::new(
                Flex::row()
                    .cross_axis_alignment(CrossAxisAlignment::Center)
                    .with_fixed(switch)
                    .with(NewWidget::new(Label::role(&label, TextRole::Label)), 1.0),
            )
            .with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_12))));
            content = content.with_fixed(row);
            content = content.with_fixed(fragment_lines(fragment));
        }
    }
    let content = NewWidget::new(content).with_props(
        PropertySet::new()
            .with(window_body_padding())
            .with(Gap::new(Length::px(size::SPACE_12))),
    );
    let body = NewWidget::new(ScrollArea::new(content).fill(true).announcing());
    let cancel = NewWidget::new(TextButton::new(t("common.cancel"), Variant::Ghost));
    let apply = NewWidget::new(TextButton::new(
        t("settings.mcp.reviewApply"),
        Variant::Danger,
    ));
    let (cancel_id, apply_id) = (cancel.id(), apply.id());
    let footer = NewWidget::new(
        Flex::row()
            .main_axis_alignment(MainAxisAlignment::End)
            .with_fixed(cancel)
            .with_fixed(apply),
    )
    .with_props(
        PropertySet::new()
            .with(window_footer_padding())
            .with(Gap::new(Length::px(size::DIALOG_GAP))),
    );
    let layer = Modal::new(
        card(head, body, footer),
        &title,
        CardSize::Window(window_card_size),
        Role::AlertDialog,
        false,
    );
    let ids = DialogIds::with(layer.id(), cancel_id, apply_id);
    let review = McpReview {
        id: request.id,
        accepted: fragment_ids.iter().copied().collect(),
        toggles,
        fragments: fragment_ids,
    };
    (layer, ids, review)
}

fn file_header(file: &McpFileDiff) -> NewWidget<Flex> {
    let (label, tone) = match file.kind {
        McpFileChangeKind::Modified => (t("settings.mcp.diffModified"), ChipTone::Neutral),
        McpFileChangeKind::Created => (t("settings.mcp.diffCreated"), ChipTone::Success),
        McpFileChangeKind::Deleted => (t("settings.mcp.diffDeleted"), ChipTone::Danger),
    };
    let path = NewWidget::new(Label::role(&file.path, TextRole::Label).weight(number::FONT_WEIGHT_UI_STRONG as f32).nowrap());
    let chip = Chip::badge(&label, tone);
    NewWidget::new(
        Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(path, 1.0)
            .with_fixed(chip),
    )
    .with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_8))))
}

fn fragment_label(index: usize, kind: McpFileChangeKind, fragment: &McpDiffFragment) -> String {
    let range = range_label(kind, fragment);
    t_with(
        "settings.mcp.diffFragment",
        &[("index", &index.to_string()), ("range", &range)],
    )
}

fn range_label(kind: McpFileChangeKind, fragment: &McpDiffFragment) -> String {
    if matches!(
        kind,
        McpFileChangeKind::Created | McpFileChangeKind::Deleted
    ) {
        return t("settings.mcp.diffWholeFile");
    }
    if fragment.old_lines == 0 {
        if fragment.old_start == 0 {
            return t("settings.mcp.diffInsertStart");
        }
        return t_with(
            "settings.mcp.diffInsertAfter",
            &[("line", &fragment.old_start.to_string())],
        );
    }
    if fragment.old_lines == 1 {
        return t_with(
            "settings.mcp.diffSingleLine",
            &[("line", &(fragment.old_start + 1).to_string())],
        );
    }
    t_with(
        "settings.mcp.diffRange",
        &[
            ("from", &(fragment.old_start + 1).to_string()),
            ("to", &(fragment.old_start + fragment.old_lines).to_string()),
        ],
    )
}

fn fragment_lines(fragment: &McpDiffFragment) -> NewWidget<Flex> {
    let mut column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    for line in &fragment.removed {
        column = column.with_fixed(diff_line(false, line));
    }
    for line in &fragment.added {
        column = column.with_fixed(diff_line(true, line));
    }
    NewWidget::new(column).with_props(PropertySet::new().with(Padding {
        left: Length::px(size::SPACE_24),
        right: Length::px(size::SPACE_8),
        top: Length::ZERO,
        bottom: Length::ZERO,
    }))
}

fn diff_line(added: bool, line: &str) -> NewWidget<Label> {
    let marker = if added { "+" } else { "-" };
    let body = if line.is_empty() { " " } else { line };
    let shown = format!("{marker} {body}");
    let label = Label::new(&shown, |t| t.editor_text)
        .font(Font::Editor)
        .leading(Leading::Editor);
    let label = if added {
        label.background(|t| t.bg_success_subtle)
    } else {
        label.background(|t| t.bg_danger_subtle)
    };
    NewWidget::new(label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use aquilum_core::mcp::{
        McpConfirmationRequest, McpDiffFragment, McpFileChangeKind, McpFileDiff,
    };

    fn request_with_two_fragments() -> McpConfirmationRequest {
        McpConfirmationRequest {
            id: 7,
            tool: "update_note".into(),
            context: "vault".into(),
            files: vec!["Заметка.md".into()],
            details: Vec::new(),
            at_ms: 1,
            changes: vec![McpFileDiff {
                path: "Заметка.md".into(),
                kind: McpFileChangeKind::Modified,
                fragments: vec![
                    McpDiffFragment {
                        id: 0,
                        old_start: 0,
                        old_lines: 1,
                        new_start: 0,
                        new_lines: 1,
                        removed: vec!["старое".into()],
                        added: vec!["новое".into()],
                    },
                    McpDiffFragment {
                        id: 1,
                        old_start: 4,
                        old_lines: 1,
                        new_start: 4,
                        new_lines: 1,
                        removed: vec!["другое".into()],
                        added: vec!["ДРУГОЕ".into()],
                    },
                ],
            }],
        }
    }

    #[test]
    fn a_review_starts_with_all_fragments_and_toggles_them() {
        let _theme = crate::ui::theme::test_lock();
        let (layer, ids, mut review) = dialog(&request_with_two_fragments());
        assert!(review.all_accepted());
        assert_eq!(review.accepted(), vec![0, 1]);
        let toggle = review.toggles[1].0;
        let off: ErasedAction = Box::new(Changed::Bool(false));
        let on: ErasedAction = Box::new(Changed::Bool(true));
        assert!(!review.toggle(ids.layer, &off));
        assert!(review.toggle(toggle, &off));
        assert!(!review.all_accepted());
        assert_eq!(review.accepted(), vec![0]);
        assert!(review.toggle(toggle, &on));
        assert!(review.all_accepted());
        assert_eq!(layer.id(), ids.layer);
        assert_eq!(review.id, 7);
    }

    #[test]
    fn fragment_labels_show_line_ranges_and_whole_file_kinds() {
        let _lock = crate::i18n::locked("en");
        let fragment = McpDiffFragment {
            id: 0,
            old_start: 2,
            old_lines: 2,
            new_start: 2,
            new_lines: 1,
            removed: Vec::new(),
            added: Vec::new(),
        };
        let label = fragment_label(1, McpFileChangeKind::Modified, &fragment);
        assert!(label.contains("lines 3–4"), "{label}");
        let created = fragment_label(2, McpFileChangeKind::Created, &fragment);
        assert!(created.contains("whole file"), "{created}");
    }
}

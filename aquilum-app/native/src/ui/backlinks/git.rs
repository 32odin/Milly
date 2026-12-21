use std::path::{Path, PathBuf};

use aquilum_core::git::{Commit, Status};
use masonry::core::{NewWidget, Widget, WidgetId};
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;

use super::{bar_padding, heading_label, heading_row, muted, notice, scrolled_column};
use crate::i18n::{t, t_with};
use crate::ui::tokens::size;
use crate::ui::widgets::{DocumentItem, TextButton, Variant, Wrap};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GitAction {
    Refresh,
    StageActive,
    StageAll,
    Commit,
    Pull,
    Push,
}

pub struct GitBody {
    pub rows: Vec<(WidgetId, PathBuf)>,
    pub actions: Vec<(WidgetId, GitAction)>,
}

pub struct GitModel<'a> {
    pub root: Option<&'a Path>,
    pub status: Option<&'a Result<Status, String>>,
    pub commits: Option<&'a Result<Vec<Commit>, String>>,
    pub active: Option<&'a str>,
    pub can_commit: bool,
    pub commit_message: bool,
}

fn action_row(buttons: Vec<NewWidget<dyn Widget>>) -> NewWidget<Flex> {
    heading_row(
        Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(Wrap::new(buttons, size::SPACE_6), 1.0),
    )
}

fn section(text: &str) -> NewWidget<Flex> {
    NewWidget::new(Flex::row().with(muted(text), 1.0)).with_props(bar_padding(size::SPACE_6))
}

pub fn git_body(model: GitModel<'_>) -> (NewWidget<dyn Widget>, GitBody) {
    let mut list = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch);
    list = list.with_fixed(heading_row(
        Flex::row().with(heading_label(&t("git.title")), 1.0),
    ));
    let mut actions = Vec::new();
    let mut buttons = Vec::new();
    let mut button = |label: String, action: GitAction| {
        let button = NewWidget::new(TextButton::new(label, Variant::Secondary));
        actions.push((button.id(), action));
        buttons.push(button.erased());
    };
    let status_ok = model.status.and_then(|status| status.as_ref().ok());
    let mut has_entries = false;
    let mut has_staged = false;
    let mut active_changed = false;
    if let Some(status) = status_ok {
        has_entries = !status.entries.is_empty();
        has_staged = status.entries.iter().any(|entry| entry.staged());
        active_changed = model
            .active
            .is_some_and(|active| status.entries.iter().any(|entry| entry.path == active));
    }
    button(t("git.refresh"), GitAction::Refresh);
    if status_ok.is_some() {
        if active_changed {
            button(t("git.stageActive"), GitAction::StageActive);
        }
        if has_entries {
            button(t("git.stageAll"), GitAction::StageAll);
        }
        if model.can_commit {
            button(t("git.commit"), GitAction::Commit);
        }
        button(t("git.pull"), GitAction::Pull);
        button(t("git.push"), GitAction::Push);
    }
    list = list.with_fixed(action_row(buttons));

    let mut rows = Vec::new();
    match (model.root, model.status) {
        (None, _) => list = list.with_fixed(notice(&t("git.noVault"))),
        (Some(root), Some(Ok(status))) => {
            let branch = if status.branch.is_empty() {
                t("git.branchUnknown")
            } else {
                t_with("git.branch", &[("branch", &status.branch)])
            };
            list = list.with_fixed(section(&branch));
            if status.entries.is_empty() {
                list = list.with_fixed(notice(&t("git.clean")));
            } else {
                list = list.with_fixed(section(&t("git.changed")));
                for entry in &status.entries {
                    let title = match &entry.original {
                        Some(original) => format!("{original} → {}", entry.path),
                        None => entry.path.clone(),
                    };
                    let counter = if entry.is_conflict() {
                        Some(format!("{} · {}", entry.code, t("git.conflict")))
                    } else {
                        Some(entry.code.clone())
                    };
                    let path = root.join(&entry.path);
                    if path.is_file() {
                        let item = DocumentItem::new(&title, counter);
                        rows.push((item.id(), path));
                        list = list.with_fixed(item);
                    } else {
                        list = list.with_fixed(DocumentItem::plain(&title, counter));
                    }
                }
                if has_staged && !model.commit_message {
                    list = list.with_fixed(notice(&t("git.commitHint")));
                }
            }
        }
        (Some(_), Some(Err(error))) => {
            list = list.with_fixed(notice(&t_with("git.statusError", &[("reason", error)])));
        }
        (Some(_), None) => list = list.with_fixed(notice(&t("git.loading"))),
    }

    list = list.with_fixed(section(&t("git.history")));
    match model.commits {
        Some(Ok(commits)) if commits.is_empty() => {
            list = list.with_fixed(notice(&t("git.noCommits")))
        }
        Some(Ok(commits)) => {
            for commit in commits {
                let meta = format!("{} · {} · {}", commit.short, commit.date, commit.author);
                list = list.with_fixed(DocumentItem::plain(&commit.subject, Some(meta)));
            }
        }
        Some(Err(error)) => {
            list = list.with_fixed(notice(&t_with("git.historyError", &[("reason", error)])));
        }
        None => {}
    }

    (scrolled_column(list), GitBody { rows, actions })
}

use std::path::{Path, PathBuf};
use std::sync::Arc;

use aquilum_core::git::{self, Commit, Journal, Status};
use aquilum_core::search::paths::{is_markdown, is_plain_text, slash_path, strip_root};
use masonry::app::RenderRoot;

use super::{App, GitEvent, Outcome, jobs};
use crate::links::Mode;
use crate::ui::backlinks::{self, GitAction, GitModel};
use crate::ui::widgets::Slot;

pub(super) struct GitPanelState {
    pub(super) root: Option<PathBuf>,
    pub(super) status: Option<Result<Status, String>>,
    pub(super) commits: Option<Result<Vec<Commit>, String>>,
    pub(super) active: Option<String>,
    pub(super) can_commit: bool,
    pub(super) commit_message: bool,
}

impl App {
    pub(in crate::app) fn load_git_panel(&mut self) {
        let root = self.tree.root().map(Path::to_path_buf);
        // Git runs commands from the vault's own config, so it needs the plugin,
        // which stays off until the vault is trusted.
        let root = root.filter(|_| self.plugin_enabled("milly.git"));
        let Some(root_path) = root.clone() else {
            self.git_panel = Some(GitPanelState {
                root: None,
                status: None,
                commits: None,
                active: None,
                can_commit: false,
                commit_message: false,
            });
            return;
        };
        let journal = Journal::new(&self.workspace.data_dir);
        let status = git::status(&root_path);
        let status_log = status.as_ref().map(Status::summary).map_err(Clone::clone);
        journal.record("status", &root_path, &status_log);
        let commits = git::history(&root_path, None, 20);
        let history_log = commits
            .as_ref()
            .map(|list| list.iter().map(Commit::line).collect::<Vec<_>>().join("\n"))
            .map_err(Clone::clone);
        journal.record("history", &root_path, &history_log);
        let active = self
            .note
            .as_ref()
            .and_then(|note| strip_root(&root_path, &note.path))
            .map(slash_path);
        let message = self
            .plugin_host
            .plugin_settings()
            .into_iter()
            .find(|setting| {
                setting.plugin == "milly.git" && setting.key == milly_plugin_git::COMMIT_MESSAGE_KEY
            })
            .and_then(|setting| match setting.value {
                milly_api::SettingValue::Text(text) => Some(text),
                _ => None,
            })
            .unwrap_or_default();
        let commit_message = !message.trim().is_empty();
        let has_staged = status
            .as_ref()
            .is_ok_and(|status| status.entries.iter().any(|entry| entry.staged()));
        self.git_panel = Some(GitPanelState {
            root,
            status: Some(status),
            commits: Some(commits),
            active,
            can_commit: commit_message && has_staged,
            commit_message,
        });
    }

    pub(super) fn render_git_panel(&mut self, root: &mut RenderRoot) {
        let Some(chrome) = &self.chrome else { return };
        self.panel_body = None;
        let model = match &self.git_panel {
            Some(state) => GitModel {
                root: state.root.as_deref(),
                status: state.status.as_ref(),
                commits: state.commits.as_ref(),
                active: state.active.as_deref(),
                can_commit: state.can_commit,
                commit_message: state.commit_message,
            },
            None => GitModel {
                root: None,
                status: None,
                commits: None,
                active: None,
                can_commit: false,
                commit_message: false,
            },
        };
        let (body, bindings) = backlinks::git_body(model);
        chrome
            .panel_parts
            .body
            .edit(root, |mut slot| Slot::set_child(&mut slot, body));
        self.git_body = Some(bindings);
    }

    pub(super) fn on_git_action(&mut self, root: &mut RenderRoot, action: GitAction) {
        let command = match action {
            GitAction::Refresh => None,
            GitAction::StageActive => Some("git.stage"),
            GitAction::StageAll => Some("git.stage_all"),
            GitAction::Commit => Some("git.commit"),
            GitAction::Pull | GitAction::Push => {
                self.start_git_sync(root, action);
                return;
            }
        };
        if let Some(command) = command {
            self.run_plugin_command_feedback(root, command);
        }
        if self.panel_mode() == Mode::Git && self.panel_visible() {
            self.load_git_panel();
        }
        self.render_panel(root);
    }

    fn start_git_sync(&mut self, root: &mut RenderRoot, action: GitAction) {
        let Some(repo) = self.tree.root().map(Path::to_path_buf) else {
            return;
        };
        let op = match action {
            GitAction::Pull => "pull",
            GitAction::Push => "push",
            _ => return,
        };
        let data_dir = self.workspace.data_dir.clone();
        let tx = self.git_tx.clone();
        let wake = Arc::clone(&self.workspace.wake);
        self.notify_info(root, format!("Git: {op} started"));
        self.own(jobs::deliver("git sync", tx, &wake, move || {
            let result = match op {
                "pull" => git::pull(&repo),
                _ => git::push(&repo),
            };
            let journal = Journal::new(&data_dir);
            journal.record(op, &repo, &result);
            Some(GitEvent::Finished { action: op, result })
        }));
    }

    pub(in crate::app) fn poll_git(&mut self, root: &mut RenderRoot) {
        let mut finished = false;
        while let Ok(event) = self.git_rx.try_recv() {
            finished = true;
            match event {
                GitEvent::Finished { action, result } => match result {
                    Ok(detail) => {
                        let detail = detail.trim();
                        let message = if detail.is_empty() {
                            format!("Git: {action} finished")
                        } else {
                            format!("Git: {action} finished: {detail}")
                        };
                        self.notify_info(root, message);
                    }
                    Err(error) => {
                        self.notify_error(root, format!("Git: {action} failed: {error}"));
                    }
                },
            }
        }
        if finished && self.panel_mode() == Mode::Git && self.panel_visible() {
            self.load_git_panel();
            self.render_panel(root);
        }
    }

    pub(super) fn open_git_row(
        &mut self,
        root: &mut RenderRoot,
        path: PathBuf,
        new_tab: bool,
    ) -> Outcome {
        if !path.is_file() {
            return Outcome::default();
        }
        let opens_tab = is_markdown(&path)
            || is_plain_text(&path)
            || path.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case("base") || extension.eq_ignore_ascii_case("canvas")
            })
            || crate::app::book::is_book(&path);
        if opens_tab {
            let title = self.open_at(root, path, new_tab, None);
            return Outcome {
                title,
                ..Outcome::default()
            };
        }
        crate::system::open(&path.to_string_lossy());
        Outcome::default()
    }
}

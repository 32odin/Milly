use super::*;
use crate::links::Mode;
use crate::ui::backlinks::GitAction;
use crate::ui::settings::schema::{Setter, Value};
use crate::ui::widgets::{ItemAction, Pressed};

fn run_git(root: &std::path::Path, args: &[&str]) -> bool {
    std::process::Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .status()
        .is_ok_and(|status| status.success())
}

fn setup_repo(h: &mut Harness) -> bool {
    let root = h.vault_root();
    if !run_git(&root, &["init", "-q"]) {
        return false;
    }
    let _ = run_git(&root, &["config", "user.name", "Milly Test"]);
    let _ = run_git(&root, &["config", "user.email", "milly@example.invalid"]);
    h.write_note("tracked.md", "first\n");
    assert!(run_git(&root, &["add", "--", "tracked.md"]));
    assert!(run_git(&root, &["commit", "-m", "Initial"]));
    std::fs::write(root.join("tracked.md"), "changed\n").unwrap();
    h.write_note("fresh.md", "new\n");
    true
}

fn set_git(h: &mut Harness, enabled: bool) {
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.git")
        .expect("git built-in");
    let effect = h
        .app
        .apply(Setter::PluginEnabled(index), Value::Bool(enabled));
    h.app.finish(&mut h.root, effect);
    h.deliver();
}

fn open_git_panel(h: &mut Harness) {
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("git");
    h.app.request_panel(&mut h.root);
    h.settle();
}

#[test]
fn git_panel_lists_changes_and_commits_and_stages_from_the_panel() {
    let mut h = Harness::new();
    assert!(
        !h.app.panel_modes().contains(&Mode::Git),
        "Git tab is hidden while the plugin is disabled"
    );
    if !setup_repo(&mut h) {
        eprintln!("skipping Git panel test: git is not available");
        return;
    }
    set_git(&mut h, true);
    assert!(h.app.panel_modes().contains(&Mode::Git));
    assert!(
        h.app.chrome.as_ref().is_some_and(|chrome| chrome
            .panel_parts
            .modes
            .iter()
            .any(|(_, mode)| *mode == Mode::Git)),
        "enabling the plugin exposes the Git tab"
    );

    let tracked = h.vault_root().join("tracked.md");
    let fresh = h.vault_root().join("fresh.md");
    h.open(tracked);
    open_git_panel(&mut h);
    let state = h.app.git_panel.as_ref().expect("git panel state");
    let status = state
        .status
        .as_ref()
        .and_then(|status| status.as_ref().ok())
        .expect("git status");
    assert!(
        status
            .entries
            .iter()
            .any(|entry| entry.path == "tracked.md")
    );
    assert!(status.entries.iter().any(|entry| entry.path == "fresh.md"));
    let commits = state
        .commits
        .as_ref()
        .and_then(|commits| commits.as_ref().ok())
        .expect("git commits");
    assert!(commits.iter().any(|commit| commit.subject == "Initial"));
    assert_eq!(state.active.as_deref(), Some("tracked.md"));

    let row = h
        .app
        .git_body
        .as_ref()
        .unwrap()
        .rows
        .iter()
        .find(|(_, path)| path == &fresh)
        .map(|(id, _)| *id)
        .expect("changed file row");
    h.act(row, ItemAction::Open { new_tab: false });
    h.parked();
    assert_eq!(
        h.app.note.as_ref().map(|note| note.path.clone()),
        Some(fresh)
    );

    let action = |h: &Harness, action: GitAction| {
        h.app
            .git_body
            .as_ref()
            .unwrap()
            .actions
            .iter()
            .find(|(_, candidate)| *candidate == action)
            .map(|(id, _)| *id)
    };
    let stage_all = action(&h, GitAction::StageAll).expect("stage all action");
    assert!(
        action(&h, GitAction::StageActive).is_some(),
        "active changed note can be staged"
    );
    assert!(
        action(&h, GitAction::Commit).is_none(),
        "commit is hidden without a message and staged changes"
    );
    h.act(stage_all, Pressed);
    let staged = h
        .app
        .git_panel
        .as_ref()
        .and_then(|state| state.status.as_ref())
        .and_then(|status| status.as_ref().ok())
        .expect("status after stage");
    assert!(
        staged.entries.iter().all(|entry| entry.staged()),
        "panel stages all changes"
    );
    assert!(
        action(&h, GitAction::Commit).is_none(),
        "staged changes without a commit message still hide commit"
    );

    let setting = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.git" && setting.key == "git.message")
        .expect("git commit message setting");
    let effect = h
        .app
        .apply(Setter::Plugin(setting), Value::Text("Panel commit".into()));
    h.app.finish(&mut h.root, effect);
    let refresh = action(&h, GitAction::Refresh).expect("refresh action");
    h.act(refresh, Pressed);
    let stage_all = action(&h, GitAction::StageAll)
        .expect("stage all remains available for the new setting file");
    h.act(stage_all, Pressed);
    let commit =
        action(&h, GitAction::Commit).expect("commit action with message and staged changes");
    h.act(commit, Pressed);
    let state = h.app.git_panel.as_ref().expect("git panel after commit");
    let status = state
        .status
        .as_ref()
        .and_then(|status| status.as_ref().ok())
        .expect("status after commit");
    assert!(
        status.entries.is_empty(),
        "commit leaves a clean tree: {:?}",
        status.entries
    );
    let commits = state
        .commits
        .as_ref()
        .and_then(|commits| commits.as_ref().ok())
        .expect("commits after commit");
    assert!(
        commits
            .iter()
            .any(|commit| commit.subject == "Panel commit")
    );

    set_git(&mut h, false);
    assert!(!h.app.panel_modes().contains(&Mode::Git));
    assert!(
        h.app.chrome.as_ref().is_some_and(|chrome| chrome
            .panel_parts
            .modes
            .iter()
            .all(|(_, mode)| *mode != Mode::Git)),
        "disabling the plugin removes the Git tab"
    );
}

#[test]
fn git_panel_without_a_repository_explains_the_error() {
    let mut h = Harness::new();
    set_git(&mut h, true);
    open_git_panel(&mut h);
    let state = h.app.git_panel.as_ref().expect("git panel state");
    assert!(state.status.as_ref().is_some_and(|status| status.is_err()));
    let actions = &h.app.git_body.as_ref().unwrap().actions;
    assert!(
        actions
            .iter()
            .any(|(_, action)| *action == GitAction::Refresh)
    );
    assert!(
        actions
            .iter()
            .all(|(_, action)| *action == GitAction::Refresh)
    );
}

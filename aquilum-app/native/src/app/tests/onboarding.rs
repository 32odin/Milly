use super::*;
use crate::interface::{OnboardingStep, Side};
use crate::links::Mode;
use crate::ui::new_tab::OnboardingIds;
use crate::ui::widgets::Pressed;

fn ids(h: &Harness) -> OnboardingIds {
    h.app.chrome.as_ref().unwrap().onboarding.expect("onboarding list should be visible")
}

fn shown_texts(h: &Harness) -> Vec<String> {
    let page = h.app.chrome.as_ref().unwrap().empty_page.id();
    texts(h.root.get_widget(page).unwrap())
}

fn progress(done: usize) -> String {
    let done = done.to_string();
    let total = OnboardingStep::ALL.len().to_string();
    crate::i18n::t_with("onboarding.progress", &[("done", &done), ("total", &total)])
}

fn assert_step_listed(shown: &[String], key: &str) {
    let title = crate::i18n::t(key);
    assert!(shown.iter().any(|line| line == &title), "missing {key}: {shown:?}");
}

#[test]
fn a_fresh_user_sees_five_onboarding_steps() {
    let h = Harness::new();
    let shown = shown_texts(&h);
    for key in [
        "onboarding.title",
        "onboarding.noteTitle",
        "onboarding.searchTitle",
        "onboarding.tagsTitle",
        "onboarding.graphTitle",
        "onboarding.pluginsTitle",
    ] {
        assert_step_listed(&shown, key);
    }
    assert!(shown.contains(&progress(0)), "missing progress: {shown:?}");
    assert!(!shown.contains(&crate::i18n::t("editor.newTabHint")), "plain empty state should be replaced while onboarding is shown");

    let chrome = h.app.chrome.as_ref().unwrap();
    let ids = chrome.onboarding.expect("fresh user should get onboarding");
    for id in [ids.hide, ids.search, ids.tags, ids.graph, ids.plugins, chrome.create_note, chrome.open_file] {
        assert!(h.root.has_widget(id), "onboarding action is missing");
    }
}

#[test]
fn onboarding_actions_open_views_and_mark_steps_done() {
    let mut h = Harness::new();
    let note = h.write_note("b.md", "own note");

    h.act(ids(&h).plugins, Pressed);
    assert_eq!(h.section(), Some(Section::Plugins));
    assert_ne!(h.app.interface.onboarding_steps() & OnboardingStep::Plugins.bit(), 0);
    h.escape();
    assert!(h.app.popup.is_none(), "settings should close with Escape");

    h.act(ids(&h).search, Pressed);
    assert!(matches!(h.app.popup, Some(Popup::Search(_))));
    assert_ne!(h.app.interface.onboarding_steps() & OnboardingStep::Search.bit(), 0);
    h.escape();
    assert!(h.app.popup.is_none(), "search should close with Escape");

    h.act(ids(&h).tags, Pressed);
    assert_eq!(h.app.panel_mode(), Mode::Tags);
    assert!(h.app.panel_visible(), "tags panel should open");
    assert_ne!(h.app.interface.onboarding_steps() & OnboardingStep::Tags.bit(), 0);

    h.act(ids(&h).graph, Pressed);
    assert_eq!(h.app.page(), crate::ui::Page::Graph);
    assert_ne!(h.app.interface.onboarding_steps() & OnboardingStep::Graph.bit(), 0);
    assert!(!h.app.interface.onboarding_done(), "four of five steps are done");

    assert!(h.open(note));
    assert!(h.app.interface.onboarding_done(), "opening a note finishes the list");
    assert_eq!(h.app.interface.onboarding_steps(), OnboardingStep::ALL_BITS);

    h.app.new_tab(&mut h.root);
    h.settle();
    assert!(h.app.chrome.as_ref().unwrap().onboarding.is_none());
    let shown = shown_texts(&h);
    assert!(shown.contains(&crate::i18n::t("editor.newTabTitle")), "plain empty state should return after completion: {shown:?}");
    assert!(!shown.contains(&crate::i18n::t("onboarding.title")));
}

#[test]
fn hiding_onboarding_leaves_the_plain_new_tab_and_persists() {
    let mut h = Harness::new();
    let hide = ids(&h).hide;
    h.act(hide, Pressed);
    assert!(h.app.interface.onboarding_done());
    assert!(h.app.chrome.as_ref().unwrap().onboarding.is_none());
    let shown = shown_texts(&h);
    assert!(shown.contains(&crate::i18n::t("editor.newTabTitle")));
    assert!(!shown.contains(&crate::i18n::t("onboarding.title")));
    crate::disk::wait();

    let mut restarted = h.restarted(1.0);
    restarted.app.new_tab(&mut restarted.root);
    restarted.settle();
    assert!(restarted.app.interface.onboarding_done());
    assert!(restarted.app.chrome.as_ref().unwrap().onboarding.is_none());
    let shown = shown_texts(&restarted);
    assert!(shown.contains(&crate::i18n::t("editor.newTabTitle")));
    assert!(!shown.contains(&crate::i18n::t("onboarding.title")));
}

#[test]
fn onboarding_tags_action_opens_the_drawer_on_compact_screens() {
    let mut h = super::adaptive::at_width(360.0);
    assert!(h.app.compact());
    let tags = ids(&h).tags;
    h.act(tags, Pressed);
    assert_eq!(h.app.interface.screen().drawer, Some(Side::Panel));
    assert_eq!(h.app.panel_mode(), Mode::Tags);
    assert!(h.app.panel_visible());
    assert_ne!(h.app.interface.onboarding_steps() & OnboardingStep::Tags.bit(), 0);
}

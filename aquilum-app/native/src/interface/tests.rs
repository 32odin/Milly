use super::{Interface, MAX_SCALE, OnboardingStep, SCALE_STEP};

#[test]
fn each_window_keeps_its_own_interface_state() {
    let dir = crate::test_dir::tempdir();
    let mut main = Interface::load(dir.path());
    assert!(main.set_scale(MAX_SCALE));
    crate::disk::wait();

    let mut second = Interface::load_keyed(dir.path(), "window-2");
    assert_eq!(second.scale(), MAX_SCALE, "a new window starts from the shared defaults");
    second.set_sidebar_open(false);
    assert!(second.set_scale(1.0));
    crate::disk::wait();

    let main = Interface::load(dir.path());
    assert_eq!(main.scale(), MAX_SCALE, "the second window did not overwrite the first");
    assert!(main.sidebar_open());
}

#[test]
fn bookmarks_toggle_persist_and_follow_renames() {
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    let path = dir.path().join("a.md");
    std::fs::write(&path, "").unwrap();

    assert!(interface.toggle_bookmark(&path));
    assert!(interface.is_bookmarked(&path));
    crate::disk::wait();
    let mut reloaded = Interface::load(dir.path());
    assert!(reloaded.is_bookmarked(&path), "закладка не сохранилась");

    let to = dir.path().join("b.md");
    std::fs::write(&to, "").unwrap();
    reloaded.move_metadata(&path, &to);
    assert!(reloaded.is_bookmarked(&to), "закладка не переехала");
    assert!(!reloaded.is_bookmarked(&path));
    assert!(!reloaded.toggle_bookmark(&to), "повторный клик снимает");
    assert!(!reloaded.is_bookmarked(&to));
}

#[test]
fn scale_is_rounded_clamped_and_persisted() {
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    assert_eq!(interface.scale(), 1.0);
    assert!(interface.set_scale(1.0 + SCALE_STEP * 3.0));
    assert_eq!(interface.scale(), 1.15);
    assert!(interface.set_scale(9.0));
    assert_eq!(interface.scale(), MAX_SCALE);
    assert!(!interface.set_scale(9.0));
    interface.set_sidebar_open(false);
    crate::disk::wait();
    let reloaded = Interface::load(dir.path());
    assert_eq!(reloaded.scale(), MAX_SCALE);
    assert!(!reloaded.sidebar_open());
}

#[test]
fn onboarding_is_enabled_only_without_existing_interface_state() {
    let fresh = crate::test_dir::tempdir();
    let fresh_interface = Interface::load(fresh.path());
    assert!(!fresh_interface.onboarding_done());
    assert_eq!(fresh_interface.onboarding_steps(), 0);

    let existing = crate::test_dir::tempdir();
    std::fs::write(existing.path().join("interface.json"), r#"{"scale":1.0}"#).unwrap();
    let existing_interface = Interface::load(existing.path());
    assert!(existing_interface.onboarding_done(), "upgraded interfaces keep the plain new tab");
    assert_eq!(existing_interface.onboarding_steps(), 0);
}

#[test]
fn onboarding_progress_persists_and_all_steps_finish_it() {
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    assert!(interface.mark_onboarding(OnboardingStep::Search));
    assert!(!interface.mark_onboarding(OnboardingStep::Search));
    assert_eq!(interface.onboarding_steps(), OnboardingStep::Search.bit());
    crate::disk::wait();

    let mut reloaded = Interface::load(dir.path());
    assert!(!reloaded.onboarding_done());
    assert_eq!(reloaded.onboarding_steps(), OnboardingStep::Search.bit());
    for (index, step) in [OnboardingStep::Note, OnboardingStep::Tags, OnboardingStep::Graph, OnboardingStep::Plugins].into_iter().enumerate() {
        assert!(reloaded.mark_onboarding(step));
        assert_eq!(reloaded.onboarding_done(), index == 3, "{step:?} should finish only the last step");
        assert!(!reloaded.mark_onboarding(step));
    }
    assert_eq!(reloaded.onboarding_steps(), OnboardingStep::ALL_BITS);
    crate::disk::wait();

    let done = Interface::load(dir.path());
    assert!(done.onboarding_done());
    assert_eq!(done.onboarding_steps(), OnboardingStep::ALL_BITS);
}

#[test]
fn hiding_onboarding_is_final() {
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    assert!(interface.finish_onboarding());
    assert!(!interface.finish_onboarding());
    assert!(!interface.mark_onboarding(OnboardingStep::Note));
    assert_eq!(interface.onboarding_steps(), 0);
    crate::disk::wait();

    let reloaded = Interface::load(dir.path());
    assert!(reloaded.onboarding_done());
}

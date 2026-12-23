use super::{Interface, MAX_SCALE, SCALE_STEP};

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
fn graph_node_positions_are_remembered_and_persisted() {
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    assert!(interface.graph_positions().is_empty());
    interface.remember_graph_positions([("a.md".to_owned(), [1.5, -2.25])]);
    interface.remember_graph_positions([("b.md".to_owned(), [3.0, 4.0])]);
    crate::disk::wait();
    let mut reloaded = Interface::load(dir.path());
    assert_eq!(reloaded.graph_positions().get("a.md"), Some(&[1.5, -2.25]));
    assert_eq!(reloaded.graph_positions().get("b.md"), Some(&[3.0, 4.0]));
    reloaded.remember_graph_positions([("a.md".to_owned(), [9.0, 8.0])]);
    crate::disk::wait();
    let mut reloaded = Interface::load(dir.path());
    assert_eq!(reloaded.graph_positions().get("a.md"), Some(&[9.0, 8.0]));
    assert_eq!(reloaded.graph_positions().get("b.md"), Some(&[3.0, 4.0]));
    reloaded.forget_graph_positions(["a.md"]);
    crate::disk::wait();
    let reloaded = Interface::load(dir.path());
    assert!(reloaded.graph_positions().get("a.md").is_none());
    assert_eq!(reloaded.graph_positions().get("b.md"), Some(&[3.0, 4.0]));
}

#[test]
fn focus_scope_is_off_by_default_and_persists() {
    use crate::ui::editor::FocusScope;
    let dir = crate::test_dir::tempdir();
    let mut interface = Interface::load(dir.path());
    assert_eq!(interface.focus_scope(), FocusScope::Off);
    interface.set_focus_scope(FocusScope::Sentence);
    crate::disk::wait();
    let reloaded = Interface::load(dir.path());
    assert_eq!(reloaded.focus_scope(), FocusScope::Sentence);
    interface.set_focus_scope(FocusScope::Off);
    crate::disk::wait();
    assert_eq!(Interface::load(dir.path()).focus_scope(), FocusScope::Off);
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

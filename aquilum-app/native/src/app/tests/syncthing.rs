use std::path::PathBuf;

use super::*;
use crate::ui::widgets::Pressed;

const COPY_NAME: &str = "Original.sync-conflict-20261227-123456-ABCDEFG.md";

fn pair() -> (Harness, PathBuf, PathBuf) {
    let h = Harness::new();
    let original = h.write_note("Original.md", "main");
    let copy = h.write_note(COPY_NAME, "conflict");
    (h, original, copy)
}

#[test]
fn syncthing_conflict_copy_is_marked_noticed_and_opens_from_the_notice() {
    let (mut h, _original, copy) = pair();
    h.app.tree.reload(&mut h.root);
    assert!(
        h.app.tree.conflict("Original.sync-conflict-20261227-123456-ABCDEFG"),
        "the conflict copy row carries a warning marker"
    );
    assert!(!h.app.tree.conflict("Original"));
    h.app.workspace.core.emit(aquilum_core::CoreEvent::WorkspaceRescanned);
    h.app.on_core_events(&mut h.root);
    h.settle();
    let Some(crate::app::notice::NoticeKey::Conflict { path, original }) = h.app.notices.head() else {
        panic!("the existing conflict copy raises a notice");
    };
    assert_eq!(path, &copy);
    assert_eq!(original, "Original.md");
    assert_eq!(h.app.tabs.active().path(), None, "the notice waits for the user");
    let open = h.app.notices.test_ids().open.expect("conflict notice has an open action");
    h.act(open, Pressed);
    h.deliver();
    h.parked();
    h.settle();
    assert_eq!(h.app.tabs.active().path(), Some(copy.as_path()));
    assert!(h.app.notices.head().is_none(), "opening the notice dismisses it");
}

#[test]
fn syncthing_banner_opens_the_original_in_a_new_tab() {
    let (mut h, original, copy) = pair();
    h.open(copy.clone());
    h.settle();
    let banner = h.app.conflict_banner_ids.expect("conflict copies show the banner");
    h.act(banner.open_original, Pressed);
    h.deliver();
    h.parked();
    h.settle();
    assert_eq!(h.app.tabs.active().path(), Some(original.as_path()));
    assert!(
        h.app.tabs.tabs().iter().any(|tab| tab.path() == Some(copy.as_path())),
        "the conflict copy tab stays open for comparison"
    );
}

#[test]
fn syncthing_banner_makes_the_copy_main_and_undo_restores_both() {
    let (mut h, original, copy) = pair();
    h.open(copy.clone());
    h.settle();
    let banner = h.app.conflict_banner_ids.expect("conflict copies show the banner");
    h.act(banner.keep_main, Pressed);
    crate::disk::wait();
    h.settle();
    assert_eq!(std::fs::read_to_string(&original).unwrap(), "conflict");
    assert!(!copy.exists(), "the resolved copy leaves the vault");
    assert_eq!(h.app.tabs.active().path(), Some(original.as_path()));
    assert!(!h.app.tabs.tabs().iter().any(|tab| tab.path() == Some(copy.as_path())));
    assert!(matches!(h.app.notices.head(), Some(crate::app::notice::NoticeKey::Undo { .. })));
    let undo = h.app.notices.test_ids().undo.expect("resolution has an undo action");
    h.act(undo, Pressed);
    crate::disk::wait();
    h.settle();
    assert_eq!(std::fs::read_to_string(&original).unwrap(), "main");
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "conflict");
}

#[test]
fn syncthing_banner_deletes_the_copy_and_undo_restores_it() {
    let (mut h, original, copy) = pair();
    h.open(copy.clone());
    h.settle();
    let banner = h.app.conflict_banner_ids.expect("conflict copies show the banner");
    h.act(banner.delete_copy, Pressed);
    crate::disk::wait();
    h.settle();
    assert!(!copy.exists());
    assert_eq!(std::fs::read_to_string(&original).unwrap(), "main");
    assert_eq!(h.app.tabs.active().path(), Some(original.as_path()));
    let undo = h.app.notices.test_ids().undo.expect("deleting a copy has an undo action");
    h.act(undo, Pressed);
    crate::disk::wait();
    h.settle();
    assert_eq!(std::fs::read_to_string(&copy).unwrap(), "conflict");
}

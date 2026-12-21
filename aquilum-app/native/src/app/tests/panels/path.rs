use super::*;
use crate::links::{Mode, Target};
use crate::ui::settings::schema::{Setter, Value};
use crate::ui::widgets::{ItemAction, Pressed};

fn enable_path(h: &mut Harness) {
    assert!(
        !h.config().ui.panel_tabs.iter().any(|key| key == "path"),
        "path tab is off by default"
    );
    let effect = h.app.apply(Setter::PanelTab("path"), Value::Bool(true));
    h.app.finish(&mut h.root, effect);
    h.settle();
    assert!(h.config().ui.panel_tabs.iter().any(|key| key == "path"));
    assert!(
        h.app
            .chrome
            .as_ref()
            .unwrap()
            .panel_parts
            .modes
            .iter()
            .any(|(_, mode)| *mode == Mode::Path),
        "enabled path tab appears in the panel header"
    );
}

#[test]
fn the_path_panel_lists_navigation_history_and_opens_entries() {
    let mut h = Harness::new();
    let a = h.write_note("A.md", "a");
    std::fs::create_dir_all(h.vault_root().join("Notes")).unwrap();
    let b = h.write_note("Notes/B.md", "b");
    let c = h.write_note("C.md", "c");
    h.open(a.clone());
    h.open(b.clone());
    h.open(c.clone());

    enable_path(&mut h);
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("path");
    h.app.request_panel(&mut h.root);
    let listing = h.app.listing.clone().expect("path listing is synchronous");
    let current = crate::i18n::t("backlinks.pathCurrent");
    let rows: Vec<_> = listing
        .items
        .iter()
        .map(|item| (item.title.as_str(), item.counter.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [("A", None), ("B", Some("Notes")), ("C", Some(current.as_str()))],
        "path rows keep navigation order and mark the current note"
    );
    assert!(matches!(&listing.items[0].target, Target::Note(path, None) if path == &a));
    assert!(matches!(&listing.items[1].target, Target::Note(path, None) if path == &b));

    let first = h.app.panel_body.as_ref().unwrap().items[0].0;
    h.act(first, ItemAction::Open { new_tab: false });
    assert_eq!(h.app.note.as_ref().map(|note| &note.path), Some(&a));
    let listing = h.app.listing.clone().expect("path listing after open");
    assert_eq!(
        listing
            .items
            .iter()
            .filter(|item| item.counter.as_deref() == Some(&crate::i18n::t("backlinks.pathCurrent")))
            .count(),
        1,
        "exactly one path row is marked as current"
    );
    assert!(matches!(
        listing.items.last().map(|item| &item.target),
        Some(Target::Note(path, None)) if path == &a
    ));

    h.app.navigate(&mut h.root, -1);
    h.parked();
    assert_eq!(h.app.note.as_ref().map(|note| &note.path), Some(&c));
    let listing = h.app.listing.clone().expect("path listing after back");
    assert!(
        listing
            .items
            .iter()
            .any(|item| matches!(&item.target, Target::Note(path, None) if path == &c) && item.counter.as_deref() == Some(&crate::i18n::t("backlinks.pathCurrent"))),
        "back navigation refreshes the current path row"
    );
}

#[test]
fn an_empty_path_panel_explains_that_there_is_no_history() {
    let mut h = Harness::new();
    enable_path(&mut h);
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("path");
    h.app.request_panel(&mut h.root);
    let listing = h.app.listing.clone().expect("path listing");
    assert!(listing.items.is_empty());
    assert_eq!(listing.notice.as_deref(), Some(crate::i18n::t("backlinks.pathEmpty").as_str()));
    let button = h
        .app
        .chrome
        .as_ref()
        .unwrap()
        .panel_parts
        .modes
        .iter()
        .find(|(_, mode)| *mode == Mode::Path)
        .unwrap()
        .0
        .id();
    h.send(button, Pressed);
    assert_eq!(h.app.panel_mode(), Mode::Path);
}

use super::*;
use crate::links::{Mode, Target};
use crate::ui::widgets::{ItemAction, Pressed};

#[test]
fn the_footnotes_panel_lists_definitions_and_jumps_to_them() {
    let mut h = Harness::new();
    let body = "Intro[^one] and[^two].\n\n[^one]: First note\n    with detail.\n\n```\n[^code]: hidden\n```\n\n[^two]: Second note\n";
    let note = h.write_note("a.md", body);
    h.open(note);
    h.app.interface.set_right_open(true);
    h.send(outline::mode_button(&h, Mode::Footnotes), Pressed);

    let listing = h.wait_listing();
    let rows: Vec<_> = listing
        .items
        .iter()
        .map(|item| (item.title.as_str(), item.counter.as_deref()))
        .collect();
    assert_eq!(
        rows,
        [
            ("First note with detail.", Some("[^one]")),
            ("Second note", Some("[^two]")),
        ]
    );
    let first = h.app.panel_body.as_ref().unwrap().items[0].0;
    h.act(first, ItemAction::Open { new_tab: false });
    assert_eq!(
        caret(&h),
        body.find("[^one]:").unwrap(),
        "the footnote row jumps to its definition"
    );
    assert!(matches!(listing.items[0].target, Target::Spot(_)));

    let original = h.app.listing.as_ref().unwrap().generation;
    h.replace_body(&format!("{body}\n[^three]: Added later\n"));
    let listing = h.wait_listing();
    assert!(
        listing.generation > original,
        "editing refreshes the footnotes panel"
    );
    assert!(
        listing
            .items
            .iter()
            .any(|item| item.counter.as_deref() == Some("[^three]"))
    );
}

#[test]
fn an_empty_footnotes_panel_explains_that_there_are_no_footnotes() {
    let mut h = Harness::new();
    let note = h.write_note("a.md", "Text without footnotes.\n");
    h.open(note);
    h.app.interface.set_right_open(true);
    h.app.interface.set_panel_mode("footnotes");
    h.app.request_panel(&mut h.root);
    let listing = h.wait_listing();
    assert!(listing.items.is_empty() && listing.notice.is_some());
}

use super::*;
use crate::links::{Mode, Target};
use crate::ui::settings::schema::{Setter, Value};
use crate::ui::widgets::{ItemAction, Pressed};

#[test]
fn the_figures_panel_lists_the_open_note_and_jumps_to_a_figure() {
    let mut h = Harness::new();
    assert!(!h.config().ui.panel_tabs.iter().any(|key| key == "figures"), "figures is off by default");
    let effect = h.app.apply(Setter::PanelTab("figures"), Value::Bool(true));
    h.app.finish(&mut h.root, effect);
    h.settle();
    let body = "Intro\n\n![First {#fig:one}](a.png)\n\nText\n\n![Second {#fig:two}](b.png)\n";
    let note = h.write_note("a.md", body);
    h.open(note);
    h.app.interface.set_right_open(true);
    h.send(outline::mode_button(&h, Mode::Figures), Pressed);

    let listing = h.wait_listing();
    let rows: Vec<_> = listing.items.iter().map(|item| (item.title.as_str(), item.counter.as_deref())).collect();
    assert_eq!(rows, [("First", None), ("Second", None)], "captions are listed without automatic numbers");

    let first = h.app.panel_body.as_ref().unwrap().items[0].0;
    h.act(first, ItemAction::Open { new_tab: false });
    assert_eq!(caret(&h), body.find("![First").unwrap(), "the row jumps to the image line");

    h.app.open_target(&mut h.root, Target::Wiki("#fig:two".into()), false);
    assert_eq!(caret(&h), body.find("![Second").unwrap(), "a reference jumps to its figure");
}

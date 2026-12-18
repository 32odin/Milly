use super::*;
use crate::ui::settings::schema::{Action, Section};
use crate::ui::settings::Binding;
use crate::ui::widgets::Pressed;

#[test]
fn settings_system_opens_whats_new_and_escape_closes_it() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::System);
    h.settle();
    let open = h.binding("the What's new button", |binding| {
        matches!(binding, Binding::Button(Action::WhatsNew))
    });
    h.send(open, Pressed);
    h.settle();
    h.snapshot("whats-new.png");
    let done = match &h.app.popup {
        Some(Popup::WhatsNew(ids)) => ids.done_button(),
        _ => panic!("What's new dialog did not open"),
    };
    h.send(done, Pressed);
    assert!(h.app.popup.is_none(), "the Done button closes What's new");

    h.app.open_whats_new(&mut h.root);
    assert!(matches!(h.app.popup, Some(Popup::WhatsNew(_))));
    h.escape();
    assert!(h.app.popup.is_none(), "Escape closes What's new");
}

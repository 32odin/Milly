use super::*;
use crate::ui::keymap::{self, Command, Scope};
use crate::ui::settings::Binding;
use crate::ui::settings::schema::{Action, Control, Section};
use crate::ui::widgets::Pressed;
use masonry::core::WidgetId;
use masonry::core::keyboard::{Key, Modifiers, NamedKey};

fn command_modifier() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::META
    } else {
        Modifiers::CONTROL
    }
}

fn shortcut_button(h: &Harness, key: &str) -> WidgetId {
    match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .bindings
            .iter()
            .find_map(|(id, binding)| match binding {
                Binding::Button(Action::ShortcutCapture(binding_key)) if binding_key == key => {
                    Some(*id)
                }
                _ => None,
            })
            .expect("shortcut capture button"),
        _ => panic!("settings are not open"),
    }
}

fn action_button(h: &Harness, wanted: Action) -> WidgetId {
    match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .bindings
            .iter()
            .find_map(|(id, binding)| match binding {
                Binding::Button(action) if *action == wanted => Some(*id),
                _ => None,
            })
            .expect("settings action button"),
        _ => panic!("settings are not open"),
    }
}

#[test]
fn shortcuts_can_be_captured_persisted_and_reset() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Shortcuts);
    h.settle();
    let _ = h.root.redraw();

    let key = "global/newNote";
    let button = shortcut_button(&h, key);
    h.send(button, Pressed);
    h.settle();
    assert_eq!(
        h.app.shortcut_capture.as_deref(),
        Some(key),
        "clicking a shortcut starts capture"
    );
    let _ = h.root.redraw();
    let capturing = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.bindings.values().any(|binding| {
            matches!(binding, Binding::Button(Action::ShortcutCapture(binding_key)) if binding_key == key)
        }),
        _ => false,
    };
    assert!(capturing);
    let row_capturing = crate::ui::settings::schema::blocks(Section::Shortcuts, &h.config(), &h.app.settings_context(Section::Shortcuts, None, 0))
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| matches!(&row.control, Control::Shortcut { binding, capturing: true, .. } if binding == key));
    assert!(
        row_capturing.is_some(),
        "the row switches to the capture hint"
    );

    let chord = Key::Character("k".into());
    let modifiers = command_modifier() | Modifiers::ALT;
    h.app
        .capture_shortcut_key(&mut h.root, &chord, modifiers)
        .expect("capture consumes the key");
    assert_eq!(
        h.config().ui.shortcuts.get(key).map(String::as_str),
        Some("action|alt|char:k")
    );
    assert_eq!(
        keymap::command(&[Scope::Global], &chord, modifiers),
        Some(Command::NewNote)
    );
    let control_n = Key::Character("n".into());
    assert_eq!(
        keymap::command(&[Scope::Global], &control_n, command_modifier()),
        None
    );
    assert!(h.app.shortcut_capture.is_none());

    let reset = action_button(&h, Action::ResetShortcut(key.to_owned()));
    h.send(reset, Pressed);
    h.settle();
    assert!(
        h.config().ui.shortcuts.is_empty(),
        "per-shortcut reset removes the override"
    );
    assert_eq!(
        keymap::command(&[Scope::Global], &control_n, command_modifier()),
        Some(Command::NewNote)
    );

    let button = shortcut_button(&h, key);
    h.send(button, Pressed);
    h.settle();
    h.app
        .capture_shortcut_key(&mut h.root, &chord, modifiers)
        .expect("capture consumes the key");
    let reset_all = action_button(&h, Action::ResetShortcuts);
    h.send(reset_all, Pressed);
    h.settle();
    assert!(
        h.config().ui.shortcuts.is_empty(),
        "reset all clears every override"
    );
    assert_eq!(
        keymap::command(&[Scope::Global], &control_n, command_modifier()),
        Some(Command::NewNote)
    );
}

#[test]
fn shortcut_capture_shows_the_pending_modifier_chord() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Shortcuts);
    h.settle();
    let key = "global/newNote";
    let button = shortcut_button(&h, key);
    h.send(button, Pressed);
    h.settle();

    let modifiers = command_modifier() | Modifiers::ALT;
    h.app.capture_shortcut_modifiers(&mut h.root, &modifiers);
    h.settle();
    let ctx = h.app.settings_context(Section::Shortcuts, None, 0);
    let prefix = keymap::modifiers_label(modifiers).expect("modifier label");
    assert_eq!(ctx.shortcut_pending.as_deref(), Some(prefix.as_str()));
    let expected = crate::i18n::t_with(
        "settings.shortcuts.capturingChord",
        &[("keys", &prefix)],
    );
    let row = crate::ui::settings::schema::blocks(Section::Shortcuts, &h.config(), &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| {
            matches!(
                &row.control,
                Control::Shortcut { binding, capturing: true, keys }
                    if binding == key && keys == &expected
            )
        });
    assert!(row.is_some(), "the capturing row shows the held chord prefix");

    h.app
        .capture_shortcut_modifiers(&mut h.root, &Modifiers::empty());
    h.settle();
    let ctx = h.app.settings_context(Section::Shortcuts, None, 0);
    assert_eq!(ctx.shortcut_pending, None);
    let waiting = crate::ui::settings::schema::blocks(Section::Shortcuts, &h.config(), &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| {
            matches!(
                &row.control,
                Control::Shortcut { binding, capturing: true, keys }
                    if binding == key && keys == &crate::i18n::t("settings.shortcuts.capturing")
            )
        });
    assert!(waiting.is_some(), "releasing modifiers restores the capture hint");
}

#[test]
fn shortcut_capture_cancels_on_escape_and_rejects_conflicts() {
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Shortcuts);
    h.settle();

    let key = "global/newNote";
    h.app.shortcut_capture = Some(key.to_owned());
    h.app.capture_shortcut_key(
        &mut h.root,
        &Key::Named(NamedKey::Escape),
        Modifiers::empty(),
    );
    assert!(h.app.shortcut_capture.is_none(), "Escape cancels capture");

    h.app.shortcut_capture = Some(key.to_owned());
    let duplicate = Key::Character("t".into());
    h.app
        .capture_shortcut_key(&mut h.root, &duplicate, command_modifier());
    assert_eq!(
        h.app.shortcut_capture.as_deref(),
        Some(key),
        "conflict keeps capture active"
    );
    assert!(
        h.config().ui.shortcuts.is_empty(),
        "conflicting chord is not saved"
    );
    assert_eq!(
        keymap::command(&[Scope::Global], &duplicate, command_modifier()),
        Some(Command::NewTab)
    );
}

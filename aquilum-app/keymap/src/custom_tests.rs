use std::collections::BTreeMap;

use masonry::core::keyboard::{Key, Modifiers, NamedKey};

use super::chord::Chord;
use super::{Command, Scope, command, conflict, entries_for, label, set_overrides};

fn command_modifier() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::META
    } else {
        Modifiers::CONTROL
    }
}

#[test]
fn chords_roundtrip_storage_and_capture() {
    let chord = Chord::parse("action|shift|char:k").expect("chord parses");
    assert_eq!(chord.storage(), "action|shift|char:k");
    assert_eq!(
        chord.label(),
        format!("{} + Shift + K", super::action_key())
    );

    let named =
        Chord::from_key(&Key::Named(NamedKey::ArrowDown), Modifiers::ALT).expect("named key");
    assert_eq!(named.storage(), "alt|named:ArrowDown");
    assert_eq!(Chord::parse(&named.storage()), Some(named));

    let function =
        Chord::from_key(&Key::Named(NamedKey::F5), Modifiers::empty()).expect("function key");
    assert_eq!(function.storage(), "named:F5");
    assert!(Chord::parse("named:Unknown").is_none());
    assert!(Chord::parse("action|char:ab").is_none());
    assert!(Chord::from_key(&Key::Named(NamedKey::Shift), Modifiers::SHIFT).is_none());
}

#[test]
fn custom_chords_replace_defaults_and_can_be_reset() {
    set_overrides([]);
    let control_n = Key::Character("n".into());
    let action = command_modifier();
    assert_eq!(
        command(&[Scope::Global], &control_n, action),
        Some(Command::NewNote)
    );

    set_overrides([("global/newNote", "action|alt|char:k")]);
    let custom_key = Key::Character("k".into());
    assert_eq!(
        command(&[Scope::Global], &custom_key, action | Modifiers::ALT),
        Some(Command::NewNote)
    );
    assert_eq!(command(&[Scope::Global], &control_n, action), None);
    assert_eq!(
        label(Scope::Global, Command::NewNote),
        format!("{} + Alt + K", super::action_key())
    );

    let mut overrides = BTreeMap::new();
    overrides.insert("global/newNote".to_owned(), "action|alt|char:k".to_owned());
    let entries = entries_for(&overrides);
    let row = entries
        .into_iter()
        .flat_map(|(_, rows)| rows)
        .find(|row| row.key == "global/newNote")
        .expect("shortcut row");
    assert_eq!(row.keys, format!("{} + Alt + K", super::action_key()));

    set_overrides([("global/newNote", "action|char:t")]);
    assert_eq!(
        conflict("global/newNote", &Chord::parse("action|char:t").unwrap()).map(|b| b.label),
        Some("newTab")
    );
    assert!(
        conflict(
            "global/newNote",
            &Chord::parse("action|alt|char:k").unwrap()
        )
        .is_none()
    );

    set_overrides([]);
    assert_eq!(
        command(&[Scope::Global], &control_n, action),
        Some(Command::NewNote)
    );
}

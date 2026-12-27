use masonry::core::keyboard::{Code, Key, Modifiers};

use super::chord::{Chord, Name, Shift};
use super::{BINDINGS, Command, Scope, command};

fn command_modifier() -> Modifiers {
    if cfg!(target_os = "macos") {
        Modifiers::META
    } else {
        Modifiers::CONTROL
    }
}

const WIDGETS: &[&[Scope]] = &[
    &[Scope::Files],
    &[Scope::Text, Scope::Editor, Scope::Navigation, Scope::Caret],
    &[Scope::Text, Scope::Navigation, Scope::Table, Scope::Caret],
    &[Scope::Image],
    &[Scope::Text, Scope::Image],
    &[Scope::List, Scope::Navigation],
    &[Scope::List],
    &[Scope::Find],
    &[Scope::Text, Scope::Reader],
    &[Scope::Viewer],
    &[Scope::Dialog],
    &[Scope::Slider],
    &[Scope::Choice],
    &[Scope::Number],
];

fn press(chord: &Chord) -> (Key, Modifiers) {
    let key = match chord.name {
        Name::Char(c) => Key::Character(c.to_string()),
        Name::Named(named) => Key::Named(named),
    };
    let mut modifiers = Modifiers::empty();
    if chord.action {
        modifiers |= command_modifier();
    }
    if chord.ctrl {
        modifiers |= Modifiers::CONTROL;
    }
    if chord.alt {
        modifiers |= Modifiers::ALT;
    }
    if chord.shift == Shift::Yes {
        modifiers |= Modifiers::SHIFT;
    }
    (key, modifiers)
}

#[test]
fn every_chord_runs_its_own_command_and_no_global_one_hides_a_field_key() {
    for scopes in [&[Scope::Global][..]].iter().chain(WIDGETS) {
        for binding in BINDINGS.iter().filter(|b| scopes.contains(&b.scope)) {
            for chord in binding
                .chords
                .iter()
                .chain(binding.hidden)
                .filter(|c| c.here())
            {
                let (key, modifiers) = press(chord);
                assert_eq!(
                    command(scopes, &key, modifiers),
                    Some(binding.command),
                    "{} в {scopes:?} перехвачено",
                    chord.label()
                );
                if !scopes.contains(&Scope::Global) {
                    assert_eq!(
                        command(&[Scope::Global], &key, modifiers),
                        None,
                        "глобальное сочетание прячет {}",
                        chord.label()
                    );
                }
            }
        }
    }
}

#[test]
fn ctrl_backquote_cycles_windows_on_any_layout() {
    let action = command_modifier();
    let physical = Key::Character("ё".into());
    let resolved = super::shortcut_key(physical, Code::Backquote, action);
    assert_eq!(resolved, Key::Character("`".into()));
    assert_eq!(
        command(&[Scope::Global], &resolved, action),
        Some(Command::NextWindow)
    );
    assert_eq!(
        command(&[Scope::Global], &resolved, action | Modifiers::SHIFT),
        Some(Command::PreviousWindow)
    );
}

#[test]
fn ctrl_e_switches_between_live_and_source_and_ctrl_shift_e_keeps_inline_code() {
    let action = command_modifier();
    let e = Key::Character("e".into());
    assert_eq!(
        command(&[Scope::Global], &e, action),
        Some(Command::ToggleSource)
    );
    assert_eq!(
        command(
            &[Scope::Text, Scope::Editor, Scope::Navigation, Scope::Caret],
            &e,
            action | Modifiers::SHIFT
        ),
        Some(Command::Code)
    );
    let r = Key::Character("r".into());
    assert_eq!(
        command(&[Scope::Global], &r, action | Modifiers::SHIFT),
        Some(Command::ToggleReading)
    );
    let p = Key::Character("p".into());
    assert_eq!(
        command(&[Scope::Global], &p, action),
        Some(Command::GotoAnything)
    );
    let h = Key::Character("h".into());
    assert_eq!(
        command(&[Scope::Global], &h, action),
        Some(Command::ReplaceInFolder)
    );
}

#[test]
fn ctrl_shift_p_opens_the_command_palette() {
    let action = command_modifier();
    let p = Key::Character("p".into());
    assert_eq!(
        command(&[Scope::Global], &p, action | Modifiers::SHIFT),
        Some(Command::CommandPalette)
    );
    assert_eq!(
        command(&[Scope::Global], &p, action),
        Some(Command::GotoAnything)
    );
}

#[test]
fn ctrl_slash_opens_the_shortcut_sheet() {
    let action = command_modifier();
    let slash = Key::Character("/".into());
    assert_eq!(
        command(&[Scope::Global], &slash, action),
        Some(Command::ShowShortcuts)
    );
}

#[test]
fn ctrl_shift_t_reopens_a_closed_tab() {
    let action = command_modifier();
    let t = Key::Character("t".into());
    assert_eq!(
        command(&[Scope::Global], &t, action | Modifiers::SHIFT),
        Some(Command::ReopenTab)
    );
    assert_eq!(command(&[Scope::Global], &t, action), Some(Command::NewTab));
}

#[test]
fn ctrl_comma_opens_settings_and_ctrl_shift_comma_finds_a_setting() {
    let action = command_modifier();
    let comma = Key::Character(",".into());
    assert_eq!(
        command(&[Scope::Global], &comma, action),
        Some(Command::OpenSettings)
    );
    assert_eq!(
        command(&[Scope::Global], &comma, action | Modifiers::SHIFT),
        Some(Command::FindSetting)
    );
    let physical = super::shortcut_key(
        Key::Character("<".into()),
        Code::Comma,
        action | Modifiers::SHIFT,
    );
    assert_eq!(physical, comma);
    assert_eq!(
        command(&[Scope::Global], &physical, action | Modifiers::SHIFT),
        Some(Command::FindSetting)
    );
}

#[test]
fn ctrl_shift_o_opens_a_file_and_ctrl_o_searches_the_base() {
    let action = command_modifier();
    let o = Key::Character("o".into());
    assert_eq!(
        command(&[Scope::Global], &o, action),
        Some(Command::QuickOpen)
    );
    assert_eq!(
        command(&[Scope::Global], &o, action | Modifiers::SHIFT),
        Some(Command::OpenFile)
    );
}

#[test]
fn latin_layout_shortcuts_use_the_letter_in_every_scope() {
    for scopes in [&[Scope::Global][..]].iter().chain(WIDGETS) {
        for binding in BINDINGS.iter().filter(|b| scopes.contains(&b.scope)) {
            for chord in
                binding.chords.iter().chain(binding.hidden).filter(|c| {
                    c.here() && matches!(c.name, Name::Char(c) if c.is_ascii_alphabetic())
                })
            {
                let (key, modifiers) = press(chord);
                let code = if chord.name == Name::Char('c') {
                    Code::KeyI
                } else {
                    Code::KeyC
                };
                let actual = super::shortcut_key(key.clone(), code, modifiers);
                assert_eq!(
                    actual,
                    key,
                    "{} in {scopes:?} changed with the physical key",
                    chord.label()
                );
                assert_eq!(command(scopes, &actual, modifiers), Some(binding.command));
            }
        }
    }
}

#[test]
fn non_latin_shortcuts_keep_working_without_affecting_typing_or_altgr() {
    use masonry::core::keyboard::NamedKey;
    let action = command_modifier();
    let key = Key::Character("с".into());
    let resolved = super::shortcut_key(key.clone(), Code::KeyC, action);
    assert_eq!(
        command(&[Scope::Text], &resolved, action),
        Some(Command::Copy)
    );
    assert_eq!(
        super::shortcut_key(key.clone(), Code::KeyC, Modifiers::empty()),
        key
    );
    assert_eq!(
        super::shortcut_key(key.clone(), Code::KeyC, action | Modifiers::ALT),
        key
    );
    for key in [
        Key::Character(";".into()),
        Key::Character("C".into()),
        Key::Named(NamedKey::Tab),
        Key::Named(NamedKey::Unidentified),
    ] {
        assert_eq!(super::shortcut_key(key.clone(), Code::KeyC, action), key);
    }
}

#[cfg(not(target_os = "macos"))]
#[test]
fn insert_and_delete_chords_work_like_ctrl_letters() {
    let named = |key| Key::Named(key);
    let letter = |c: &str| Key::Character(c.into());
    use masonry::core::keyboard::NamedKey;
    let text = |key: &Key, modifiers| command(&[Scope::Text], key, modifiers);
    assert_eq!(text(&letter("C"), Modifiers::CONTROL), Some(Command::Copy));
    assert_eq!(
        text(&named(NamedKey::Insert), Modifiers::CONTROL),
        Some(Command::Copy)
    );
    assert_eq!(
        text(&named(NamedKey::Insert), Modifiers::SHIFT),
        Some(Command::Paste)
    );
    assert_eq!(
        text(&named(NamedKey::Delete), Modifiers::SHIFT),
        Some(Command::Cut)
    );
    assert_eq!(text(&named(NamedKey::Delete), Modifiers::empty()), None);
    assert_eq!(
        text(&letter("c"), Modifiers::CONTROL | Modifiers::ALT),
        None,
        "AltGr не должен копировать"
    );
    assert_eq!(
        super::label(Scope::Text, Command::Copy),
        "Ctrl + C / Ctrl + Insert"
    );
    assert_eq!(
        super::label(Scope::Global, Command::FocusMode),
        "Ctrl + Shift + F"
    );
}

#[cfg(target_os = "macos")]
#[test]
fn mac_navigation_chords() {
    use masonry::core::keyboard::NamedKey;
    let named = |key| Key::Named(key);
    let editor = |key: &Key, modifiers| {
        command(
            &[Scope::Text, Scope::Editor, Scope::Navigation, Scope::Caret],
            key,
            modifiers,
        )
    };
    let meta = Modifiers::META;
    let alt = Modifiers::ALT;
    // ⌥←/→ — по словам
    assert_eq!(
        editor(&named(NamedKey::ArrowLeft), alt),
        Some(Command::WordLeft)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowRight), alt),
        Some(Command::WordRight)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowLeft), alt | Modifiers::SHIFT),
        Some(Command::WordLeft)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowRight), alt | Modifiers::SHIFT),
        Some(Command::WordRight)
    );
    // ⌘←/→ — начало/конец строки
    assert_eq!(
        editor(&named(NamedKey::ArrowLeft), meta),
        Some(Command::LineStart)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowRight), meta),
        Some(Command::LineEnd)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowLeft), meta | Modifiers::SHIFT),
        Some(Command::LineStart)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowRight), meta | Modifiers::SHIFT),
        Some(Command::LineEnd)
    );
    // ⌘↑/↓ — начало/конец заметки
    assert_eq!(
        editor(&named(NamedKey::ArrowUp), meta),
        Some(Command::DocumentStart)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowDown), meta),
        Some(Command::DocumentEnd)
    );
    assert_eq!(
        editor(&named(NamedKey::ArrowUp), meta | Modifiers::SHIFT),
        Some(Command::DocumentStart)
    );
    assert_eq!(
        editor(&named(NamedKey::Home), meta),
        Some(Command::DocumentStart)
    );
    assert_eq!(
        editor(&named(NamedKey::End), meta),
        Some(Command::DocumentEnd)
    );
    // ⌥⌫ — удалить слово, ⌘⌫ — удалить до начала строки
    assert_eq!(
        editor(&named(NamedKey::Backspace), alt),
        Some(Command::DeleteWord)
    );
    assert_eq!(
        editor(&named(NamedKey::Backspace), Modifiers::CONTROL),
        Some(Command::DeleteWord)
    );
    assert_eq!(
        editor(&named(NamedKey::Backspace), meta),
        Some(Command::LineDeleteBackward)
    );
    // ⌥⌦ — удалить слово вперёд
    assert_eq!(
        editor(&named(NamedKey::Delete), alt),
        Some(Command::DeleteWordForward)
    );
    assert_eq!(
        editor(&named(NamedKey::Delete), Modifiers::CONTROL),
        Some(Command::DeleteWordForward)
    );
    // ⌘ не заменяет Ctrl для переключения вкладок
    assert_eq!(
        command(&[Scope::Global], &named(NamedKey::Tab), Modifiers::CONTROL),
        Some(Command::NextTab)
    );
    assert_eq!(command(&[Scope::Global], &named(NamedKey::Tab), meta), None);
    // Подпись сочетаний на Mac
    assert_eq!(
        super::label(Scope::Global, Command::FocusMode),
        "⌘ + Shift + F"
    );
    assert_eq!(super::label(Scope::Navigation, Command::WordLeft), "⌥ + ←");
    assert_eq!(
        super::label(Scope::Navigation, Command::DocumentStart),
        "⌘ + ↑"
    );
}

#[test]
fn pending_modifier_labels_describe_the_held_chord_prefix() {
    assert_eq!(super::modifiers_label(Modifiers::empty()), None);
    let action = command_modifier();
    assert_eq!(
        super::modifiers_label(action),
        Some(super::action_key().to_owned())
    );
    let combo = super::modifiers_label(action | Modifiers::ALT | Modifiers::SHIFT).unwrap();
    assert!(combo.contains(super::action_key()), "{combo}");
    assert!(combo.contains("Shift"), "{combo}");
    assert_eq!(
        super::modifiers_label(Modifiers::SHIFT),
        Some("Shift".to_owned())
    );
}

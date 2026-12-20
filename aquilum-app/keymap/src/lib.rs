//! Milly keyboard, pointer and gesture command mapping.
//!
//! The crate owns the command table, chord matching, pointer/gesture helpers
//! and fling-adjacent gesture constants. It depends only on Masonry's input
//! types; widgets, host event routing, i18n and platform shell decisions stay
//! in `aquilum-native`.

mod chord;
#[cfg(test)]
mod custom_tests;
pub mod gesture;
pub mod pointer;
mod table;
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap};

use masonry::core::TextEvent;
use masonry::core::keyboard::{Code, Key, KeyState, Modifiers};

pub use chord::{Chord, action, action_key, extend, typing};
pub use gesture::Gesture;
pub use table::{BINDINGS, Binding};

thread_local! {
    /// Per-thread overrides keep app instances and parallel tests isolated.
    static OVERRIDES: RefCell<HashMap<String, Chord>> = RefCell::new(HashMap::new());
}

/// Install the user's shortcut overrides (binding key -> serialized chord).
pub fn set_overrides<'a>(entries: impl IntoIterator<Item = (&'a str, &'a str)>) {
    let parsed: HashMap<String, Chord> = entries
        .into_iter()
        .filter_map(|(key, value)| Some((key.to_owned(), Chord::parse(value)?)))
        .collect();
    OVERRIDES.with(|overrides| *overrides.borrow_mut() = parsed);
}

fn active_overrides() -> HashMap<String, Chord> {
    OVERRIDES.with(|overrides| overrides.borrow().clone())
}

fn chord_labels(binding: &'static Binding, overrides: &HashMap<String, Chord>) -> Vec<String> {
    match overrides.get(&binding.key()) {
        Some(chord) => chord.here().then(|| chord.label()).into_iter().collect(),
        None => binding
            .chords
            .iter()
            .filter(|c| c.here())
            .map(Chord::label)
            .collect(),
    }
}

/// One editable shortcut row in Settings.
pub struct ShortcutEntry {
    pub key: String,
    pub label: &'static str,
    pub keys: String,
}

/// Shortcut groups with custom chords applied from `overrides`.
pub fn entries_for(
    overrides: &BTreeMap<String, String>,
) -> Vec<(&'static str, Vec<ShortcutEntry>)> {
    let parsed: HashMap<String, Chord> = overrides
        .iter()
        .filter_map(|(key, value)| Some((key.clone(), Chord::parse(value)?)))
        .collect();
    let mut groups: Vec<(&'static str, Vec<ShortcutEntry>)> = Vec::new();
    for binding in BINDINGS {
        if binding.chords.is_empty() {
            continue;
        }
        let chords = chord_labels(binding, &parsed);
        if chords.is_empty() {
            continue;
        }
        let title = binding.scope.title();
        if groups.last().is_none_or(|(last, _)| *last != title) {
            groups.push((title, Vec::new()));
        }
        groups
            .last_mut()
            .expect("shortcut group")
            .1
            .push(ShortcutEntry {
                key: binding.key(),
                label: binding.label,
                keys: chords.join(" / "),
            });
    }
    groups
}

/// Return the binding whose key is already used by `chord` in the same scope.
pub fn conflict(binding_key: &str, chord: &Chord) -> Option<&'static Binding> {
    let binding = BINDINGS
        .iter()
        .find(|binding| binding.key() == binding_key)?;
    OVERRIDES.with(|cell| {
        let overrides = cell.borrow();
        BINDINGS
            .iter()
            .filter(|other| other.scope == binding.scope && other.key() != binding_key)
            .find(|other| {
                let custom = overrides.get(&other.key()).copied();
                custom.map_or_else(
                    || {
                        other
                            .chords
                            .iter()
                            .chain(other.hidden)
                            .any(|existing| chord.overlaps(existing))
                    },
                    |existing| {
                        chord.overlaps(&existing)
                            || other.hidden.iter().any(|hidden| chord.overlaps(hidden))
                    },
                )
            })
    })
}

/// Respect layout letters; retain physical shortcuts for non-Latin layouts.
pub fn shortcut_key(key: Key, code: Code, modifiers: Modifiers) -> Key {
    // The window cycle is physical on every layout: Cmd/Ctrl+` is the same key
    // on a Russian keyboard, where it types `ё`, and Shift gives `~`.
    if action(modifiers) && code == Code::Backquote {
        return Key::Character("`".into());
    }
    // Ctrl/Cmd+, and Ctrl/Cmd+Shift+, are physical so they also work on
    // non-Latin layouts and when Shift turns the logical key into `<`.
    if action(modifiers) && code == Code::Comma {
        return Key::Character(",".into());
    }
    const LETTERS: [Code; 26] = [
        Code::KeyA,
        Code::KeyB,
        Code::KeyC,
        Code::KeyD,
        Code::KeyE,
        Code::KeyF,
        Code::KeyG,
        Code::KeyH,
        Code::KeyI,
        Code::KeyJ,
        Code::KeyK,
        Code::KeyL,
        Code::KeyM,
        Code::KeyN,
        Code::KeyO,
        Code::KeyP,
        Code::KeyQ,
        Code::KeyR,
        Code::KeyS,
        Code::KeyT,
        Code::KeyU,
        Code::KeyV,
        Code::KeyW,
        Code::KeyX,
        Code::KeyY,
        Code::KeyZ,
    ];
    if action(modifiers)
        && !modifiers.alt()
        && matches!(&key, Key::Character(text) if !text.is_ascii())
        && let Some(index) = LETTERS.iter().position(|&letter| letter == code)
    {
        return Key::Character(char::from(b'a' + index as u8).to_string());
    }
    key
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Global,
    Files,
    Text,
    Editor,
    Navigation,
    Caret,
    Table,
    Image,
    List,
    Find,
    Reader,
    Viewer,
    Dialog,
    Slider,
    Choice,
    Number,
}

impl Scope {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Scope::Global => "global",
            Scope::Files => "fileTree",
            Scope::Text => "editing",
            Scope::Editor => "editor",
            Scope::Navigation => "navigation",
            Scope::Table => "tables",
            Scope::Image => "images",
            Scope::List => "searchWindow",
            Scope::Find => "pageSearchWindow",
            Scope::Reader => "reader",
            Scope::Viewer => "viewer",
            Scope::Dialog => "windows",
            Scope::Caret | Scope::Slider | Scope::Choice | Scope::Number => "controls",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    NewNote,
    NewTab,
    NewWindow,
    CloseTab,
    CloseWindow,
    NextWindow,
    PreviousWindow,
    NextTab,
    PreviousTab,
    Back,
    Forward,
    ContextMenu,
    QuickOpen,
    OpenFile,
    GotoAnything,
    ReplaceInFolder,
    RecentFiles,
    Templates,
    FindInNote,
    OpenSettings,
    FindSetting,
    FocusMode,
    WideMode,
    ToggleSource,
    ToggleReading,
    Dictate,
    DeleteFiles,
    UndoFiles,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    Copy,
    Cut,
    Paste,
    PastePlain,
    Undo,
    Redo,
    SelectAll,
    Bold,
    Italic,
    Strike,
    Code,
    Highlight,
    Indent,
    Outdent,
    LineBreak,
    WordLeft,
    WordRight,
    DocumentStart,
    DocumentEnd,
    PageUp,
    PageDown,
    ScrollLineUp,
    ScrollLineDown,
    DeleteWord,
    DeleteWordForward,
    LineDeleteBackward,
    CharLeft,
    CharRight,
    LineUp,
    LineDown,
    LineStart,
    LineEnd,
    DeleteBackward,
    DeleteForward,
    NewLine,
    NextCell,
    PreviousCell,
    CellBelow,
    ImageSource,
    ImageDelete,
    ListNext,
    ListPrevious,
    ListOpen,
    ListOpenInNewTab,
    ListCreate,
    FindNext,
    FindPrevious,
    NextPage,
    PreviousPage,
    PlayPause,
    Close,
    Confirm,
    Increase,
    Decrease,
    First,
    Last,
    #[cfg(not(feature = "installed"))]
    PaintFlashing,
    #[cfg(not(feature = "installed"))]
    LiveMetrics,
}

impl Command {
    pub fn repeats(self) -> bool {
        matches!(
            self,
            Command::ZoomIn
                | Command::ZoomOut
                | Command::NextTab
                | Command::PreviousTab
                | Command::Back
                | Command::Forward
        )
    }
}

pub fn command(scopes: &[Scope], key: &Key, modifiers: Modifiers) -> Option<Command> {
    OVERRIDES.with(|cell| {
        let overrides = cell.borrow();
        BINDINGS
            .iter()
            .filter(|binding| scopes.contains(&binding.scope))
            .find(|binding| {
                if let Some(custom) = overrides.get(&binding.key()) {
                    custom.matches(key, modifiers)
                        || binding
                            .hidden
                            .iter()
                            .any(|chord| chord.matches(key, modifiers))
                } else {
                    binding
                        .chords
                        .iter()
                        .chain(binding.hidden)
                        .any(|chord| chord.matches(key, modifiers))
                }
            })
            .map(|binding| binding.command)
    })
}

pub fn pressed(scopes: &[Scope], event: &TextEvent) -> Option<Command> {
    match event {
        TextEvent::Keyboard(key) if key.state == KeyState::Down => {
            command(scopes, &key.key, key.modifiers)
        }
        _ => None,
    }
}

pub fn closes(key: &Key, modifiers: Modifiers) -> bool {
    command(&[Scope::Dialog], key, modifiers) == Some(Command::Close)
}

pub fn gesture(scopes: &[Scope], gesture: Gesture) -> Option<Command> {
    BINDINGS
        .iter()
        .filter(|binding| scopes.contains(&binding.scope))
        .find(|binding| binding.gestures.contains(&gesture))
        .map(|binding| binding.command)
}

pub fn label(scope: Scope, command: Command) -> String {
    let overrides = active_overrides();
    BINDINGS
        .iter()
        .filter(|b| b.scope == scope && b.command == command)
        .map(|b| chord_labels(b, &overrides).join(" / "))
        .filter(|label| !label.is_empty())
        .collect::<Vec<_>>()
        .join(" / ")
}

pub fn groups() -> Vec<(&'static str, Vec<(&'static str, String)>)> {
    let overrides = active_overrides();
    let mut groups: Vec<(&'static str, Vec<(&'static str, String)>)> = Vec::new();
    for binding in BINDINGS {
        if binding.chords.is_empty() {
            continue;
        }
        let chords = chord_labels(binding, &overrides);
        if chords.is_empty() {
            continue;
        }
        let title = binding.scope.title();
        if groups.last().is_none_or(|(last, _)| *last != title) {
            groups.push((title, Vec::new()));
        }
        groups
            .last_mut()
            .expect("группа")
            .1
            .push((binding.label, chords.join(" / ")));
    }
    groups
}

pub fn cycle(current: usize, count: usize, forward: bool) -> usize {
    if count == 0 {
        0
    } else if forward {
        (current + 1) % count
    } else {
        (current + count - 1) % count
    }
}

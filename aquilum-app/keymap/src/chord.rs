use masonry::core::keyboard::{Key, Modifiers, NamedKey};

const MAC: bool = cfg!(target_os = "macos");

pub fn action_key() -> &'static str {
    if MAC { "⌘" } else { "Ctrl" }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Name {
    Char(char),
    Named(NamedKey),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shift {
    No,
    Yes,
    Any,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Os {
    All,
    Mac,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Chord {
    pub name: Name,
    pub action: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: Shift,
    pub os: Os,
}

pub const fn letter(c: char) -> Chord {
    Chord {
        name: Name::Char(c),
        action: false,
        ctrl: false,
        alt: false,
        shift: Shift::No,
        os: Os::All,
    }
}

pub const fn named(key: NamedKey) -> Chord {
    Chord {
        name: Name::Named(key),
        action: false,
        ctrl: false,
        alt: false,
        shift: Shift::No,
        os: Os::All,
    }
}

pub fn action(modifiers: Modifiers) -> bool {
    if MAC {
        modifiers.meta()
    } else {
        modifiers.ctrl()
    }
}

pub fn extend(modifiers: Modifiers) -> bool {
    modifiers.shift()
}

pub fn typing(modifiers: Modifiers) -> bool {
    !action(modifiers) || !MAC && modifiers.alt()
}

/// Label the modifiers currently held during shortcut capture, e.g.
/// `Ctrl + Alt`. Returns `None` when no chord modifier is pressed.
pub fn modifiers_label(modifiers: Modifiers) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    if action(modifiers) {
        parts.push(action_key().into());
    }
    if MAC && modifiers.ctrl() {
        parts.push("Ctrl".into());
    }
    if modifiers.alt() {
        parts.push(if MAC { "⌥" } else { "Alt" }.into());
    }
    if modifiers.shift() {
        parts.push("Shift".into());
    }
    (!parts.is_empty()).then(|| parts.join(" + "))
}

impl Chord {
    /// Stable text form stored in the user's settings (`action|shift|char:k`).
    pub fn storage(&self) -> String {
        let mut parts = Vec::new();
        if self.action {
            parts.push("action".to_owned());
        }
        if self.ctrl {
            parts.push("ctrl".to_owned());
        }
        if self.alt {
            parts.push("alt".to_owned());
        }
        match self.shift {
            Shift::Yes => parts.push("shift".to_owned()),
            Shift::Any => parts.push("any".to_owned()),
            Shift::No => {}
        }
        parts.push(match self.name {
            Name::Char(c) => format!("char:{c}"),
            Name::Named(key) => format!("named:{}", named_storage(key).unwrap_or("Unidentified")),
        });
        parts.join("|")
    }

    pub fn parse(text: &str) -> Option<Self> {
        let mut chord = Chord {
            name: Name::Char(' '),
            action: false,
            ctrl: false,
            alt: false,
            shift: Shift::No,
            os: Os::All,
        };
        let mut name = None;
        for part in text.split('|').filter(|part| !part.is_empty()) {
            match part {
                "action" => chord.action = true,
                "ctrl" => chord.ctrl = true,
                "alt" => chord.alt = true,
                "shift" => chord.shift = Shift::Yes,
                "any" => chord.shift = Shift::Any,
                other => {
                    if let Some(value) = other.strip_prefix("char:") {
                        let mut chars = value.chars();
                        let c = chars.next()?;
                        if chars.next().is_some() {
                            return None;
                        }
                        name = Some(Name::Char(c));
                    } else {
                        let key = other.strip_prefix("named:")?;
                        let key = named_from_storage(key)?;
                        name = Some(Name::Named(key));
                    }
                }
            }
        }
        chord.name = name?;
        Some(chord)
    }

    /// Build a chord from a keyboard event captured in Settings.
    pub fn from_key(key: &Key, modifiers: Modifiers) -> Option<Self> {
        let name = match key {
            Key::Character(text) => {
                let mut chars = text.chars();
                let c = chars.next()?;
                if chars.next().is_some() {
                    return None;
                }
                Name::Char(c.to_lowercase().next().unwrap_or(c))
            }
            Key::Named(named) => {
                named_storage(*named)?;
                Name::Named(*named)
            }
        };
        Some(Chord {
            name,
            action: action(modifiers),
            ctrl: MAC && modifiers.ctrl(),
            alt: modifiers.alt(),
            shift: if modifiers.shift() {
                Shift::Yes
            } else {
                Shift::No
            },
            os: Os::All,
        })
    }

    /// Whether two chords occupy the same key combination on this OS.
    pub fn overlaps(&self, other: &Chord) -> bool {
        let name = match (self.name, other.name) {
            (Name::Char(a), Name::Char(b)) => a.to_lowercase().next() == b.to_lowercase().next(),
            (Name::Named(a), Name::Named(b)) => a == b,
            _ => false,
        };
        let (ctrl_a, meta_a, ctrl_b, meta_b) = if MAC {
            (self.ctrl, self.action, other.ctrl, other.action)
        } else {
            (
                self.ctrl || self.action,
                false,
                other.ctrl || other.action,
                false,
            )
        };
        let shift = matches!(
            (self.shift, other.shift),
            (Shift::No, Shift::No) | (Shift::Yes, Shift::Yes) | (Shift::Any, _) | (_, Shift::Any)
        );
        name && shift && ctrl_a == ctrl_b && meta_a == meta_b && self.alt == other.alt
    }

    pub const fn action(self) -> Self {
        Chord {
            action: true,
            ..self
        }
    }

    pub const fn ctrl(self) -> Self {
        Chord { ctrl: true, ..self }
    }

    pub const fn alt(self) -> Self {
        Chord { alt: true, ..self }
    }

    pub const fn shift(self) -> Self {
        Chord {
            shift: Shift::Yes,
            ..self
        }
    }

    pub const fn any_shift(self) -> Self {
        Chord {
            shift: Shift::Any,
            ..self
        }
    }

    pub const fn only(self, os: Os) -> Self {
        Chord { os, ..self }
    }

    pub fn here(&self) -> bool {
        match self.os {
            Os::All => true,
            Os::Mac => MAC,
            Os::Other => !MAC,
        }
    }

    pub fn matches(&self, key: &Key, modifiers: Modifiers) -> bool {
        let name = match (self.name, key) {
            (Name::Char(c), Key::Character(text)) => {
                text.chars().eq(c.to_lowercase()) || text.chars().eq(c.to_uppercase())
            }
            (Name::Named(want), Key::Named(got)) => want == *got,
            _ => false,
        };
        let (ctrl, meta) = if MAC {
            (self.ctrl, self.action)
        } else {
            (self.ctrl || self.action, false)
        };
        let shift = match self.shift {
            Shift::No => !modifiers.shift(),
            Shift::Yes => modifiers.shift(),
            Shift::Any => true,
        };
        self.here()
            && name
            && shift
            && modifiers.ctrl() == ctrl
            && (!MAC || modifiers.meta() == meta)
            && modifiers.alt() == self.alt
    }

    pub fn label(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if self.action {
            parts.push(action_key().into());
        }
        if self.ctrl && (MAC || !self.action) {
            parts.push("Ctrl".into());
        }
        if self.alt {
            parts.push(if MAC { "⌥" } else { "Alt" }.into());
        }
        if self.shift == Shift::Yes {
            parts.push("Shift".into());
        }
        parts.push(match self.name {
            Name::Char(' ') => "Space".into(),
            Name::Char(c) => c.to_uppercase().collect(),
            Name::Named(key) => key_label(key).into(),
        });
        parts.join(" + ")
    }
}

fn named_storage(key: NamedKey) -> Option<&'static str> {
    Some(match key {
        NamedKey::Enter => "Enter",
        NamedKey::ArrowUp => "ArrowUp",
        NamedKey::ArrowDown => "ArrowDown",
        NamedKey::ArrowLeft => "ArrowLeft",
        NamedKey::ArrowRight => "ArrowRight",
        NamedKey::PageUp => "PageUp",
        NamedKey::PageDown => "PageDown",
        NamedKey::Escape => "Escape",
        NamedKey::Backspace => "Backspace",
        NamedKey::Delete => "Delete",
        NamedKey::Insert => "Insert",
        NamedKey::Home => "Home",
        NamedKey::End => "End",
        NamedKey::Tab => "Tab",
        NamedKey::F1 => "F1",
        NamedKey::F2 => "F2",
        NamedKey::F3 => "F3",
        NamedKey::F4 => "F4",
        NamedKey::F5 => "F5",
        NamedKey::F6 => "F6",
        NamedKey::F7 => "F7",
        NamedKey::F8 => "F8",
        NamedKey::F9 => "F9",
        NamedKey::F10 => "F10",
        NamedKey::F11 => "F11",
        NamedKey::F12 => "F12",
        _ => return None,
    })
}

fn named_from_storage(name: &str) -> Option<NamedKey> {
    Some(match name {
        "Enter" => NamedKey::Enter,
        "ArrowUp" => NamedKey::ArrowUp,
        "ArrowDown" => NamedKey::ArrowDown,
        "ArrowLeft" => NamedKey::ArrowLeft,
        "ArrowRight" => NamedKey::ArrowRight,
        "PageUp" => NamedKey::PageUp,
        "PageDown" => NamedKey::PageDown,
        "Escape" => NamedKey::Escape,
        "Backspace" => NamedKey::Backspace,
        "Delete" => NamedKey::Delete,
        "Insert" => NamedKey::Insert,
        "Home" => NamedKey::Home,
        "End" => NamedKey::End,
        "Tab" => NamedKey::Tab,
        "F1" => NamedKey::F1,
        "F2" => NamedKey::F2,
        "F3" => NamedKey::F3,
        "F4" => NamedKey::F4,
        "F5" => NamedKey::F5,
        "F6" => NamedKey::F6,
        "F7" => NamedKey::F7,
        "F8" => NamedKey::F8,
        "F9" => NamedKey::F9,
        "F10" => NamedKey::F10,
        "F11" => NamedKey::F11,
        "F12" => NamedKey::F12,
        _ => return None,
    })
}

fn key_label(key: NamedKey) -> &'static str {
    match key {
        NamedKey::Enter => "\u{21b5}",
        NamedKey::ArrowUp => "\u{2191}",
        NamedKey::ArrowDown => "\u{2193}",
        NamedKey::ArrowLeft => "\u{2190}",
        NamedKey::ArrowRight => "\u{2192}",
        NamedKey::PageUp => "PgUp",
        NamedKey::PageDown => "PgDn",
        NamedKey::Escape => "Esc",
        _ => named_storage(key).unwrap_or("?"),
    }
}

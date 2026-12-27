use super::*;
use crate::ui::keymap::{self, Command, Scope};

/// Windows delivers injected Unicode text (`KEYEVENTF_UNICODE`, used by layout
/// switchers such as Caramba/Punto to retype a corrected word) as `VK_PACKET`:
/// winit reports `Key::Unidentified` as the logical key and carries the actual
/// text in `KeyEvent::text`. Keep that text instead of dropping the keystroke.
fn typed_key(logical: &wk::Key, text: Option<&str>) -> Key {
    match logical {
        wk::Key::Named(named) => Key::Named(named.clone()),
        wk::Key::Character(s) => Key::Character(s.to_string()),
        wk::Key::Dead(_) => Key::Named(NamedKey::Dead),
        wk::Key::Unidentified(_) => match text.filter(|text| !text.is_empty()) {
            Some(text) => Key::Character(text.to_owned()),
            None => Key::Named(NamedKey::Unidentified),
        },
    }
}

/// Injected Unicode packets are always text input. Return the packet text so
/// the host can bypass shortcut/paste handling and clear stale modifier state.
fn injected_text<'a>(logical: &wk::Key, text: Option<&'a str>) -> Option<&'a str> {
    match logical {
        wk::Key::Unidentified(_) => text.filter(|text| !text.is_empty()),
        _ => None,
    }
}

fn injected_event(text: &str, state: KeyState, code: Code, location: Location) -> KeyboardEvent {
    KeyboardEvent {
        state,
        key: Key::Character(text.to_owned()),
        code,
        location,
        modifiers: masonry::core::keyboard::Modifiers::empty(),
        repeat: false,
        is_composing: false,
    }
}

impl WindowHost {
    pub(super) fn text_event(&mut self, event: TextEvent) {
        if let Some(root) = &mut self.root {
            root.handle_text_event(event);
        }
    }

    #[cfg(not(feature = "installed"))]
    fn debug_command(&mut self, command: Command) -> bool {
        match command {
            Command::PaintFlashing => {
                self.renderer.toggle_overlay();
                self.request_redraw();
            }
            Command::LiveMetrics => {
                self.metrics.toggle_live();
                self.show_title();
            }
            _ => return false,
        }
        true
    }

    fn shortcut(&mut self, key: &Key, repeat: bool) -> bool {
        let modifiers = self.modifiers;
        if let Some(root) = &mut self.root
            && let Some(outcome) = self.app.capture_shortcut_key(root, key, modifiers)
        {
            self.apply(outcome);
            return true;
        }
        let free = self.root.as_ref().is_some_and(|root| root.focused_widget().is_none());
        let command = keymap::command(if free { &[Scope::Global, Scope::Files] } else { &[Scope::Global] }, key, modifiers);
        #[cfg(not(feature = "installed"))]
        if command.is_some_and(|command| self.debug_command(command)) {
            return true;
        }
        let Some(root) = &mut self.root else { return false };
        if let Some(command) = command
            && (!repeat || command.repeats())
            && let Some(outcome) = self.app.command(root, command)
        {
            self.apply(outcome);
            return true;
        }
        if self.app.find_key(root, key, modifiers) {
            return true;
        }
        let outcome = self
            .app
            .search_key(root, key, modifiers)
            .or_else(|| self.app.files_key(root, key, modifiers))
            .or_else(|| self.app.palette_key(root, key, modifiers))
            .or_else(|| self.app.replace_key(root, key, modifiers))
            .or_else(|| self.app.templates_key(root, key, modifiers))
            .or_else(|| self.app.settings_key(root, key, modifiers))
            .or_else(|| self.app.menu_key(root, key, modifiers))
            .or_else(|| self.app.popup_menu_key(root, key, modifiers));
        let Some(outcome) = outcome else { return false };
        self.apply(outcome);
        true
    }

    pub(super) fn apply(&mut self, outcome: crate::app::Outcome) {
        if outcome.title {
            self.show_title();
        }
        if outcome.rescale {
            self.rescale();
            if let Some(root) = &mut self.root {
                self.app.scale_changed(root);
            }
        }
    }

    pub(super) fn keyboard(&mut self, event: winit::event::KeyEvent) {
        let injected = injected_text(&event.logical_key, event.text.as_deref()).map(str::to_owned);
        let key = typed_key(&event.logical_key, event.text.as_deref());
        let code = match event.physical_key {
            PhysicalKey::Code(code) => code,
            PhysicalKey::Unidentified(_) => Code::Unidentified,
        };
        let state = match event.state {
            ElementState::Pressed => KeyState::Down,
            ElementState::Released => KeyState::Up,
        };
        let location: Location = event.location;
        if let Some(text) = injected {
            self.text_event(TextEvent::Keyboard(injected_event(&text, state, code, location)));
            return;
        }
        let key = keymap::shortcut_key(key, code, self.modifiers);
        if state == KeyState::Down && self.shortcut(&key, event.repeat) {
            return;
        }
        if state == KeyState::Down
            && key == Key::Named(NamedKey::Tab)
            && let Some(root) = &mut self.root
            && self.app.trap_modal_tab(root, !self.modifiers.shift())
        {
            return;
        }
        if state == KeyState::Down
            && let Some(paste @ (Command::Paste | Command::PastePlain)) = keymap::command(&[Scope::Text], &key, self.modifiers)
            && let Some(root) = &mut self.root
            && self.app.paste(root, paste == Command::PastePlain)
        {
            return;
        }
        self.text_event(TextEvent::Keyboard(KeyboardEvent {
            state,
            key,
            code,
            location,
            modifiers: self.modifiers,
            repeat: event.repeat,
            is_composing: false,
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unidentified_keys_keep_their_injected_unicode_text() {
        let unidentified = wk::Key::Unidentified(wk::NativeKey::Windows(0xE7));
        assert_eq!(typed_key(&unidentified, Some("ж")), Key::Character("ж".into()));
        assert_eq!(typed_key(&unidentified, None), Key::Named(NamedKey::Unidentified));
        assert_eq!(typed_key(&wk::Key::Named(wk::NamedKey::Enter), Some("\r")), Key::Named(NamedKey::Enter));
        assert_eq!(typed_key(&wk::Key::Character("a".into()), Some("a")), Key::Character("a".into()));
    }

    #[test]
    fn injected_unicode_packets_bypass_shortcuts_and_stale_modifiers() {
        let packet = wk::Key::Unidentified(wk::NativeKey::Windows(0xE7));
        assert_eq!(injected_text(&packet, Some("привет")), Some("привет"));
        assert_eq!(injected_text(&packet, Some("")), None);
        assert_eq!(injected_text(&packet, None), None);
        assert_eq!(injected_text(&wk::Key::Character("a".into()), Some("a")), None);
        let event = injected_event("привет", KeyState::Down, Code::Unidentified, Location::Standard);
        assert_eq!(event.key, Key::Character("привет".into()));
        assert_eq!(event.modifiers, masonry::core::keyboard::Modifiers::empty());
        assert_eq!(event.state, KeyState::Down);
    }
}

//! Native adapter for the optional modal (Vim) engine (E5).

use std::ops::Range;

use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use milly_editor::vim::Buffer as VimBuffer;

use super::*;
use crate::ui::editor::TextAction;

fn vim_key(key: &Key, modifiers: Modifiers) -> Option<milly_editor::vim::VimKey> {
    use milly_editor::vim::VimKey;
    if modifiers.ctrl() && !modifiers.alt() {
        if let Key::Character(text) = key {
            let mut chars = text.chars();
            if let (Some(ch), None) = (chars.next(), chars.next()) {
                let lower = ch.to_ascii_lowercase();
                if lower == 'r' {
                    return Some(VimKey::Ctrl('r'));
                }
                if lower == '[' {
                    return Some(VimKey::Esc);
                }
            }
        }
        return None;
    }
    if modifiers.alt() || modifiers.meta() {
        return None;
    }
    match key {
        Key::Character(text) if !text.is_empty() => {
            let mut chars = text.chars();
            let first = chars.next()?;
            if chars.next().is_some() {
                return None;
            }
            Some(VimKey::Char(first))
        }
        Key::Named(NamedKey::Escape) => Some(VimKey::Esc),
        Key::Named(NamedKey::Enter) => Some(VimKey::Enter),
        Key::Named(NamedKey::Backspace) => Some(VimKey::Backspace),
        Key::Named(NamedKey::Delete) => Some(VimKey::Delete),
        Key::Named(NamedKey::Tab) => Some(VimKey::Tab),
        Key::Named(NamedKey::ArrowLeft) => Some(VimKey::Left),
        Key::Named(NamedKey::ArrowRight) => Some(VimKey::Right),
        Key::Named(NamedKey::ArrowUp) => Some(VimKey::Up),
        Key::Named(NamedKey::ArrowDown) => Some(VimKey::Down),
        Key::Named(NamedKey::Home) => Some(VimKey::Home),
        Key::Named(NamedKey::End) => Some(VimKey::End),
        Key::Named(NamedKey::PageUp) => Some(VimKey::PageUp),
        Key::Named(NamedKey::PageDown) => Some(VimKey::PageDown),
        _ => None,
    }
}

impl VimBuffer for TextEditor {
    fn text(&self) -> String {
        self.doc.whole()
    }

    fn cursor(&self) -> usize {
        self.focus
    }

    fn selection(&self) -> Range<usize> {
        TextEditor::selection(self)
    }

    fn set_cursor(&mut self, offset: usize) {
        let offset = self.doc.floor(offset.min(self.doc.len()));
        self.move_to((offset, Affinity::Downstream), false);
        self.column = None;
    }

    fn set_anchor_focus(&mut self, anchor: usize, focus: usize) {
        let len = self.doc.len();
        self.anchor = self.doc.floor(anchor.min(len));
        self.focus = self.doc.floor(focus.min(len));
        self.affinity = Affinity::Downstream;
        self.column = None;
    }

    fn replace(&mut self, range: Range<usize>, text: &str) {
        let len = self.doc.len();
        let start = self.doc.floor(range.start.min(len));
        let end = self.doc.floor(range.end.min(len).max(start));
        self.replace(start..end, text, Kind::Other);
    }

    fn undo(&mut self, redo: bool) -> bool {
        self.rewind(redo)
    }
}

impl TextEditor {
    pub(super) fn vim_keyboard(
        &mut self,
        ctx: &mut EventCtx<'_>,
        event: &masonry::core::keyboard::KeyboardEvent,
    ) -> bool {
        if self.vim.is_none() || self.single_line || self.readonly || self.relay.is_some() {
            return false;
        }
        let Some(key) = vim_key(&event.key, event.modifiers) else {
            return false;
        };
        let mut vim = self.vim.take().expect("checked above");
        let outcome = vim.feed(key, self);
        self.vim = Some(vim);
        if !outcome.handled {
            return false;
        }
        ctx.set_handled();
        self.close_suggest();
        if let Some(command) = outcome.command {
            ctx.submit_action::<TextAction>(TextAction::VimCommand(command));
        }
        if outcome.edited {
            self.follow_caret = true;
            self.changed(ctx);
        } else {
            self.refresh(ctx);
        }
        true
    }
}

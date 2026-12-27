//! Поиск по заметке: Ctrl+F открывает панель, Enter / Shift+Enter — к следующему и предыдущему
//! совпадению, Escape закрывает.

use masonry::app::RenderRoot;
use masonry::core::keyboard::{Key, Modifiers};
use crate::ui::keymap::{self, Command, Scope};
use masonry::core::{ErasedAction, WidgetId};
use crate::ui::editor::TextAction;

use super::App;
use crate::i18n::t;
use crate::ui::editor::TextEditor;
use crate::ui::search::Placeholder;
use crate::ui::widgets::{Pressed, Slot, TextButton};

impl App {
    pub fn open_find(&mut self, root: &mut RenderRoot) {
        let Some(ids) = &self.note_ids else { return };
        if self.find.is_none() {
            let (bar, find) = crate::ui::find::find_bar();
            ids.find.edit(root, |mut slot| Slot::set_child(&mut slot, bar));
            let selected = ids
                .body
                .get(root)
                .and_then(|body| body.inner().selected_text())
                .filter(|text| !text.is_empty() && !text.contains(['\n', '\r']));
            if let Some(query) = &selected {
                find.field.edit(root, |mut field| {
                    TextEditor::reset_text(&mut field, query);
                    TextEditor::select_everything(&mut field);
                });
                find.placeholder
                    .edit(root, |mut p| Placeholder::set_empty(&mut p, false));
                ids.body.edit(root, |mut body| {
                    TextEditor::find_with_mode(&mut body, query, find.regex);
                });
            }
            self.find = Some(find);
            if selected.is_some() {
                self.refresh_find_status(root);
            }
        }
        let field = self.find.as_ref().map(|f| f.field.id());
        root.focus_on(field);
    }

    pub(in crate::app) fn close_find(&mut self, root: &mut RenderRoot) {
        let (Some(_), Some(ids)) = (self.find.take(), &self.note_ids) else { return };
        ids.find.edit(root, |mut slot| Slot::clear(&mut slot));
        ids.body.edit(root, |mut body| TextEditor::find(&mut body, ""));
        root.focus_on(Some(ids.body.id()));
    }

    fn show_status(&self, root: &mut RenderRoot, status: crate::ui::editor::Status) {
        if let Some(find) = &self.find {
            let (text, paint) = if status.invalid {
                (t("editor.regexError"), crate::ui::text::TextRole::Error.paint())
            } else {
                let plus = if status.more { "+" } else { "" };
                (format!("{}/{}{}", status.current, status.total, plus), (|t| t.text_tertiary) as crate::ui::widgets::Paint)
            };
            find.counter.edit(root, |mut c| {
                crate::ui::widgets::Label::set_text(&mut c, &text);
                crate::ui::widgets::Label::set_paint(&mut c, paint);
            });
        }
    }

    fn refresh_find_status(&mut self, root: &mut RenderRoot) {
        let (Some(_), Some(ids)) = (&self.find, &self.note_ids) else { return };
        let status = ids.body.get(root).map(|body| body.inner().find_status_public());
        if let Some(status) = status {
            self.show_status(root, status);
        }
    }

    fn replacement(&self, root: &RenderRoot) -> String {
        self.find.as_ref().and_then(|find| find.replace.get(root).map(|field| field.inner().text())).unwrap_or_default()
    }

    fn replace_active(&mut self, root: &mut RenderRoot) {
        let replacement = self.replacement(root);
        let Some(ids) = &self.note_ids else { return };
        ids.body.edit(root, |mut body| TextEditor::find_replace_active(&mut body, &replacement));
        self.refresh_find_status(root);
    }

    fn replace_all(&mut self, root: &mut RenderRoot) {
        let replacement = self.replacement(root);
        let Some(ids) = &self.note_ids else { return };
        ids.body.edit(root, |mut body| TextEditor::find_replace_all(&mut body, &replacement));
        self.refresh_find_status(root);
    }

    pub(super) fn poll_find(&mut self, root: &mut RenderRoot) {
        let (Some(_), Some(ids)) = (&self.find, &self.note_ids) else { return };
        if let Some(status) = ids.body.edit(root, |mut body| TextEditor::poll_find(&mut body)).flatten() {
            self.show_status(root, status);
        }
    }

    fn find_step(&mut self, root: &mut RenderRoot, delta: isize) {
        let Some(ids) = &self.note_ids else { return };
        let Some((status, start)) = ids.body.edit(root, |mut body| TextEditor::find_step(&mut body, delta)) else { return };
        self.show_status(root, status);
        if let Some(byte) = start {
            self.reveal(root, byte, false);
        }
    }

    pub(super) fn on_find_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> bool {
        let Some(find) = &self.find else { return false };
        let (field, placeholder, prev, next, all, close) = (find.field.id(), find.placeholder, find.prev, find.next, find.all, find.close);
        let (replace, replace_placeholder, replace_button, replace_all) = (find.replace, find.replace_placeholder, find.replace_button, find.replace_all);
        let (regex_toggle, regex_mode) = (find.regex_toggle, find.regex);
        if id == field {
            if let Some(TextAction::Changed(query)) = action.downcast_ref::<TextAction>()
                && let Some(ids) = &self.note_ids
            {
                let status = ids.body.edit(root, |mut body| TextEditor::find_with_mode(&mut body, query, regex_mode)).unwrap_or_default();
                placeholder.edit(root, |mut p| Placeholder::set_empty(&mut p, query.is_empty()));
                self.show_status(root, status);
            }
            return true;
        }
        if id == replace.id() {
            if let Some(TextAction::Changed(text)) = action.downcast_ref::<TextAction>() {
                replace_placeholder.edit(root, |mut p| Placeholder::set_empty(&mut p, text.is_empty()));
            }
            return true;
        }
        if id == regex_toggle && action.downcast_ref::<Pressed>().is_some() {
            let query = find.field.get(root).map(|field| field.inner().text()).unwrap_or_default();
            let regex = !regex_mode;
            if let Some(find) = &mut self.find {
                find.regex = regex;
            }
            root.edit_widget(regex_toggle, |mut button| TextButton::set_pressed(&mut button.downcast(), regex));
            if let Some(ids) = &self.note_ids {
                let status = ids.body.edit(root, |mut body| TextEditor::find_with_mode(&mut body, &query, regex)).unwrap_or_default();
                self.show_status(root, status);
            }
            root.focus_on(Some(field));
            return true;
        }
        if action.downcast_ref::<Pressed>().is_none() || ![prev, next, all, close, replace_button, replace_all].contains(&id) {
            return false;
        }
        match id {
            _ if id == prev => self.find_step(root, -1),
            _ if id == next => self.find_step(root, 1),
            _ if id == all => {
                if let Some(ids) = &self.note_ids {
                    ids.body.edit(root, |mut body| TextEditor::find_show_all(&mut body));
                }
            }
            _ if id == replace_button => self.replace_active(root),
            _ if id == replace_all => self.replace_all(root),
            _ => self.close_find(root),
        }
        true
    }

    pub fn find_key(&mut self, root: &mut RenderRoot, key: &Key, modifiers: Modifiers) -> bool {
        let Some(find) = &self.find else { return false };
        let focus = root.focused_widget();
        let bar_focus = focus.is_some_and(|id| {
            [
                find.field.id(),
                find.replace.id(),
                find.regex_toggle,
                find.prev,
                find.next,
                find.all,
                find.close,
                find.replace_button,
                find.replace_all,
            ]
            .contains(&id)
        });
        let command = keymap::command(&[Scope::Find], key, modifiers);
        if bar_focus && command == Some(Command::Close) {
            self.close_find(root);
            return true;
        }
        if focus == Some(find.field.id()) {
            match command {
                Some(Command::FindNext) => self.find_step(root, 1),
                Some(Command::FindPrevious) => self.find_step(root, -1),
                _ => return false,
            }
            return true;
        }
        if focus == Some(find.replace.id()) {
            match command {
                Some(Command::FindNext) => {
                    self.replace_active(root);
                    return true;
                }
                Some(Command::FindPrevious) => {
                    self.find_step(root, -1);
                    return true;
                }
                _ => {}
            }
        }
        false
    }
}

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use crate::ui::editor::TextAction;

use super::super::editor_requests::FormatCommand;
use super::super::book::Picked;
use super::super::{App, Outcome, Popup};
use crate::ui::editor::{Mode, TextEditor};
use crate::ui::scroll::ScrollArea;
use crate::ui::note::{MetadataToggled, TitleAction, TitleField};
use crate::ui::widgets::Pressed;

impl App {
    pub(in crate::app) fn on_note_action(&mut self, root: &mut RenderRoot, id: WidgetId, action: &ErasedAction) -> Option<Outcome> {
        if let Some(err_ids) = &self.open_error_ids {
            if action.downcast_ref::<Pressed>().is_some() {
                if id == err_ids.retry {
                    self.show_active(root);
                    return Some(Outcome::default());
                }
                if id == err_ids.reveal {
                    if let Some((path, _)) = &self.open_error {
                        crate::system::reveal(path);
                    }
                    return Some(Outcome::default());
                }
                if id == err_ids.close {
                    let active = self.tabs.active_id();
                    self.tabs.close(active);
                    self.show_active(root);
                    return Some(Outcome { title: true, ..Outcome::default() });
                }
            }
        }

        if let Some(save_ids) = &self.save_error_ids {
            if action.downcast_ref::<Pressed>().is_some() && id == save_ids.retry {
                self.retry_save(root);
                return Some(Outcome::default());
            }
        }
        if let Some(banner) = self.conflict_banner_ids
            && action.downcast_ref::<Pressed>().is_some()
        {
            if id == banner.open_original {
                return Some(self.open_syncthing_original(root));
            }
            if id == banner.keep_main {
                return Some(self.keep_syncthing_conflict(root));
            }
            if id == banner.delete_copy {
                return Some(self.delete_syncthing_copy(root));
            }
        }

        if let Some(nav) = action.downcast_ref::<crate::ui::note::FocusNavAction>()
            && let Some((outline, minimap, scroll, body)) = self
                .note_ids
                .as_ref()
                .map(|ids| (ids.focus_nav.outline, ids.focus_nav.minimap, ids.scroll, ids.body.id()))
        {
            match *nav {
                crate::ui::note::FocusNavAction::Outline { start, end } if id == outline => {
                    self.jump_to_heading(root, start..end, true);
                    return Some(Outcome::default());
                }
                crate::ui::note::FocusNavAction::Minimap(fraction) if id == minimap => {
                    root.focus_on(Some(body));
                    scroll.edit(root, |mut area| ScrollArea::set_fraction(&mut area, fraction));
                    return Some(Outcome::default());
                }
                _ => {}
            }
        }
        let ids = self.note_ids.as_ref()?;
        if id == ids.scroll.id() {
            if let Some(scrolled) = action.downcast_ref::<crate::ui::scroll::Scrolled>() {
                self.note_scrolled(root, scrolled.0);
                self.capture_view(root);
                self.place_suggest(root);
                self.refresh_progress(root);
            }
            return Some(Outcome::default());
        }
        if id == ids.column.id() {
            if let Some(margin) = action.downcast_ref::<crate::ui::note::Margin>() {
                let body = ids.body;
                body.edit(root, |mut editor| TextEditor::margin(&mut editor, margin.at, margin.left));
                root.focus_on(Some(body.id()));
            }
            return Some(Outcome::default());
        }
        if id == ids.body.id() {
            if let Some(TextAction::VimCommand(command)) = action.downcast_ref::<TextAction>() {
                return Some(self.vim_command(root, command));
            }
            let (scroll, body) = (ids.scroll, ids.body);
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Page { down, extend }) => {
                    let (down, extend) = (*down, *extend);
                    let dy = scroll
                        .edit(root, |mut area| {
                            let step = area.widget.page();
                            ScrollArea::scroll_by(&mut area, if down { step } else { -step })
                        })
                        .unwrap_or(0.0);
                    body.edit(root, |mut editor| TextEditor::page(&mut editor, down, dy, extend));
                }
                Some(TextAction::Line { down }) => {
                    let line = if *down { crate::ui::keymap::gesture::WHEEL_LINE } else { -crate::ui::keymap::gesture::WHEEL_LINE };
                    scroll.edit(root, |mut area| ScrollArea::scroll_by(&mut area, line));
                }
                Some(TextAction::Edited(edits)) => self.body_edited(root, edits),
                Some(TextAction::Outside(edits)) => {
                    for (range, text) in edits {
                        self.replace_text(root, range.clone(), text);
                    }
                    self.refresh_hero(root);
                }
                _ => {}
            }
            return Some(Outcome::default());
        }
        if id == ids.title.id() {
            match action.downcast_ref::<TextAction>() {
                Some(TextAction::Changed(text)) => {
                    let empty = text.is_empty();
                    ids.title_box.edit(root, |mut field| TitleField::set_empty(&mut field, empty));
                }
                Some(TextAction::Entered(text)) => {
                    let text = text.clone();
                    self.commit_title(root, &text);
                    if let Some(body) = self.note_ids.as_ref().map(|ids| ids.body) {
                        self.keyboard = root.focus_on(Some(body.id()));
                        body.edit(root, |mut body| TextEditor::select_byte_range(&mut body, 0, 0));
                    }
                }
                _ => {}
            }
            return Some(Outcome::default());
        }
        if id == ids.title_box.id() && action.downcast_ref::<TitleAction>().is_some() {
            let title = ids.title;
            let text = title.get(root).map(|t| t.inner().text()).unwrap_or_default();
            self.commit_title(root, &text);
            return Some(Outcome::default());
        }
        if action.downcast_ref::<Pressed>().is_some() {
            if id == ids.back {
                return Some(self.navigate(root, -1));
            }
            if id == ids.forward {
                return Some(self.navigate(root, 1));
            }
            if id == ids.search || id == ids.capsule.search {
                self.open_find(root);
                return Some(Outcome::default());
            }
            if id == ids.bar.more {
                let trigger = root.get_widget(id).map_or(masonry::kurbo::Rect::ZERO, |w| w.ctx().bounding_box());
                self.open_note_actions_menu(root, trigger);
                return Some(Outcome::default());
            }
            let capsule = &ids.capsule;
            if id == capsule.desktop_focus {
                self.toggle_focus_mode(root);
                return Some(Outcome::default());
            }
            if id == capsule.live || id == capsule.desktop_live {
                self.set_editor_mode(root, Mode::Live);
                return Some(Outcome::default());
            }
            if id == capsule.source || id == capsule.desktop_source {
                self.set_editor_mode(root, Mode::Source);
                return Some(Outcome::default());
            }
            if id == capsule.reading || id == capsule.desktop_reading {
                self.set_editor_mode(root, Mode::Reading);
                return Some(Outcome::default());
            }
            if id == capsule.transfer {
                if let Some(path) = self.transferable_note() {
                    self.transfer_to_vault(root, path, crate::transfer::TransferMode::Copy);
                }
                return Some(Outcome::default());
            }
            let body = ids.body.id();
            if id == capsule.bold {
                self.format_command(root, body, FormatCommand::Bold);
                return Some(Outcome::default());
            }
            if id == capsule.italic {
                self.format_command(root, body, FormatCommand::Italic);
                return Some(Outcome::default());
            }
            if id == capsule.link {
                root.focus_on(Some(body));
                ids.body.edit(root, |mut editor| TextEditor::insert_note_link(&mut editor));
                return Some(Outcome::default());
            }
            if id == capsule.image {
                root.focus_on(Some(body));
                self.pick_image(Picked::NoteImage);
                return Some(Outcome::default());
            }
        }
        if action.downcast_ref::<MetadataToggled>().is_some() {
            self.toggle_metadata(root);
            return Some(Outcome::default());
        }
        None
    }

    pub(in crate::app) fn set_note_chrome_hidden(&mut self, root: &mut RenderRoot, hidden: bool) {
        let hidden = hidden && (self.compact() || crate::ui::platform::Platform::CURRENT.is_mobile());
        if self.note_chrome_hidden == hidden {
            return;
        }
        self.note_chrome_hidden = hidden;
        if hidden
            && let Some(Popup::TabsMenu { layer, .. }) = self.popup.take_if(|popup| matches!(popup, Popup::TabsMenu { .. }))
        {
            root.remove_layer(layer);
        }
        if let Some(chrome) = &self.chrome {
            chrome.titlebar_shown.edit(root, |mut slot| crate::ui::widgets::Slot::set_shown(&mut slot, !hidden));
        }
        let Some(ids) = &self.note_ids else { return };
        ids.top.edit(root, |mut slot| crate::ui::widgets::Slot::set_shown(&mut slot, !hidden));
        ids.capsule.set_hidden(root, hidden);
    }

    fn note_scrolled(&mut self, root: &mut RenderRoot, offset: f64) {
        let delta = offset - self.note_scroll;
        self.note_scroll = offset;
        if !(self.compact() || crate::ui::platform::Platform::CURRENT.is_mobile()) {
            self.set_note_chrome_hidden(root, false);
            return;
        }
        if offset <= 0.0 || delta < -1.5 {
            self.set_note_chrome_hidden(root, false);
        } else if delta > 1.5 {
            self.set_note_chrome_hidden(root, true);
        }
    }

    pub fn navigate(&mut self, root: &mut RenderRoot, delta: isize) -> Outcome {
        let Some(path) = self.navigation.step(delta) else { return Outcome::default() };
        if !path.is_file() {
            return Outcome::default();
        }
        self.tabs.open(path);
        self.show_active(root);
        if self.panel_mode() == crate::links::Mode::Path && self.panel_visible() {
            self.request_panel(root);
        }
        Outcome { title: true, ..Outcome::default() }
    }
}

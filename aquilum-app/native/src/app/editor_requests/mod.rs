pub mod menu;
pub mod suggest;

pub use menu::{EditorCommand, FormatCommand};

use masonry::app::RenderRoot;
use masonry::core::WidgetId;
use masonry::kurbo::{Axis, Point, Rect};

use super::{App, Popup, jobs};
use crate::ui::editor::resolve::Request;
use crate::ui::editor::TextEditor;
use crate::ui::menu::Menu;
use crate::ui::tokens::size;
use crate::ui::viewer::Viewer;
use crate::ui::widgets::beside;

impl App {
    pub(in crate::app) fn on_editor_request(&mut self, root: &mut RenderRoot, request: Request) -> bool {
        match request {
            Request::TableMenu { at, commands } => self.open_table_menu(root, at, commands),
            Request::Suggest(view) => self.show_suggest(root, view),
            Request::Commands { editor, caret, slash } => self.open_commands(root, editor, caret, slash),
            Request::Read { file, page } => self.open_reader(root, super::reader::Opening { file, page, quote: None }),
            Request::ToggleTask { target, line } => self.toggle_task_in_file(root, &target, line),
            Request::InboxMove { target, folder } => self.inbox_move(root, &target, &folder),
            Request::InboxTag { target, tag } => self.inbox_tag(root, &target, &tag),
            Request::InboxNew { folder } => self.inbox_new(root, &folder),
            Request::InboxUndo => self.inbox_undo(root),
            Request::CardReview { target, rating } => self.card_review(root, &target, &rating),
            Request::View(image, path) => {
                if let Some(path) = path.as_ref()
                    && super::preview::preview_kind(path) == Some(super::preview::PreviewKind::Image)
                    && self.open_at(root, path.clone(), true, None)
                {
                    return true;
                }
                let sharp = path.and_then(|p| std::fs::read(p).ok()).and_then(|bytes| crate::images::decode(&bytes));
                self.open_viewer(root, Viewer::image(sharp.unwrap_or(image)));
            }
            Request::Launch(file) => self.launch_file(root, &file),
            Request::Watch { video, editor } => {
                if super::preview::preview_kind(&video) == Some(super::preview::PreviewKind::Video)
                    && self.open_at(root, video.clone(), true, None)
                {
                    return true;
                }
                self.open_viewer(root, Viewer::video(video, editor));
            }
            Request::LinkTitle { editor, placeholder, url } => {
                jobs::deliver("заголовок ссылки", self.titles_tx.clone(), &self.workspace.wake, move || Some((editor, placeholder, aquilum_core::link_title::fetch::page_title(&url))));
            }
            Request::Open { target, wiki, new_tab } => {
                if !wiki && self.open_relative_link(root, &target, new_tab) {
                    return true;
                }
                let target = if wiki { crate::links::Target::Wiki(target) } else { crate::links::Target::Url(target) };
                return self.open_target(root, target, new_tab);
            }
        }
        false
    }

    pub(in crate::app) fn on_link_titles(&mut self, root: &mut RenderRoot) {
        while let Ok((editor, placeholder, title)) = self.titles_rx.try_recv() {
            root.edit_widget(editor, |mut w| TextEditor::resolve_link_title(&mut w.downcast(), &placeholder, &title));
        }
    }

    pub(in crate::app) fn toggle_task_in_file(&mut self, root: &mut RenderRoot, target: &str, line: usize) {
        let Some(path) = self.resolve_plugin_path(target, None) else { return };
        if self.change_note(root, &path, aquilum_core::history::Source::Me, |text| toggle_task_line(text, line))
            && let Some(embeds) = &self.embeds
        {
            embeds.forget_queries();
        }
    }

    pub(in crate::app) fn open_viewer(&mut self, root: &mut RenderRoot, viewer: masonry::core::NewWidget<Viewer>) {
        self.show_layer(root, viewer, Point::ORIGIN, |layer| Popup::Viewer { layer });
    }

    /// Preview an attachment (image or video) in the in-app viewer. Returns
    /// false for files the viewer cannot show, so callers can fall back to the
    /// OS handler.
    pub(in crate::app) fn open_attachment_preview(&mut self, root: &mut RenderRoot, path: &std::path::Path) -> bool {
        use crate::images::MediaKind;
        match crate::images::kind(&path.to_string_lossy()) {
            Some(MediaKind::Image) => {
                let Some(image) = crate::images::load(path) else { return false };
                self.open_viewer(root, Viewer::image(image));
                true
            }
            Some(MediaKind::Video) if path.is_file() => {
                let Some(owner) = self.chrome.as_ref().map(|chrome| chrome.pages.id()) else { return false };
                self.open_viewer(root, Viewer::video(path.to_path_buf(), owner));
                true
            }
            _ => false,
        }
    }

    pub(in crate::app) fn show_layer(&mut self, root: &mut RenderRoot, widget: masonry::core::NewWidget<impl masonry::core::Widget + ?Sized>, at: Point, popup: impl FnOnce(WidgetId) -> Popup) {
        let layer = widget.id();
        root.add_layer(widget, at);
        root.focus_on(Some(layer));
        self.popup = Some(popup(layer));
    }

    pub(in crate::app) fn show_menu(&mut self, root: &mut RenderRoot, menu: masonry::core::NewWidget<Menu>, trigger: Rect, popup: impl FnOnce(WidgetId) -> Popup) {
        let layer = menu.id();
        self.show_layer(root, menu, Point::ZERO, popup);
        self.place_layer(root, layer, trigger);
    }

    pub(in crate::app) fn place_layer(&self, root: &mut RenderRoot, layer: WidgetId, trigger: Rect) {
        self.place_directional_layer(root, layer, trigger, Axis::Vertical);
    }

    /// Place a flyout menu beside its parent menu (right, or left when the
    /// right edge has no room).
    pub(in crate::app) fn place_side_layer(&self, root: &mut RenderRoot, layer: WidgetId, trigger: Rect) {
        self.place_directional_layer(root, layer, trigger, Axis::Horizontal);
    }

    fn place_directional_layer(&self, root: &mut RenderRoot, layer: WidgetId, trigger: Rect, axis: Axis) {
        let wanted = root.get_widget(layer).map(|w| w.downcast::<Menu>().map_or_else(|| w.ctx().bounding_box().size(), |menu| menu.inner().wanted()));
        if let Some(wanted) = wanted {
            let room = self.room();
            let (at, fitted) = beside(trigger, wanted, room, axis, false);
            let max_height = if axis == Axis::Vertical { fitted } else { (room.height() - 2.0 * size::SPACE_8).max(0.0) };
            root.edit_widget(layer, |mut w| {
                if let Some(mut menu) = w.try_downcast::<Menu>() {
                    Menu::set_max_height(&mut menu, max_height);
                    Menu::set_room(&mut menu, room - at.to_vec2(), trigger);
                }
            });
            root.reposition_layer(layer, at);
        }
    }

    pub(in crate::app) fn replace_menu(&self, root: &mut RenderRoot) {
        self.place_suggest(root);
        let (Some(Popup::FileMenu { layer, .. }) | Some(Popup::Menu { layer, .. })) = &self.popup else { return };
        let trigger = root.get_widget(*layer).and_then(|w| w.downcast::<Menu>()?.inner().trigger());
        if let Some(trigger) = trigger {
            self.place_layer(root, *layer, trigger);
        }
    }
}

fn toggle_task_line(text: &dyn aquilum_core::text::content::Content, line: usize) -> super::note_page::text::Change {
    let index = line.checked_sub(1)?;
    let mut pages = aquilum_core::search::pages::Pages::of(text);
    while let Some(page) = pages.next().ok()? {
        let mut at = page.start;
        for (number, current) in (page.start_line..).zip(page.text.split_inclusive('\n')) {
            let current = current.strip_suffix('\n').unwrap_or(current);
            if number == index {
                return Some((at..at + current.len(), aquilum_core::markdown::list::toggle_task(current)?));
            }
            at += current.len() + 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    #[test]
    fn toggles_task_lines() {
        let toggled = |text: &str, line| {
            let mut rope = crop::Rope::from(text);
            let (range, insert) = super::toggle_task_line(&crate::rope::Text(&rope), line)?;
            rope.replace(range, &insert);
            Some(rope.to_string())
        };
        assert_eq!(toggled("a\n- [ ] дело", 2).as_deref(), Some("a\n- [x] дело"));
        assert_eq!(toggled("\t1. [x] b", 1).as_deref(), Some("\t1. [ ] b"));
        assert_eq!(toggled("просто текст", 1), None);
    }
}

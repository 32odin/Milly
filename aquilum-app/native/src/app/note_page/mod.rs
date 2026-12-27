pub mod actions;
pub mod edit;
pub mod export;
pub mod focus;
pub mod menu;
pub mod source;
pub mod text;
pub mod syncthing;
pub mod transfer;
pub mod view;
pub mod wide;

use std::path::Path;

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, Widget};

use super::App;
use crate::frontmatter;
use crate::ui::editor::TextEditor;
use crate::ui::note::{self, NoteView, TitleField};
use crate::ui::widgets::{Caption, Slot};

impl App {
    fn yaml_properties(&self) -> String {
        self.workspace.core.settings.get_config().editor.yaml_properties
    }

    pub(in crate::app) fn metadata_state(&self) -> Option<bool> {
        if self.editor_mode() != crate::ui::editor::Mode::Live {
            return None;
        }
        if matches!(self.yaml_properties().as_str(), "hidden" | "source") {
            return None;
        }
        frontmatter::bounds_of(&crate::rope::Text(&self.text))?;
        Some(self.note.as_ref().is_some_and(|n| self.interface.metadata_expanded(&n.path)))
    }

    pub(in crate::app) fn hidden_len(&self) -> usize {
        match self.editor_mode() {
            crate::ui::editor::Mode::Source => 0,
            crate::ui::editor::Mode::Reading => frontmatter::bounds_of(&crate::rope::Text(&self.text)).map_or(0, |found| found.body),
            crate::ui::editor::Mode::Live => match self.yaml_properties().as_str() {
                "source" => 0,
                "hidden" => frontmatter::bounds_of(&crate::rope::Text(&self.text)).map_or(0, |found| found.body),
                _ => match self.metadata_state() {
                    Some(false) => frontmatter::bounds_of(&crate::rope::Text(&self.text)).map_or(0, |found| found.body),
                    _ => 0,
                },
            },
        }
    }

    pub(in crate::app) fn note_widget(&mut self) -> NewWidget<dyn Widget> {
        let path = self.note.as_ref().map(|n| n.path.clone());
        let file_name = path.as_deref().and_then(Path::file_name).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let title = path.as_deref().and_then(Path::file_stem).map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.hidden = self.hidden_len();
        let resolver = self.resolver(path.as_deref());
        let config = self.workspace.core.settings.get_config();
        let words = self.word_count();
        let chars = self.char_count();
        let reading_minutes = config
            .editor
            .show_reading_time
            .then(|| aquilum_core::text::words::reading_minutes(words));
        let transferable = self.transferable_note().is_some();
        let reading = self.editor_mode() == crate::ui::editor::Mode::Reading;
        let mut smart = crate::ui::editor::Smart::from_config(&config);
        if reading {
            // Reading view follows Markdown: blank lines collapse regardless of the editor setting.
            smart.double_line_break = false;
        }
        let view = NoteView {
            resolver,
            file_name: &file_name,
            title: &title,
            body: self.body(),
            metadata: self.metadata_state(),
            can_back: self.navigation.can_back(),
            can_forward: self.navigation.can_forward(),
            focus_mode: self.interface.focus_mode(),
            focus_nav: crate::ui::note::FocusNavState {
                focus: self.interface.focus_mode(),
                outline: self.interface.focus_outline(),
                map: self.interface.focus_map(),
                opacity: self.interface.focus_nav_opacity(),
            },
            headings: if self.interface.focus_mode() { self.focus_headings() } else { Vec::new() },
            compact: self.compact(),
            wide: self.interface.wide(),
            source: self.editor_mode() == crate::ui::editor::Mode::Source,
            reading,
            transferable,
            progress: config.reading.show_progress && self.plugin_enabled("milly.books"),
            words: Some(words),
            chars,
            reading_minutes,
            counter: config.editor.show_counter && !self.compact(),
            counter_lift: self.dictation_lift(true),
            inline_title: config.editor.inline_title,
            hero: self.hero_view(),
            smart,
            focus_scope: self.interface.focus_scope(),
            vim: self.vim_config(),
            wake: std::sync::Arc::clone(&self.workspace.wake),
        };
        self.hero_shown = Some(self.hero_key());
        let (page, ids) = note::page(view);
        self.note_ids = Some(ids);
        self.restore = self.view.or_else(|| self.stored_view());
        page.erased()
    }

    fn resolver(&mut self, path: Option<&Path>) -> Option<std::sync::Arc<dyn crate::ui::editor::resolve::Resolver>> {
        let (path, root) = (path?, self.tree.root()?.to_path_buf());
        if self.embeds.as_ref().is_none_or(|e| e.document() != path || e.root() != root) {
            let renderers = self.plugin_host.block_renderers().clone();
            self.embeds = Some(super::embeds::Embeds::new(std::sync::Arc::clone(&self.workspace.core), root, path.to_path_buf(), self.workspace.data_dir.join("remote"), std::sync::Arc::clone(&self.workspace.wake), renderers));
        }
        self.embeds.clone().map(|e| std::sync::Arc::new(e) as std::sync::Arc<dyn crate::ui::editor::resolve::Resolver>)
    }

    fn stored_view(&self) -> Option<(usize, f64)> {
        let (session, note) = (self.session.as_ref()?, self.note.as_ref()?);
        let document = session.document(&self.workspace.core, &note.path)?;
        let (units, px) = session.load_view(&self.workspace.core, document)?;
        Some((self.byte_of(usize::try_from(units).unwrap_or(0)), px))
    }

    pub(in crate::app) fn render_note(&mut self, root: &mut RenderRoot) {
        self.find = None;
        self.note_scroll = 0.0;
        self.note_chrome_hidden = false;
        let page = self.note_widget();
        if let Some(chrome) = &self.chrome {
            chrome.note_page.edit(root, |mut slot| Slot::set_child(&mut slot, page));
        }
        let returning = self.spoken.returning.take();
        self.place_dictation(root, returning);
        self.refresh_conflict_banner(root);
        self.refresh_save_error(root);
        if self.live_due.is_none() {
            self.live_due = Some(std::time::Instant::now());
        }
    }

    pub(in crate::app) fn refresh_save_error(&mut self, root: &mut RenderRoot) {
        let Some(ids) = &self.note_ids else { return };
        if let Some(note) = &self.note
            && let Some(err) = &note.save_error
        {
            let (banner, save_ids) = note::save_error_banner(err);
            self.save_error_ids = Some(save_ids);
            ids.error_slot.edit(root, |mut slot| Slot::set_child(&mut slot, banner.erased()));
        } else {
            self.save_error_ids = None;
            ids.error_slot.edit(root, |mut slot| Slot::clear(&mut slot));
        }
        self.refresh_save_status(root);
    }

    pub(in crate::app) fn refresh_save_status(&mut self, root: &mut RenderRoot) {
        let saving = self
            .note
            .as_ref()
            .is_some_and(|note| note.pending_save() && note.save_error.is_none());
        if let Some(ids) = &self.note_ids {
            ids.bar.set_save(root, saving);
        }
    }

    pub(in crate::app) fn retry_save(&mut self, root: &mut RenderRoot) {
        let Some(note) = &mut self.note else { return };
        note.save_soon();
        self.refresh_save_error(root);
    }

    pub(in crate::app) fn set_text(&mut self, root: &mut RenderRoot, text: crop::Rope) {
        self.text = text;
        self.sync_body(root);
        self.refresh_hero(root);
    }

    pub(in crate::app) fn refresh_words(&mut self, root: &mut RenderRoot) {
        let words = self.word_count();
        let chars = self.char_count();
        let reading_minutes = self
            .workspace
            .core
            .settings
            .get_config()
            .editor
            .show_reading_time
            .then(|| aquilum_core::text::words::reading_minutes(words));
        let text = note::counter_text(words, chars, reading_minutes);
        let Some(ids) = &self.note_ids else { return };
        if let Some(counter) = &ids.counter {
            counter.edit(root, |mut counter| note::Counter::set_text(&mut counter, &text));
        }
        self.refresh_focus_content(root);
        self.refresh_progress(root);
        if matches!(self.panel_mode(), crate::links::Mode::Figures | crate::links::Mode::Footnotes) && self.panel_visible() {
            self.request_panel(root);
        }
    }

    /// Reading progress percentage for the note status bar.
    pub(in crate::app) fn refresh_progress(&mut self, root: &mut RenderRoot) {
        let Some(ids) = &self.note_ids else { return };
        let fraction = ids.scroll.edit(root, |area| area.widget.fraction()).unwrap_or(1.0);
        let text = format!("{:.0}%", (fraction * 100.0).round());
        ids.bar.set_progress(root, &text);
        self.refresh_focus_view(root);
    }

    pub(in crate::app) fn sync_body(&mut self, root: &mut RenderRoot) {
        let hidden = self.hidden_len();
        let reveal = hidden == self.hidden;
        self.hidden = hidden;
        let Some(ids) = &self.note_ids else { return };
        let visible = self.body();
        ids.body.edit(root, |mut body| {
            let prev = body.widget.rope();
            let change = crate::rope::changed(&prev, &visible);
            if change.removed + change.inserted > 0 {
                crate::ui::editor::TextEditor::reset_rope(&mut body, visible.clone());
                if reveal && visible.byte_len() > prev.byte_len() {
                    crate::ui::editor::TextEditor::flash(&mut body,change.at..change.at + change.inserted);
                }
            }
        });
        let metadata = note::metadata_widget(self.metadata_state());
        ids.metadata.edit(root, |mut slot| Slot::set_child(&mut slot, metadata));
        self.refresh_words(root);
        self.refresh_outline();
        if self.panel_mode() == crate::links::Mode::Properties && self.panel_visible() {
            self.render_panel(root);
        }
    }

    pub(in crate::app) fn refresh_note_names(&mut self, root: &mut RenderRoot) {
        self.renaming_to = None;
        let (Some(ids), Some(note)) = (&self.note_ids, &self.note) else { return };
        let name = note.path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        let stem = note.path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        ids.bar.name.edit(root, |mut caption| Caption::set_text(&mut caption, &name));
        ids.title.edit(root, |mut title| {
            if title.widget.text() != stem {
                TextEditor::reset_text(&mut title, &stem);
            }
        });
        ids.title_box.edit(root, |mut field| TitleField::set_empty(&mut field, stem.is_empty()));
    }
}

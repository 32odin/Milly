use std::ops::Range;
use std::path::Path;

use aquilum_core::files::content::FileContent;
use aquilum_core::files::gate;
use aquilum_core::text::content::{Content, read_string};
use aquilum_core::history::Source;
use masonry::app::RenderRoot;

use super::super::App;
use crate::ui::editor::{self, TextEditor};

pub type Change = Option<(Range<usize>, String)>;

impl App {
    pub(in crate::app) fn head(&self) -> String {
        crate::frontmatter::head(&crate::rope::Text(&self.text))
    }

    pub(in crate::app) fn body(&self) -> crop::Rope {
        let mut body = self.text.clone();
        body.delete(..self.hidden.min(body.byte_len()));
        body
    }

    pub(in crate::app) fn units_of(&self, byte: usize) -> usize {
        self.text.utf16_code_unit_of_byte(crate::rope::floor(&self.text, byte))
    }

    pub(in crate::app) fn byte_of(&self, units: usize) -> usize {
        self.text.byte_of_utf16_code_unit(units.min(self.text.utf16_len()))
    }

    pub(in crate::app) fn has_frontmatter(&self) -> bool {
        crate::frontmatter::bounds_of(&crate::rope::Text(&self.text)).is_some()
    }

    pub(in crate::app) fn fields(&self) -> Option<crate::frontmatter::Fields> {
        crate::frontmatter::parse(&self.head())
    }

    pub(in crate::app) fn shows(&self, path: &Path) -> bool {
        self.note.as_ref().is_some_and(|note| note.is(path))
    }

    pub(in crate::app) fn note_head(&self, path: &Path) -> Option<String> {
        if self.shows(path) {
            return Some(self.head());
        }
        aquilum_core::files::document::read_head(path).ok()
    }

    pub(in crate::app) fn anchor_offset(&self, path: &Path, anchor: &str) -> Option<usize> {
        use aquilum_core::search::pages::Pages;
        use aquilum_core::search::wiki::anchor::anchor_offset_in;
        if self.shows(path) {
            return anchor_offset_in(&mut Pages::of(&crate::rope::Text(&self.text)), anchor).ok().flatten();
        }
        anchor_offset_in(&mut Pages::open(path).ok()?, anchor).ok().flatten()
    }

    pub(in crate::app) fn change_note(&mut self, root: &mut RenderRoot, path: &Path, source: Source, change: impl Fn(&dyn Content) -> Change) -> bool {
        if self.shows(path) {
            let Some((range, insert)) = change(&crate::rope::Text(&self.text)) else { return false };
            let undoable = source == Source::Me;
            match &self.note_ids {
                Some(ids) if range.start >= self.hidden => {
                    let body = range.start - self.hidden..range.end - self.hidden;
                    ids.body.edit(root, |mut editor| TextEditor::apply_external(&mut editor, body, &insert, undoable));
                }
                Some(ids) => {
                    let change = editor::Change { at: range.start, removed: self.text.byte_slice(range.clone()).to_string(), inserted: insert.clone() };
                    ids.body.edit(root, |mut editor| TextEditor::change_outside(&mut editor, change, undoable));
                }
                None => {}
            }
            self.replace_text(root, range, &insert);
            return true;
        }
        let core = &self.workspace.core;
        let edited = gate::retrying(path, |hash| match change(&FileContent::open(path)?) {
            Some(change) => gate::edit(core, path, &[change], Some(hash), source, None).map(|_| true),
            None => Ok(false),
        });
        match edited {
            Ok(edited) => edited,
            Err(error) => {
                report!("{} не сохранён: {error:?}", path.display());
                self.fail(root, crate::file_ops::error_text(&error));
                false
            }
        }
    }

    pub(in crate::app) fn rewrite_note(
        &mut self,
        root: &mut RenderRoot,
        path: &Path,
        rewrite: impl Fn(&str) -> Result<Change, String>,
    ) -> bool {
        let before = if self.shows(path) {
            self.text.to_string()
        } else {
            match std::fs::read_to_string(path) {
                Ok(text) => text,
                Err(error) => {
                    self.fail(root, format!("{}: {error}", path.display()));
                    return false;
                }
            }
        };
        match rewrite(&before) {
            Ok(Some(_)) => {}
            Ok(None) => return false,
            Err(message) => {
                self.notify_error(root, message);
                return false;
            }
        }
        let changed = self.change_note(root, path, Source::Me, |content| {
            let len = content.byte_len();
            let text = read_string(content, 0..len).ok()?;
            rewrite(&text).ok().flatten()
        });
        if changed {
            self.files_undo
                .record(vec![crate::file_ops::Step::Replaced(path.to_path_buf(), before)]);
            if let Some(embeds) = &self.embeds {
                embeds.forget_queries();
            }
        }
        changed
    }

    pub(in crate::app) fn word_count(&self) -> usize {
        let start = crate::frontmatter::bounds_of(&crate::rope::Text(&self.text)).map_or(0, |found| found.body);
        let mut counter = aquilum_core::text::words::Counter::default();
        for chunk in self.text.byte_slice(start..).chunks() {
            counter.push(chunk);
        }
        counter.finish()
    }

    pub(in crate::app) fn char_count(&self) -> usize {
        let start = crate::frontmatter::bounds_of(&crate::rope::Text(&self.text)).map_or(0, |found| found.body);
        self.text
            .byte_slice(start..)
            .chunks()
            .map(|chunk| chunk.chars().filter(|c| !matches!(c, '\n' | '\r')).count())
            .sum()
    }

    pub(in crate::app) fn replace_text(&mut self, root: &mut RenderRoot, range: Range<usize>, insert: &str) {
        if let Some(note) = &mut self.note {
            note.touch(range.clone(), insert.len());
            note.save_soon();
        }
        self.text.replace(range, insert);
        self.sync_body(root);
    }
}

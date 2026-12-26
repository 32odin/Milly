use std::path::{Path, PathBuf};

use masonry::app::RenderRoot;

use super::super::{App, Outcome, SemanticTask, jobs};
use super::BOOK_EXTENSIONS;
use crate::frontmatter::{self, BOOK_COVER, BOOK_FILE, COVER, PAGE_COVER, PAGE_COVER_POSITION, PAGES, READ_PERCENT};
use crate::ui::widgets::TextButton;
use crate::vault_files::{self, Source};

pub(in crate::app) enum Picked {
    Workspace(PathBuf),
    OpenFile(PathBuf),
    NewVault(Result<PathBuf, String>),
    CloudVault(PathBuf),
    PageCover(PathBuf, PathBuf),
    BookCover(PathBuf, PathBuf),
    NoteImage(PathBuf, PathBuf),
    DayPhotos(PathBuf, Vec<PathBuf>),
    Book(PathBuf, Option<PathBuf>),
    Pdf(PathBuf, crate::native_dialog::Destination),
    Html(PathBuf, crate::native_dialog::Destination),
    Docx(PathBuf, crate::native_dialog::Destination),
    Exported(Result<(), String>),
    HtmlExported(Result<(), String>),
    DocxExported(Result<(), String>),
    SemanticDone { task: Option<SemanticTask>, result: Result<(), String> },
    Transferred { note: PathBuf, vault: PathBuf, mode: crate::transfer::TransferMode, result: Result<crate::transfer::TransferReport, String> },
    TransferPreview {
        note: PathBuf,
        vault: PathBuf,
        folder: PathBuf,
        mode: crate::transfer::TransferMode,
        result: Result<crate::transfer::TransferPlan, String>,
    },
    #[cfg(any(target_os = "android", test))]
    Shared(Option<String>, String, Vec<PathBuf>),
}

const BYTES_PER_PAGE: u64 = 1024;

pub(in crate::app) fn synthetic_pages(existing: Option<&str>, bytes: u64) -> String {
    let total = u32::try_from(bytes.div_ceil(BYTES_PER_PAGE).max(1)).unwrap_or(u32::MAX);
    let current = existing
        .and_then(frontmatter::parse_pages)
        .map_or(0, |(current, known)| ((f64::from(current) / f64::from(known)).clamp(0.0, 1.0) * f64::from(total)).round() as u32);
    format!("{current}/{total}")
}

impl App {
    pub(super) fn book_pressed(&mut self, root: &mut RenderRoot) {
        if !self.books_enabled() {
            return;
        }
        let fields = self.fields();
        let file = fields.as_ref().and_then(|f| f.text(BOOK_FILE).map(str::to_owned));
        if let Some(file) = file {
            if let Some(path) = vault_files::resolve(self.tree.root(), &file)
                && let Some(note) = self.note.as_ref().map(|n| n.path.clone())
            {
                self.open_reader(root, super::super::reader::Opening { file: path, page: Some(note), quote: None });
            }
            return;
        }
        self.pick_book(root);
    }

    pub(super) fn pick_book(&mut self, root: &mut RenderRoot) {
        if !self.books_enabled() {
            return;
        }
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        self.set_book_busy(root, true);
        self.pick(move || Some(Picked::Book(note, crate::native_dialog::pick_file("Books", &BOOK_EXTENSIONS))));
    }

    pub(in crate::app) fn pick(&self, choose: impl FnOnce() -> Option<Picked> + Send + 'static) {
        let delivery = jobs::delivery(self.picked_tx.clone(), &self.workspace.wake, choose);
        if let Err(error) = aquilum_core::threads::spawn("диалог выбора", delivery) {
            report!("диалог выбора не открыт: {error}");
        }
    }

    fn set_book_busy(&self, root: &mut RenderRoot, busy: bool) {
        if let Some(ids) = self.note_ids.as_ref().map(|n| &n.hero.1) {
            for button in [ids.book_button.map(|b| b.id()), ids.book_menu].into_iter().flatten() {
                root.edit_widget(button, |mut b| TextButton::set_disabled(&mut b.downcast(), busy));
            }
        }
    }

    fn import_book(&mut self, root: &mut RenderRoot, file: &Path) {
        let Some(workspace) = self.tree.root().map(Path::to_path_buf) else { return };
        match vault_files::import(&self.workspace.core, &workspace, self.note_folder(), Source::Path(file), "book", "epub") {
            Ok(relative) => {
                let bytes = std::fs::metadata(file).map_or(0, |m| m.len());
                let pages = if crate::reader::pdf::is_pdf(file) { String::new() } else { synthetic_pages(None, bytes) };
                self.set_fields(root, &[(BOOK_FILE, relative), (PAGES, pages), (READ_PERCENT, "0".into())]);
            }
            Err(error) => {
                report!("книга не загружена: {error:?}");
                self.fail(root, crate::file_ops::error_text(&error));
            }
        }
    }

    pub(in crate::app) fn pick_image(&self, picked: fn(PathBuf, PathBuf) -> Picked) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        self.pick(move || Some(picked(note, crate::native_dialog::pick_file("Images", &crate::images::EXTENSIONS)?)));
    }

    pub(in crate::app) fn on_picked(&mut self, root: &mut RenderRoot, picked: Picked) -> Outcome {
        let mut outcome = Outcome::default();
        let current = |note: &PathBuf| self.shows(note);
        match picked {
            Picked::Workspace(path) => return self.request_open_vault(root, path, false),
            Picked::CloudVault(path) => return self.request_open_vault(root, path, true),
            Picked::OpenFile(path) => {
                outcome.title = self.open_picked_file(root, path.clone());
                if !outcome.title {
                    report!("файл не открыт: {}", path.display());
                }
                return outcome;
            }
            Picked::NewVault(made) => {
                outcome.title = self.vault_made(root, made);
                return outcome;
            }
            Picked::PageCover(note, file) if current(&note) => {
                if let Some(relative) = self.import_cover(root, Source::Path(&file)) {
                    self.set_fields(root, &[(COVER, "true".into()), (PAGE_COVER, relative), (PAGE_COVER_POSITION, String::new())]);
                }
            }
            Picked::BookCover(note, file) if current(&note) => {
                if let Some(relative) = self.import_cover(root, Source::Path(&file)) {
                    self.set_fields(root, &[(BOOK_COVER, relative)]);
                }
            }
            Picked::NoteImage(note, file) if current(&note) => {
                self.insert_media(root, &[Source::Path(&file)], None);
            }
            Picked::DayPhotos(note, files) if current(&note) => {
                let media: Vec<Source<'_>> = files.iter().map(|file| Source::Path(file)).collect();
                self.insert_media(root, &media, None);
            }
            Picked::Book(note, file) => {
                self.set_book_busy(root, false);
                if let Some(file) = file.filter(|_| current(&note) && self.books_enabled()) {
                    self.import_book(root, &file);
                }
            }
            Picked::Pdf(note, dest) if current(&note) => self.write_pdf(root, dest),
            Picked::Html(note, dest) if current(&note) => self.write_html(root, dest),
            Picked::Docx(note, dest) if current(&note) => self.write_docx(root, dest),
            Picked::Exported(written) => self.pdf_written(root, written),
            Picked::HtmlExported(written) => self.html_written(root, written),
            Picked::DocxExported(written) => self.docx_written(root, written),
            Picked::SemanticDone { task, result } => self.finish_semantic_task(root, task, result),
            Picked::Transferred { note, vault, mode, result } => {
                outcome.title = self.transferred(root, note, vault, mode, result);
                return outcome;
            }
            Picked::TransferPreview { note, vault, folder, mode, result } => {
                self.transfer_preview(root, note, vault, folder, mode, result);
                return outcome;
            }
            #[cfg(any(target_os = "android", test))]
            Picked::Shared(title, text, files) => {
                outcome.title = self.save_shared(root, title.as_deref(), &text, &files);
                return outcome;
            }
            Picked::PageCover(..) | Picked::BookCover(..) | Picked::NoteImage(..) | Picked::DayPhotos(..) | Picked::Pdf(..) | Picked::Html(..) | Picked::Docx(..) => {}
        }
        outcome
    }

    fn import_cover(&mut self, root: &mut RenderRoot, source: Source<'_>) -> Option<String> {
        let workspace = self.tree.root()?.to_path_buf();
        let fallback = match source {
            Source::Path(_) => "jpg",
            Source::Bytes(..) => "png",
        };
        match vault_files::import(&self.workspace.core, &workspace, self.note_folder(), source, "cover", fallback) {
            Ok(relative) => Some(relative),
            Err(error) => {
                report!("обложка не сохранена: {error:?}");
                self.fail(root, crate::file_ops::error_text(&error));
                None
            }
        }
    }

    pub(super) fn paste_book_cover(&mut self, root: &mut RenderRoot) {
        let Some(bytes) = crate::clipboard::png() else { return };
        if let Some(relative) = self.import_cover(root, Source::Bytes(&bytes, "image.png")) {
            self.set_fields(root, &[(BOOK_COVER, relative)]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::synthetic_pages;

    #[test]
    fn synthetic_pages_keep_the_reading_fraction() {
        assert_eq!(synthetic_pages(None, 0), "0/1");
        assert_eq!(synthetic_pages(None, 10 * 1024), "0/10");
        assert_eq!(synthetic_pages(Some("50/100"), 20 * 1024), "10/20");
        assert_eq!(synthetic_pages(Some("5/0"), 4 * 1024), "0/4");
        assert_eq!(synthetic_pages(Some("200/100"), 4 * 1024), "4/4");
    }
}

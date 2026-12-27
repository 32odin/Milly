use aquilum_core::files::content::FileContent;
use aquilum_core::history::Source;
use aquilum_core::text::content::read_bytes;
use masonry::app::RenderRoot;

use super::{Opening, ReaderLinkKind, ReaderState};
use crate::app::App;
use crate::frontmatter::BOOK_FILE;
use crate::i18n::t_with;
use crate::reader::{quotes, sources};
use crate::ui::reader::{PanelItem, ReaderView};

impl App {
    pub(in crate::app) fn refresh_reader_quotes(&mut self, root: &mut RenderRoot, state: &ReaderState) {
        let found = match state.book.target.as_deref() {
            Some(path) if self.shows(path) => quotes::find(&crate::rope::Text(&self.text)),
            Some(path) => FileContent::open(path).map(|file| quotes::find(&file)).unwrap_or_default(),
            None => Vec::new(),
        };
        let filtered: Vec<quotes::Quote> = found
            .into_iter()
            .filter(|q| q.book.as_deref().is_none_or(|b| state.quotes(b)))
            .collect();
        let marks: Vec<(String, String)> = filtered.iter().map(|q| (q.cfi.clone(), q.label.clone())).collect();
        let text = match state.book.target.as_deref() {
            Some(path) if self.shows(path) => {
                let content = crate::rope::Text(&self.text);
                let len = self.text.byte_len();
                read_bytes(&content, 0..len)
                    .ok()
                    .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
                    .unwrap_or_default()
            }
            Some(path) => std::fs::read_to_string(path).unwrap_or_default(),
            None => String::new(),
        };
        let mut entries: Vec<(usize, PanelItem)> = filtered
            .iter()
            .filter_map(|q| {
                let snippet = text
                    .get(q.text.clone())
                    .unwrap_or("")
                    .split_whitespace()
                    .collect::<Vec<_>>()
                    .join(" ");
                (!snippet.is_empty()).then(|| {
                    (
                        q.line.start,
                        PanelItem {
                            title: format!("[{}] \u{2192} {snippet}", q.label),
                            cfi: q.cfi.clone(),
                            quote: true,
                        },
                    )
                })
            })
            .collect();
        for source in sources::find(&text) {
            if source.book.as_deref().is_some_and(|book| !state.quotes(book))
                || filtered.iter().any(|q| q.line.contains(&source.line.start))
            {
                continue;
            }
            let label = if source.label.is_empty() {
                source.cfi.clone()
            } else {
                source.label.clone()
            };
            entries.push((
                source.line.start,
                PanelItem {
                    title: format!("\u{2192} {label}"),
                    cfi: source.cfi,
                    quote: false,
                },
            ));
        }
        entries.sort_by_key(|(at, _)| *at);
        let panel: Vec<PanelItem> = entries.into_iter().map(|(_, item)| item).collect();
        state.view.edit(root, |mut v| {
            ReaderView::set_quotes(&mut v, marks);
            ReaderView::set_sources(&mut v, panel);
        });
    }

    pub(in crate::app) fn insert_reader_link(&mut self, root: &mut RenderRoot, kind: ReaderLinkKind) {
        if self.reader.is_none() {
            return;
        }
        if self.reader.as_ref().is_some_and(|state| state.book.target.is_none())
            && self.reader_note(root).is_none()
        {
            return;
        }
        let Some(state) = self.reader.take() else { return };
        let link = state.view.get(root).and_then(|view| {
            let view = view.inner();
            match kind {
                ReaderLinkKind::Page => view.page_location().map(|(page, _total, cfi)| {
                    (
                        t_with("reader.linkPage", &[("page", &page.to_string())]),
                        cfi,
                    )
                }),
                ReaderLinkKind::Chapter => view.chapter_location().map(|(number, title, cfi)| {
                    let label = title
                        .filter(|title| !title.trim().is_empty())
                        .unwrap_or_else(|| {
                            t_with(
                                "reader.linkChapter",
                                &[("number", &number.to_string())],
                            )
                        });
                    (label, cfi)
                }),
                ReaderLinkKind::Timestamp => view.timestamp_location().map(|(time, cfi)| {
                    (
                        t_with("reader.linkTimestamp", &[("time", &time)]),
                        cfi,
                    )
                }),
            }
        });
        let Some((label, cfi)) = link else {
            self.reader = Some(state);
            return;
        };
        let Some(target) = state.book.target.clone() else {
            self.reader = Some(state);
            return;
        };
        let book = state.link();
        let line = sources::format_link(&label, &cfi, Some(&book));
        let written = self.change_note(root, &target, Source::Me, |current| append_line(current, &line));
        if written {
            self.refresh_reader_quotes(root, &state);
        }
        self.reader = Some(state);
    }

    pub(super) fn add_quote(&mut self, root: &mut RenderRoot, state: &ReaderState, text: &str, cfi: &str) {
        let Some(target) = state.book.target.clone() else { return };
        let written = self.change_note(root, &target, Source::Me, |current| {
            let line = quotes::format(text, cfi, Some(&state.link()), quotes::find(current).len() + 1);
            append_line(current, &line)
        });
        if !written {
            return;
        }
        state.view.edit(root, |mut v| ReaderView::clear_selection(&mut v));
        self.refresh_reader_quotes(root, state);
    }

    pub(in crate::app) fn open_reader_link(&mut self, root: &mut RenderRoot, url: &str) -> bool {
        let Some((cfi, book)) = crate::links::reader::parse_href(url) else { return false };
        let own = self.fields().and_then(|f| f.text(BOOK_FILE).map(str::to_owned));
        let Some(book_file) = book.clone().or_else(|| own.clone()) else { return true };
        let Some(file) = crate::vault_files::resolve(self.tree.root(), &book_file) else { return true };
        self.open_reader(root, Opening { file, page: None, quote: Some(cfi) });
        true
    }
}

fn append_line(
    current: &dyn aquilum_core::text::content::Content,
    line: &str,
) -> Option<(std::ops::Range<usize>, String)> {
    let len = current.byte_len();
    let last = read_bytes(current, len.saturating_sub(1)..len).ok()?.first().copied();
    Some((len..len, quotes::appended(last, line)))
}

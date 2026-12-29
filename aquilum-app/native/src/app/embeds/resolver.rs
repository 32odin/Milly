use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::channel;
use std::sync::atomic::Ordering;

use super::{Embeds, Entry, MEDIA, QUERIES, book, claim, dataview, links, media, refresh_after};
use crate::ui::editor::resolve::{Book, Fetch, Grid, Media, Page, Request, Resolver, Unresolved};
use crate::video::Memory;

const SUGGESTIONS: usize = 12;

impl Resolver for Embeds {
    fn dataview(&self, query: &str) -> (Fetch<Grid>, u64) {
        let text = query.to_owned();
        self.fetch(&QUERIES, |i| &i.grids, query, move |inner| {
            let (result, refresh) = dataview::run(inner, &text);
            if let Some(seconds) = refresh {
                refresh_after(inner, text, seconds);
            }
            result
        })
    }

    fn media(&self, source: &str, wiki: bool) -> (Fetch<Media>, u64) {
        let source_owned = source.to_owned();
        let key = format!("{}{source}", if wiki { "[[" } else { "" });
        let shared = self.shared(&key);
        {
            let mut entries = self.0.media.entries.lock().unwrap_or_else(|e| e.into_inner());
            if !entries.contains_key(&key)
                && let Some(media) = media::recent(&shared)
            {
                let epoch = self.0.media.epoch.load(Ordering::Acquire);
                let stamp = self.0.stamps.fetch_add(1, Ordering::AcqRel) + 1;
                entries.insert(key.clone(), Entry { value: Fetch::Ready(media), epoch, running: false, stamp, used: true, next: None });
            }
        }
        self.fetch(&MEDIA, |i| &i.media, &key, move |inner| {
            let fetched = media::load(inner, &source_owned, wiki);
            if let Fetch::Ready(media) = &fetched {
                media::remember(shared, media);
            }
            fetched
        })
    }

    fn book(&self, target: &str) -> (Fetch<Book>, u64) {
        let (value, stamp, epoch) = claim(&self.0.books, target);
        let Some(epoch) = epoch else { return (value, stamp) };
        let mut queue = self.0.book_queue.lock().unwrap_or_else(|e| e.into_inner());
        queue.pending.push((target.to_owned(), epoch));
        if !queue.running {
            queue.running = true;
            let inner = Arc::clone(&self.0);
            QUERIES.push(move || book::drain(&inner));
        }
        (value, stamp)
    }

    fn suggest(&self, query: &str) -> Option<Vec<String>> {
        let (text, key) = (query.to_owned(), query.to_lowercase());
        self.0.suggestions.entries.lock().unwrap_or_else(|e| e.into_inner()).retain(|k, _| *k == key);
        let (fetched, _) = self.fetch(&QUERIES, |i| &i.suggestions, &key, move |inner| {
            Fetch::Ready(inner.core.suggest_notes(&inner.workspace(), &text, SUGGESTIONS).unwrap_or_default())
        });
        match fetched {
            Fetch::Ready(titles) => Some(titles),
            _ => None,
        }
    }

    fn unresolved(&self) -> (Arc<Unresolved>, u64) {
        self.0.links.lock().unwrap_or_else(|e| e.into_inner()).unresolved()
    }

    fn resolve(&self, targets: Vec<String>) {
        links::resolve(&self.0, targets);
    }

    fn preview(&self, target: &str) -> Option<String> {
        let key = format!("{}\u{1}{target}", self.0.document.display());
        cached(&self.0.previews, &key, || self.preview_text(target))
    }

    fn page(&self, target: &str) -> Option<Page> {
        let key = format!("{}\u{1}{target}", self.0.document.display());
        cached(&self.0.pages, &key, || self.page_text(target))
    }

    fn page_stamp(&self) -> u64 {
        self.0.page_stamp.load(Ordering::Acquire)
    }

    fn suggest_min(&self) -> Option<usize> {
        let editor = self.0.core.settings.get_config().editor;
        editor.link_suggest.then_some(editor.link_suggest_min_chars.max(1) as usize)
    }

    fn sweep(&self) {
        self.0.media.sweep(|key| media::forget_key(&self.shared(key)));
        self.0.grids.sweep(|_| {});
        self.0.books.sweep(|_| {});
    }

    fn request(&self, request: Request) {
        self.0.requests.lock().unwrap_or_else(|e| e.into_inner()).push(request);
        (self.0.wake)();
    }

    fn video_memory(&self, video: &Path) -> Option<Memory> {
        let place = Arc::new((Arc::clone(&self.0.core), self.0.root.clone(), video.to_path_buf()));
        let (tx, start) = channel();
        let asked = Arc::clone(&place);
        crate::disk::run(move || {
            let (core, root, video) = &*asked;
            let _ = tx.send(aquilum_core::progress::key(video).ok().and_then(|key| core.last_position(root, &key)).map_or(0.0, |(at, _)| at));
        });
        let keep = move |at: f64, settled: bool| {
            let place = Arc::clone(&place);
            crate::disk::run(move || {
                let (core, root, video) = &*place;
                if let Err(error) = aquilum_core::progress::key(video).and_then(|key| core.remember_position(root, &key, at, None, settled)) {
                    report!("место в видео {} не запомнено: {error}", video.display());
                }
            });
        };
        Some(Memory { start, keep: Box::new(keep) })
    }

    fn can_render(&self, language: &str) -> bool {
        self.0.renderers.can_render(language)
    }

    fn plugin_active(&self, language: &str) -> bool {
        self.0.renderers.can_render(language)
    }
    fn mermaid_next(&self) -> bool {
        self.0.core.settings.get_config().editor.mermaid_engine == "next"
    }

    fn block_stamp(&self, _language: &str) -> u64 {
        self.0.blocks_epoch.load(Ordering::Acquire)
    }

    fn render_block(&self, language: &str, body: &str, width: f64, font_size: f32) -> Option<milly_api::Scene> {
        let notes = if self.0.renderers.needs_notes(language) {
            milly_kernel::scan_notes(&self.0.root)
        } else {
            Vec::new()
        };
        let workspace = self.0.root.to_string_lossy().into_owned();
        let origin = self.0.document.to_string_lossy().into_owned();
        let clock = crate::dates::local_clock();
        let (tz, today, hour) = (clock.offset_minutes, clock.today, clock.hour);
        let dataview = if self.0.renderers.needs_dataview(language) {
            self.0
                .core
                .search
                .run_dataview_query(&workspace, &origin, body, tz)
                .ok()
                .map(milly_kernel::dataview_result)
        } else {
            None
        };
        let tasks = if self.0.renderers.needs_tasks(language) {
            self.0
                .core
                .search
                .run_dataview_query(&workspace, &origin, "TASK WITHOUT ID", tz)
                .ok()
                .map(milly_kernel::task_entries)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let document_path = aquilum_core::search::paths::relative_slash_path(
            &self.0.root,
            &self.0.document,
        );
        let links = if self.0.renderers.needs_links(language) {
            let backlinks = self
                .0
                .core
                .backlinks(&workspace, &origin)
                .unwrap_or_default();
            let outgoing = self
                .0
                .core
                .search
                .outgoing_links(&workspace, &origin)
                .unwrap_or_default();
            milly_kernel::neighbor_links(&self.0.root, &backlinks, &outgoing)
        } else {
            Vec::new()
        };
        self.0.renderers.render_with_inputs(
            language,
            body,
            width,
            font_size,
            milly_kernel::RenderInputs {
                notes: &notes,
                dataview: dataview.as_ref(),
                tasks: &tasks,
                document_path: Some(&document_path),
                links: &links,
                today: &today,
                hour,
            },
        )
    }
}

impl Embeds {
    /// Title + first non-empty body line for a link preview. Reading is capped
    /// and cached by preview; relative links resolve next to the note, the
    /// rest through the wiki index.
    fn note_file(&self, target: &str) -> Option<PathBuf> {
        let target = target.split('#').next().unwrap_or(target).trim();
        if target.is_empty() {
            return None;
        }
        let folder = self.0.document.parent()?;
        let direct = if target.ends_with(".md") {
            folder.join(target)
        } else {
            folder.join(format!("{target}.md"))
        };
        if direct.is_file() {
            return Some(direct);
        }
        let workspace = self.0.root.to_string_lossy().into_owned();
        let source = self.0.document.to_string_lossy().into_owned();
        let found = self
            .0
            .core
            .resolve_wiki_links(&workspace, &source, &[target.to_owned()])
            .ok()?;
        Some(PathBuf::from(found.paths.first()?.as_ref()?))
    }

    fn note_source(&self, target: &str) -> Option<(PathBuf, String)> {
        let path = self.note_file(target)?;
        if std::fs::metadata(&path).ok()?.len() > 512 * 1024 {
            return None;
        }
        let text = std::fs::read_to_string(&path).ok()?;
        Some((path, text))
    }

    fn preview_text(&self, target: &str) -> Option<String> {
        let (path, text) = self.note_source(target)?;
        let line = crate::app::first_body_line(&text, false)?;
        let title = path.file_stem()?.to_string_lossy();
        let mut preview = format!("{title} — {}", line.trim_start_matches('#').trim());
        if preview.chars().count() > 120 {
            preview = preview.chars().take(119).collect::<String>();
            preview.push('…');
        }
        Some(preview)
    }

    fn page_text(&self, target: &str) -> Option<Page> {
        let (path, text) = self.note_source(target)?;
        let title = path.file_stem()?.to_string_lossy().into_owned();
        let body = aquilum_core::search::analyzer::frontmatter_body(&text);
        let lines: Vec<&str> = body
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .take(10)
            .collect();
        let mut excerpt = lines.join("\n");
        if excerpt.chars().count() > 800 {
            excerpt = excerpt.chars().take(799).collect::<String>();
            excerpt.push('…');
        }
        Some(Page { title, excerpt })
    }
}

fn cached<T: Clone>(cache: &std::sync::Mutex<std::collections::HashMap<String, T>>, key: &str, load: impl FnOnce() -> Option<T>) -> Option<T> {
    if let Some(value) = cache.lock().ok().and_then(|cache| cache.get(key).cloned()) {
        return Some(value);
    }
    let value = load()?;
    if let Ok(mut cache) = cache.lock() {
        if cache.len() > 32 {
            cache.clear();
        }
        cache.insert(key.to_owned(), value.clone());
    }
    Some(value)
}

use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::ops::Range;
use std::sync::Arc;

use masonry::core::{BrushIndex, StyleProperty, StyleSet};
use masonry::parley::{Alignment, FontContext, FontWeight, Layout, LayoutContext};
use milly_content::markdown::fence;

use super::super::embed::{self, Font, MediaView, Spec, View};
use super::super::embed::media;
use super::super::highlight::Lang;
use super::super::resolve::{Fetch, Grid, Media, Page, Resolver};
use super::super::markdown::{self, Block, Callout, Fonts, FrameLayout};
use super::super::table::{self, TableLayout, TableView, Typeset};
use super::{Document, Embed, text};

const LABEL_SIZE: u8 = 12;

enum Fetched {
    Table,
    Grid(Fetch<Grid>),
    Media(media::EmbedLine, Fetch<Media>, Option<Layout<BrushIndex>>),
    Page { target: String, page: Page },
    Books(Vec<embed::BookRow>),
    Preview(Lang, String),
    Plugin { language: String, body: String },
}

struct Cells<'a> {
    fcx: &'a mut FontContext,
    lcx: &'a mut LayoutContext<BrushIndex>,
    styles: &'a StyleSet,
    fonts: &'a Fonts,
    resolver: Option<Arc<dyn Resolver>>,
    print: bool,
    coordinates: bool,
    laid: HashMap<String, Vec<table::Laid>>,
}

impl Typeset for Cells<'_> {
    fn label(&mut self, text: &str) -> Layout<BrushIndex> {
        text::spec_layout(self.fcx, self.lcx, self.styles, self.fonts, &Spec::plain(text, Font::Mono(LABEL_SIZE), markdown::SYNTAX))
    }

    fn cell(&mut self, text: &str, align: Alignment, header: bool) -> table::Laid {
        if let Some(laid) = self.laid.get_mut(text).and_then(Vec::pop).filter(|(doc, _)| doc.align == align && doc.header == header) {
            return laid;
        }
        (Document::cell(text, self.fonts.clone(), self.resolver.clone(), align, self.print, header), None)
    }

    fn fit(&mut self, doc: &mut Document, width: Option<f64>) {
        if doc.header {
            let mut styles = self.styles.clone();
            styles.insert(StyleProperty::FontWeight(FontWeight::new(crate::ui::tokens::number::FONT_WEIGHT_BOLD as f32)));
            doc.layout(self.fcx, self.lcx, &styles, width.map(|w| w as f32), None, None);
        } else {
            doc.layout(self.fcx, self.lcx, self.styles, width.map(|w| w as f32), None, None);
        }
    }

    fn coordinates(&self) -> bool {
        self.coordinates
    }
}

impl Document {
    pub fn cell(text: &str, fonts: Fonts, resolver: Option<Arc<dyn Resolver>>, align: Alignment, print: bool, header: bool) -> Document {
        let mut doc = Document::new(text);
        doc.set_markdown(Some(fonts));
        (doc.resolver, doc.cell, doc.align, doc.print, doc.header, doc.keep) = (resolver, true, align, print, header, (f64::NEG_INFINITY, f64::INFINITY));
        doc
    }

    pub fn table_at(&self, start: usize) -> Option<(Range<usize>, &TableView)> {
        let i = self.at_offset(start);
        let (end, _) = self.run_end(i)?;
        match self.embeds.get(i) {
            Some(Embed { view: View::Table(view), .. }) if self.start(i) == start => Some((start..self.base + self.lines.end(end), view)),
            _ => None,
        }
    }

    pub(super) fn embed(&mut self, first: usize, last: usize, fcx: &mut FontContext, lcx: &mut LayoutContext<BrushIndex>, styles: &StyleSet, width: Option<f32>) -> Option<f64> {
        let fonts = self.markdown.as_ref()?;
        let (frame, head) = (self.view(first), &self.blocks.get(first).1);
        let line = self.line(first);
        let x = match head {
            Block::Callout { .. } => frame.bar(line, frame.quote, fonts),
            _ => frame.x(line, fonts),
        };
        let available = (f64::from(width?) - x - frame.right()).max(0.0);
        let start = self.start(first);
        let source = &self.text[self.lines.start(first)..self.lines.end(last)];
        let editing = self.editing.filter(|(at, ..)| *at == start).map(|(_, cell, height)| (cell, height));
        let lines: Vec<&str> = (first..=last).map(|k| &self.line(k)[self.blocks.get(k).0.lead..]).collect();
        let (fetched, stamp) = match (head, self.resolver.as_ref()) {
            (Block::Table { .. }, _) if !self.cell => (Fetched::Table, 0),
            (Block::Code { lang, .. }, resolver) => {
                let closed = lines.len() > 1 && matches!(self.blocks.get(last).1, Block::Code { fence: true, .. });
                let body = fence::body(&lines, closed);
                let language = match lang {
                    Some(Lang::Math) => "math".to_owned(),
                    _ => fence::language(lines[0]),
                };
                let plugin = !matches!(lang, Some(Lang::Dataview | Lang::Mermaid | Lang::Math))
                    && resolver.is_some_and(|resolver| resolver.can_render(&language));
                if plugin {
                    let stamp = resolver.map_or(0, |resolver| resolver.block_stamp(&language));
                    (Fetched::Plugin { language, body }, stamp)
                } else {
                    match (lang, resolver) {
                        (Some(Lang::Mermaid), _) => (Fetched::Preview(Lang::Mermaid, body), 0),
                        (Some(lang), active) if lang.previewed() => {
                            if active.is_some_and(|resolver| !resolver.plugin_active(&language)) {
                                return None;
                            }
                            (Fetched::Preview(*lang, body), 0)
                        }
                        (_, Some(resolver)) => {
                            if !resolver.plugin_active("dataview") {
                                return None;
                            }
                            let (grid, stamp) = resolver.dataview(&body);
                            (Fetched::Grid(grid), stamp)
                        }
                        _ => return None,
                    }
                }
            }
            (Block::Image, Some(resolver)) => {
                let mut line = media::parse(lines[0]);
                if let Some((_, width)) = self.resized.filter(|(at, _)| *at == start) {
                    line.params.resize(width);
                }
                // A note embed resolves synchronously: do not wait for the
                // async media probe, which would hide the card until the
                // worker settles and flicker whenever caches are reset.
                let page_now = (line.wiki && crate::images::kind(&line.src).is_none())
                    .then(|| resolver.page(&line.src).map(|page| (page, resolver.page_stamp())))
                    .flatten();
                if let Some((page, stamp)) = page_now {
                    (Fetched::Page { target: line.src.clone(), page }, stamp)
                } else {
                    let (media_fetched, media_stamp) = resolver.media(&line.src, line.wiki);
                    if matches!(media_fetched, Fetch::Missing(_)) {
                        let page = line.wiki.then(|| resolver.page(&line.src)).flatten();
                        match page {
                            Some(page) => (Fetched::Page { target: line.src, page }, resolver.page_stamp()),
                            None => {
                                self.embeds.remove(first);
                                return None;
                            }
                        }
                    } else {
                        let caption = line.caption.as_ref().map(|text| {
                            let label = text.clone();
                            let probe = MediaView::new(&media_fetched, line.clone(), None, available, self.uncropped == Some(start));
                            let width = if probe.frame.width() > 1.0 {
                                probe.frame.width()
                            } else {
                                (available - 2.0 * crate::ui::tokens::size::SPACE_4).max(1.0)
                            };
                            let mut spec = Spec::plain(&label, Font::Editor, markdown::MUTED);
                            spec.wrap = Some(width.max(1.0));
                            spec.align = Alignment::Center;
                            spec.italic = true;
                            spec.size = Some((fonts.size * 0.86).round().max(10.0));
                            text::spec_layout(fcx, lcx, styles, fonts, &spec)
                        });
                        (Fetched::Media(line, media_fetched, caption), media_stamp)
                    }
                }
            }
            (Block::Callout { .. }, Some(resolver)) => {
                let mut stamps = std::hash::DefaultHasher::new();
                let rows = (first..=last)
                    .filter_map(|k| match &self.blocks.get(k).1 {
                        Block::Callout { range, kind: Callout::Book } => Some((k - first, &self.line(k)[range.end..])),
                        _ => None,
                    })
                    .map(|(line, header)| {
                        let (wiki, target, title) = markdown::book_header(header);
                        let (mut book, stamp) = resolver.book(&target);
                        if let Fetch::Ready(book) = &mut book {
                            book.linked |= wiki;
                        }
                        stamp.hash(&mut stamps);
                        embed::BookRow { book, target, title, line }
                    })
                    .collect();
                (Fetched::Books(rows), stamps.finish())
            }
            _ => return None,
        };
        let mut hasher = std::hash::DefaultHasher::new();
        source.hash(&mut hasher);
        available.to_bits().hash(&mut hasher);
        editing.map(|(cell, height)| (cell, height.to_bits())).hash(&mut hasher);
        self.coordinates.hash(&mut hasher);
        (self.uncropped == Some(start)).hash(&mut hasher);
        self.resized.filter(|(at, _)| *at == start).map(|(_, w)| w.to_bits()).hash(&mut hasher);
        stamp.hash(&mut hasher);
        self.unresolved.1.hash(&mut hasher);
        let key = hasher.finish();
        let context = self.context(fonts);
        if let Some(embed) = self.embeds.get(first).filter(|e| e.key == key && !context.resolver.is_some_and(|r| e.view.decors().any(|decor| decor.stale(r)))) {
            return Some(embed.view.height());
        }
        let view = match fetched {
            Fetched::Table => {
                let model = table::parse_with(&lines, editing.map(|(cell, _)| cell))?;
                let mut laid = std::mem::take(&mut self.spare);
                if let Some(Embed { view: View::Table(old), .. }) = self.embeds.remove(first) {
                    old.into_laid(&mut laid);
                }
                let mut cells = Cells { fcx, lcx, styles, fonts, resolver: self.resolver.clone(), print: self.print, coordinates: self.coordinates, laid };
                View::Table(model.layout(available, editing, self.print, &mut cells))
            }
            Fetched::Grid(grid) => View::Drawing(embed::dataview(&grid, available, self.print, &mut |spec| text::spec_layout(fcx, lcx, styles, fonts, spec))),
            Fetched::Media(line, fetched, caption) => View::Media(MediaView::new(&fetched, line, caption, available, self.uncropped == Some(start))),
            Fetched::Page { target, page } => View::Drawing(embed::page(&target, &page, available, &mut |spec| text::spec_layout(fcx, lcx, styles, fonts, spec))),
            Fetched::Books(rows) => View::Drawing(embed::books(&rows, available, &mut |spec| text::spec_layout(fcx, lcx, styles, fonts, spec))),
            Fetched::Preview(lang, body) => {
                let drawing = match lang {
                    Lang::Mermaid => embed::mermaid_with_engine(&body, available, self.print, self.resolver.as_ref().is_some_and(|resolver| resolver.mermaid_next()), &mut |spec| text::spec_layout(fcx, lcx, styles, fonts, spec)),
                    _ => embed::math(&body, f64::from(fonts.size), available, self.print),
                };
                let Some(drawing) = drawing else {
                    self.embeds.remove(first);
                    return None;
                };
                View::Drawing(drawing)
            }
            Fetched::Plugin { language, body } => {
                let scene = self.resolver.as_ref().and_then(|resolver| resolver.render_block(&language, &body, available, fonts.size))?;
                View::Drawing(embed::scene(&scene, available, &mut |spec| text::spec_layout(fcx, lcx, styles, fonts, spec)))
            }
        };
        let height = view.height();
        self.embeds.insert(first, Embed { key, view, x });
        Some(height)
    }
}



use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use aquilum_core::Core;
use masonry::app::{RenderRoot, RenderRootOptions, WindowSizePolicy};
use masonry::core::{NewWidget, WindowEvent};
use masonry::dpi::PhysicalSize;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::Flex;
use pulldown_cmark::{Options, Parser, html};

use super::super::book::Picked;
use super::super::{App, jobs};
use super::super::embeds::Embeds;
use crate::native_dialog::Destination;
use crate::ui::editor::resolve::Resolver;
use crate::ui::editor::{Smart, TextEditor};
use crate::ui::tokens::size;
use crate::ui::{style, theme};
use crate::i18n::t;
use super::super::confirm::Confirmed;

const LOADING: Duration = Duration::from_secs(15);

pub(in crate::app) type Loading = (Embeds, Receiver<()>);

pub(in crate::app) fn loading(core: &Arc<Core>, root: &Path, note: PathBuf, data_dir: &Path, renderers: milly_kernel::RendererRegistry) -> Loading {
    let (changed, changes) = channel();
    let wake = move || {
        let _ = changed.send(());
    };
    (Embeds::new(Arc::clone(core), root.to_path_buf(), note, data_dir.join("remote"), Arc::new(wake), renderers), changes)
}

fn stem(note: &Path) -> String {
    note.file_stem().unwrap_or_default().to_string_lossy().into_owned()
}

impl App {
    pub(in crate::app) fn export_pdf(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.pdf", stem(&note));
        self.pick(move || crate::native_dialog::save_file("PDF", &["pdf"], &name).map(|dest| Picked::Pdf(note, dest)));
    }

    /// Экспорт идёт в фоне под заставкой ожидания (та же, что у загрузки обновления); итог — `pdf_written`.
    pub(in crate::app) fn write_pdf(&mut self, root: &mut RenderRoot, dest: Destination) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let (body, smart) = (self.body(), Smart::from_config(&self.workspace.core.settings.get_config()));
        let renderers = self.plugin_host.block_renderers().clone();
        let embeds = self.tree.root().map(|root| loading(&self.workspace.core, root, note.clone(), &self.workspace.data_dir, renderers));
        super::super::update::splash(root, &mut self.update.exporting, Some((t("pdfExport.saving"), dest.to_string(), None)));
        self.own(jobs::deliver("экспорт PDF", self.picked_tx.clone(), &self.workspace.wake, move || {
            let written = render(&stem(&note), body, smart, embeds).and_then(|pdf| dest.write(&pdf));
            Some(Picked::Exported(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn export_html(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.html", stem(&note));
        self.pick(move || crate::native_dialog::save_file("HTML", &["html"], &name).map(|dest| Picked::Html(note, dest)));
    }

    pub(in crate::app) fn write_html(&mut self, root: &mut RenderRoot, dest: Destination) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let body = self.body().to_string();
        let title = stem(&note);
        let theme = theme::current();
        let (bg, fg, link, border) = (
            css(theme.bg_canvas),
            css(theme.text_primary),
            css(theme.text_link),
            css(theme.border_default),
        );
        super::super::update::splash(root, &mut self.update.exporting, Some((t("editor.exportHtml"), dest.to_string(), None)));
        self.own(jobs::deliver("Экспорт HTML", self.picked_tx.clone(), &self.workspace.wake, move || {
            let written = render_html(&title, &body, &bg, &fg, &link, &border).and_then(|html| dest.write(&html));
            Some(Picked::HtmlExported(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn html_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в HTML: {error}");
            self.ask(root, Confirmed::ExportHtml, &t("editor.exportHtml"), &error, &t("common.close"), &t("editor.exportHtml"));
        }
    }

    /// Заставка уходит; если PDF не записан — окно с ошибкой и повтором, а не только строка в журнале (issue #75).
    pub(in crate::app) fn pdf_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в PDF: {error}");
            self.ask(root, Confirmed::ExportPdf, &t("pdfExport.failed"), &error, &t("common.close"), &t("pdfExport.retry"));
        }
    }
}

pub(in crate::app) fn render(title: &str, body: crop::Rope, smart: Smart, embeds: Option<Loading>) -> Result<Vec<u8>, String> {
    theme::printing(|| paper(title, body, smart, embeds))
}

fn render_html(
    title: &str,
    body: &str,
    bg: &str,
    fg: &str,
    link: &str,
    border: &str,
) -> Result<Vec<u8>, String> {
    let mut options = Options::empty();
    options.insert(Options::ENABLE_TABLES);
    options.insert(Options::ENABLE_STRIKETHROUGH);
    options.insert(Options::ENABLE_TASKLISTS);
    options.insert(Options::ENABLE_FOOTNOTES);
    let mut content = String::new();
    html::push_html(&mut content, Parser::new_ext(body, options));
    let title = escape(title);
    let page = format!(
        "<!doctype html>\n<html><head><meta charset=\"utf-8\"><title>{title}</title><style>\n\
body{{background:{bg};color:{fg};font-family:system-ui,-apple-system,'Segoe UI',sans-serif;line-height:1.65;max-width:820px;margin:48px auto;padding:0 24px}}\n\
a{{color:{link}}}pre,code{{background:{border};border-radius:6px}}pre{{padding:14px;overflow:auto}}code{{padding:2px 4px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid {border};padding:6px 10px;text-align:left}}blockquote{{border-left:3px solid {border};margin:0;padding-left:16px;color:{fg};opacity:.85}}\n\
</style></head><body><article>{content}</article></body></html>\n"
    );
    Ok(page.into_bytes())
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn css(color: masonry::peniko::Color) -> String {
    let [r, g, b, _] = color.to_rgba8().to_u8_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn paper(title: &str, body: crop::Rope, smart: Smart, embeds: Option<Loading>) -> Result<Vec<u8>, String> {
    let width = crate::pdf::content_width().floor();
    let resolver = embeds.as_ref().map(|(e, _)| Arc::new(e.clone()) as Arc<dyn Resolver>);
    let heading = NewWidget::new(TextEditor::single_line(title).styled(style::editor_title)).with_class(style::EDITOR_TEXT);
    let text = NewWidget::new(TextEditor::entire(body).printed().styled(style::editor_text).markdown().with_resolver(resolver).with_smart(smart)).with_class(style::EDITOR_TEXT);
    let id = text.id();
    let column = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(heading).with_fixed_spacer(masonry::layout::Length::px(size::SPACE_16)).with_fixed(text);
    let options = RenderRootOptions {
        default_properties: Arc::new(theme::default_properties()),
        use_system_fonts: true,
        size_policy: WindowSizePolicy::User,
        size: PhysicalSize::new(width as u32, crate::pdf::page_height() as u32),
        scale_factor: 1.0,
        test_font: None,
    };
    let mut root = RenderRoot::new(NewWidget::new(column).with_class(style::EDITOR).erased(), |_| {}, options);
    theme::register_fonts(&mut root);
    let _ = root.redraw();
    if let Some((embeds, changes)) = &embeds {
        let until = Instant::now() + LOADING;
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            if embeds.take_changed() {
                root.edit_widget(id, |mut w| TextEditor::refresh_embeds(&mut w.downcast()));
                let _ = root.redraw();
            } else if !embeds.busy() || changes.recv_timeout(left).is_err() {
                break;
            }
        }
    }
    let frame = |root: &RenderRoot| root.get_widget(id).map(|w| w.ctx().bounding_box());
    let height = frame(&root).map_or(0.0, |b| b.y1).ceil();
    root.handle_window_event(WindowEvent::Resize(PhysicalSize::new(width as u32, height as u32 + 1)));
    let _ = root.redraw();
    root.edit_widget(id, |mut w| w.ctx.request_paint_only());
    let (layers, _) = root.redraw();
    let top = frame(&root).map_or(0.0, |b| b.y0);
    let breaks: Vec<f64> = root.get_widget(id).and_then(|w| w.downcast::<TextEditor>().map(|e| e.inner().breaks())).unwrap_or_default().into_iter().map(|b| top + b).collect();
    crate::pdf::write(&layers, &crate::pdf::pages(&breaks, height), theme::current().editor_bg)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_export_contains_markdown_tables_and_links() {
        let html = render_html(
            "A & B",
            "# Title\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n[link](https://example.com)\n",
            "#ffffff",
            "#111111",
            "#0055aa",
            "#dddddd",
        )
        .unwrap();
        let text = String::from_utf8(html).unwrap();
        assert!(text.contains("<title>A &amp; B</title>"));
        assert!(text.contains("<table>"));
        assert!(text.contains("<a href=\"https://example.com\">link</a>"));
        assert!(text.contains("background:#ffffff"));
    }
}

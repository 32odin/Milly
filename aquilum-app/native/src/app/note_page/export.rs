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

struct ExportLabels {
    caption: Box<dyn Fn(usize, &str) -> String>,
    reference: Box<dyn Fn(usize) -> String>,
    figures: String,
}

impl ExportLabels {
    fn new() -> Self {
        ExportLabels {
            caption: Box::new(|_, caption| caption.to_owned()),
            reference: Box::new(|_| String::new()),
            figures: String::new(),
        }
    }

    fn labels(&self) -> milly_export::Labels<'_> {
        milly_export::Labels { caption: &*self.caption, reference: &*self.reference, figures: &self.figures }
    }
}

struct ExportReady {
    note: PathBuf,
    body: String,
    title: String,
    vault_root: Option<PathBuf>,
    colors: milly_export::Colors,
    metrics: milly_export::Metrics,
    mermaid_next: bool,
    mermaid_appearance: milly_export::MermaidAppearance,
}

#[derive(Clone, Copy)]
enum StyledExport {
    Html,
    Docx,
}

impl StyledExport {
    fn splash_key(self) -> &'static str {
        match self {
            Self::Html => "editor.exportHtml",
            Self::Docx => "editor.exportDocx",
        }
    }

    fn job(self) -> &'static str {
        match self {
            Self::Html => "Экспорт HTML",
            Self::Docx => "Экспорт DOCX",
        }
    }

    fn render(self, ready: &ExportReady, labels: &ExportLabels) -> Result<Vec<u8>, String> {
        let labels = labels.labels();
        let options = milly_export::ExportOptions {
            mermaid_next: ready.mermaid_next,
            mermaid_appearance: ready.mermaid_appearance,
            ..milly_export::ExportOptions::default()
        };
        match self {
            Self::Html => milly_export::html_with_style(&ready.title, &ready.body, &ready.colors, &ready.metrics, &ready.note, ready.vault_root.as_deref(), &labels, options),
            Self::Docx => milly_export::docx_with_style(&ready.title, &ready.body, &ready.colors, &ready.metrics, &ready.note, ready.vault_root.as_deref(), &labels, options),
        }
    }

    fn picked(self, result: Result<(), String>) -> Picked {
        match self {
            Self::Html => Picked::HtmlExported(result),
            Self::Docx => Picked::DocxExported(result),
        }
    }
}

impl App {
    fn export_ready(&self) -> Option<ExportReady> {
        let note = self.note.as_ref().map(|n| n.path.clone())?;
        let body = self.body().to_string();
        let title = stem(&note);
        let vault_root = self.tree.root().map(Path::to_path_buf);
        let theme = theme::current();
        let config = self.workspace.core.settings.get_config();
        let mermaid_next = config.editor.mermaid_engine == "next";
        let mermaid_appearance = crate::ui::editor::appearance_from_settings(&config.editor);
        Some(ExportReady { note, body, title, vault_root, colors: export_colors(&theme), metrics: export_metrics(), mermaid_next, mermaid_appearance })
    }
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

    fn deliver_styled(&mut self, root: &mut RenderRoot, dest: Destination, format: StyledExport) {
        let Some(ready) = self.export_ready() else { return };
        super::super::update::splash(root, &mut self.update.exporting, Some((t(format.splash_key()), dest.to_string(), None)));
        self.own(jobs::deliver(format.job(), self.picked_tx.clone(), &self.workspace.wake, move || {
            let labels = ExportLabels::new();
            let written = format.render(&ready, &labels).and_then(|bytes| dest.write(&bytes));
            Some(format.picked(written.map_err(|error| format!("{dest}: {error}"))))
        }));
    }

    pub(in crate::app) fn write_html(&mut self, root: &mut RenderRoot, dest: Destination) {
        self.deliver_styled(root, dest, StyledExport::Html);
    }

    pub(in crate::app) fn html_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в HTML: {error}");
            self.inform(root, Confirmed::ExportHtml, &t("editor.exportHtml"), &error, &t("common.retry"), true);
        }
    }

    /// Заставка уходит; если PDF не записан — окно с ошибкой и повтором, а не только строка в журнале (issue #75).
    pub(in crate::app) fn export_docx(&mut self, _root: &mut RenderRoot) {
        let Some(note) = self.note.as_ref().map(|n| n.path.clone()) else { return };
        let name = format!("{}.docx", stem(&note));
        self.pick(move || crate::native_dialog::save_file("DOCX", &["docx"], &name).map(|dest| Picked::Docx(note, dest)));
    }

    pub(in crate::app) fn write_docx(&mut self, root: &mut RenderRoot, dest: Destination) {
        self.deliver_styled(root, dest, StyledExport::Docx);
    }

    pub(in crate::app) fn docx_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в DOCX: {error}");
            self.inform(root, Confirmed::ExportDocx, &t("editor.exportDocx"), &error, &t("common.retry"), true);
        }
    }

    pub(in crate::app) fn pdf_written(&mut self, root: &mut RenderRoot, written: Result<(), String>) {
        super::super::update::splash(root, &mut self.update.exporting, None);
        if let Err(error) = written {
            report!("не экспортирован в PDF: {error}");
            self.inform(root, Confirmed::ExportPdf, &t("pdfExport.failed"), &error, &t("common.retry"), true);
        }
    }
}

pub(in crate::app) fn render(title: &str, body: crop::Rope, smart: Smart, embeds: Option<Loading>) -> Result<Vec<u8>, String> {
    theme::printing(|| paper(title, body, smart, embeds))
}

fn css(color: masonry::peniko::Color) -> String {
    let [r, g, b, _] = color.to_rgba8().to_u8_array();
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn css_over(color: masonry::peniko::Color, base: masonry::peniko::Color) -> String {
    let alpha = f64::from(color.components[3]).clamp(0.0, 1.0);
    let bottom = base.to_rgba8().to_u8_array();
    let top = color.to_rgba8().to_u8_array();
    let mix = |at: usize| (f64::from(bottom[at]) * (1.0 - alpha) + f64::from(top[at]) * alpha).round() as u8;
    format!("#{:02x}{:02x}{:02x}", mix(0), mix(1), mix(2))
}

fn export_metrics() -> milly_export::Metrics {
    let font = theme::editor_font_settings();
    let size = f64::from(font.size);
    let max_width = (f64::from(font.max_width_ch) * size * 0.62).clamp(560.0, 900.0);
    milly_export::Metrics {
        font_size: size,
        line_height: f64::from(font.line_height),
        max_width,
        radius: crate::ui::tokens::size::RADIUS_2XL,
    }
}

fn export_colors(theme: &crate::ui::tokens::Theme) -> milly_export::Colors {
    let base = theme.bg_canvas;
    milly_export::Colors {
        bg: css(base),
        fg: css(theme.text_primary),
        heading: css(theme.text_primary),
        muted: css(theme.text_secondary),
        link: css(theme.text_link),
        border: css_over(theme.border_default, base),
        subtle: css_over(theme.border_subtle, base),
        surface: css_over(theme.panel_bg, base),
        surface_strong: css_over(theme.editor_table_header_bg, base),
        surface_stripe: css_over(theme.bg_surface_subtle, base),
        code_bg: css_over(theme.editor_code_bg, base),
        quote_border: css(theme.bg_accent),
        highlight_default: css(theme.list_callout_highlight),
        highlight_red: css(theme.highlight_red),
        highlight_orange: css(theme.highlight_orange),
        highlight_yellow: css(theme.highlight_yellow),
        highlight_blue: css(theme.highlight_blue),
        highlight_green: css(theme.highlight_green),
        highlight_purple: css(theme.highlight_purple),
    }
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

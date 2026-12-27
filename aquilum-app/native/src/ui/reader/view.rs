use super::*;

impl ReaderView {
    pub fn new(session: Session, settings: Settings, total: u32, active: Option<String>) -> (NewWidget<Self>, ReaderIds) {
        Self::build(Content::Flow(Box::new(session)), settings, total, true, active)
    }

    pub fn new_pdf(session: crate::reader::pdf::Session, settings: Settings, total: u32) -> (NewWidget<Self>, ReaderIds) {
        Self::build(Content::Pdf(Box::new(session)), settings, total, false, None)
    }

    fn build(session: Content, settings: Settings, total: u32, can_quote: bool, active: Option<String>) -> (NewWidget<Self>, ReaderIds) {
        let pdf_controls: Vec<_> = if session.pdf().is_some() {
            [(icons::CHEVRON_LEFT, "previousPage"), (icons::CHEVRON_RIGHT, "nextPage"), (icons::MINUS, "zoomOut"), (icons::PLUS, "zoomIn"), (icons::MOVE_HORIZONTAL, "fitWidth"), (icons::FILE, "fitPage")]
                .into_iter().map(|(icon, key)| NewWidget::new(IconButton::new(icon, t(&format!("reader.pdf.{key}"))))).collect()
        } else { Vec::new() };
        let quote_button = can_quote.then(|| NewWidget::new(TextButton::new(t("reader.quote"), Variant::Primary).size(ControlSize::S)));
        let ids = ReaderIds { quote: quote_button.as_ref().map(NewWidget::id), pdf: pdf_controls.iter().map(NewWidget::id).collect() };
        let view = ReaderView {
            session,
            pdf_controls: pdf_controls.into_iter().map(NewWidget::to_pod).collect(),
            pdf_drag: None,
            pdf_bar: Rect::ZERO,
            settings,
            total: total.max(1),
            fraction: 0.0,
            report: true,
            wheel: 0.0,
            swipe: None,
            room: Rect::ZERO,
            pages_line: Line::default(),
            area: Size::ZERO,
            laid: Size::ZERO,
            resized: None,
            body: Rect::ZERO,
            hover: None,
            zones: std::array::from_fn(|_| crate::ui::widgets::Tween::new(0.0, crate::ui::widgets::FAST, crate::ui::motion::EASE_DEFAULT)),
            selection: None,
            selecting: false,
            quotes: Vec::new(),
            marks: None,
            active,
            hovered: None,
            quote_rects: Vec::new(),
            labels: Vec::new(),
            quote_button: quote_button.map(NewWidget::to_pod),
            toolbar: Rect::ZERO,
            preview: Rect::ZERO,
            preview_line: Line::default(),
            mark_lines: Vec::new(),
            panel_items: Vec::new(),
            panel_kind: PanelKind::Sources,
            panel_open: false,
            panel_rect: Rect::ZERO,
            panel_hit: Vec::new(),
            panel_lines: Vec::new(),
            panel_title_line: Line::default(),
            panel_empty_line: Line::default(),
        };
        (NewWidget::new(view), ids)
    }

    pub fn set_settings(this: &mut WidgetMut<'_, Self>, settings: Settings) {
        if this.widget.settings != settings {
            this.widget.settings = settings;
            this.widget.report = true;
            this.ctx.request_layout();
        }
    }

    pub fn set_quotes(this: &mut WidgetMut<'_, Self>, quotes: Vec<(String, String)>) {
        this.widget.quotes = quotes;
        this.widget.marks = None;
        this.ctx.request_paint_only();
    }

    pub fn set_sources(this: &mut WidgetMut<'_, Self>, items: Vec<PanelItem>) {
        if this.widget.panel_kind != PanelKind::Sources {
            return;
        }
        Self::set_panel(this, items);
    }

    pub fn set_panel(this: &mut WidgetMut<'_, Self>, items: Vec<PanelItem>) {
        this.widget.panel_items = items;
        this.widget.panel_lines.clear();
        this.widget.panel_hit.clear();
        this.ctx.request_paint_only();
    }

    pub fn panel_kind(&self) -> PanelKind {
        self.panel_kind
    }

    pub fn set_panel_kind(this: &mut WidgetMut<'_, Self>, kind: PanelKind) {
        if this.widget.panel_kind != kind {
            this.widget.panel_kind = kind;
            this.widget.panel_lines.clear();
            this.widget.panel_hit.clear();
            this.ctx.request_paint_only();
        }
    }

    pub fn open_panel(this: &mut WidgetMut<'_, Self>) {
        if !this.widget.panel_open {
            this.widget.panel_open = true;
            this.widget.panel_hit.clear();
            this.ctx.request_layout();
        }
    }

    pub fn close_panel(this: &mut WidgetMut<'_, Self>) {
        if this.widget.panel_open {
            this.widget.panel_open = false;
            this.widget.panel_hit.clear();
            this.widget.panel_rect = Rect::ZERO;
            this.ctx.request_layout();
        }
    }

    pub fn contents(this: &mut WidgetMut<'_, Self>) -> Vec<PanelItem> {
        let Some(chapters) = this.widget.session.chapters() else { return Vec::new() };
        chapters
            .into_iter()
            .enumerate()
            .map(|(index, (title, cfi))| PanelItem {
                title: title
                    .filter(|title| !title.trim().is_empty())
                    .unwrap_or_else(|| crate::i18n::t_with("reader.linkChapter", &[("number", &(index + 1).to_string())])),
                cfi,
                quote: false,
            })
            .collect()
    }

    pub fn clear_selection(this: &mut WidgetMut<'_, Self>) {
        if this.widget.selection.take().is_some() {
            this.ctx.request_layout();
        }
    }

    pub fn quote(&self) -> Option<(String, String)> {
        let (from, to) = self.ordered()?;
        let text = self.session.text(from, to);
        let cfi = self.session.range_cfi(from, to)?;
        (!text.is_empty()).then_some((text, cfi))
    }

    pub fn position(&self) -> Option<(u32, String, f64)> {
        let (position, fraction) = self.session.location()?;
        Some((self.total, position, fraction))
    }

    pub fn page_location(&self) -> Option<(u32, u32, String)> {
        let (_, cfi, _) = self.position()?;
        Some((self.current().max(1), self.total, cfi))
    }

    pub fn chapter_location(&self) -> Option<(usize, Option<String>, String)> {
        self.session.chapter()
    }

    pub fn timestamp_location(&self) -> Option<(String, String)> {
        let (_, cfi, _) = self.position()?;
        crate::reader::sources::timestamp_label(&cfi).map(|label| (label, cfi))
    }

    #[cfg(test)]
    pub fn panel_open(&self) -> bool {
        self.panel_open
    }

    #[cfg(test)]
    pub fn panel_boxes(&self) -> Vec<Rect> {
        self.panel_hit.iter().map(|(rect, _)| *rect).collect()
    }

    #[cfg(test)]
    pub fn panel_titles(&self) -> Vec<String> {
        self.panel_items.iter().map(|item| item.title.clone()).collect()
    }

    pub(super) fn ordered(&self) -> Option<(Spot, Spot)> {
        let (a, b) = self.selection?;
        (a != b).then(|| if a < b { (a, b) } else { (b, a) })
    }

    pub(super) fn marks(&mut self) -> &[(Spot, Spot, String, String)] {
        let section = self.session.section();
        if self.marks.as_ref().is_none_or(|(s, _)| *s != section) {
            let resolved = self.quotes.iter().filter_map(|(cfi, label)| self.session.resolve(cfi).map(|(a, b)| (a, b, cfi.clone(), label.clone()))).collect();
            self.marks = Some((section, resolved));
        }
        &self.marks.as_ref().expect("метки посчитаны выше").1
    }

    pub(super) fn quote_shapes(&mut self) -> Vec<(Vec<Rect>, String, String)> {
        let marks = self.marks().to_vec();
        marks.into_iter().map(|(a, b, cfi, label)| (self.session.rects(a, b), cfi, label)).filter(|(rects, ..)| !rects.is_empty()).collect()
    }

    pub(super) fn quote_fill(&self, index: usize, cfi: &str) -> masonry::peniko::Color {
        let tm = theme::current();
        if self.active.as_deref() == Some(cfi) {
            tm.reader_quote_active_bg
        } else if self.hovered == Some(index) {
            tm.reader_quote_hover_bg
        } else {
            tm.reader_quote_bg
        }
    }

    pub(super) fn set_quote_hover(&mut self, ctx: &mut EventCtx<'_>, hovered: Option<usize>) {
        if hovered != self.hovered {
            self.hovered = hovered;
            ctx.request_paint_only();
        }
    }

    #[cfg(test)]
    pub fn laid_width(&self) -> f64 {
        self.laid.width
    }

    #[cfg(test)]
    pub fn label_rects(&self) -> Vec<Rect> {
        self.labels.iter().map(|(r, _)| *r).collect()
    }

    #[cfg(test)]
    pub fn quote_boxes(&self) -> Vec<(String, Vec<Rect>)> {
        let offset = self.body.origin().to_vec2();
        self.quote_rects.iter().map(|(cfi, rects)| (cfi.clone(), rects.iter().map(|r| *r + offset).collect())).collect()
    }

    pub(super) fn paper_rect(&self) -> Option<Rect> {
        if self.is_pdf() || self.body.width() <= 1.0 {
            return None;
        }
        let offset = self.body.origin().to_vec2();
        let mut bounds: Option<Rect> = None;
        for (rect, ..) in self.session.visible() {
            let rect = rect + offset;
            bounds = Some(match bounds {
                Some(current) => current.union(rect),
                None => rect,
            });
        }
        let bounds = bounds?;
        let card = bounds.inflate(size::SPACE_24, size::SPACE_20);
        let limit = Rect::new(
            self.room.x0 + size::SPACE_8,
            self.room.y0,
            self.room.x1 - size::SPACE_8,
            (self.body.y1 - size::SPACE_4).max(self.room.y0),
        );
        let card = card.intersect(limit);
        (card.width() > 1.0 && card.height() > 1.0).then_some(card)
    }

    pub(super) fn progress_rects(&self) -> Option<(Rect, Rect)> {
        if self.room.width() <= 0.0 || (self.total <= 1 && self.fraction <= 0.0) {
            return None;
        }
        let height = size::READER_PROGRESS_HEIGHT;
        let track = Rect::new(self.room.x0, self.room.y0, self.room.x1, self.room.y0 + height);
        let fraction = self.fraction.clamp(0.0, 1.0);
        let fill = Rect::new(track.x0, track.y0, track.x0 + track.width() * fraction, track.y1);
        Some((track, fill))
    }

    #[cfg(test)]
    pub fn paper_box(&self) -> Option<Rect> {
        self.paper_rect()
    }

    #[cfg(test)]
    pub fn progress_boxes(&self) -> Option<(Rect, Rect)> {
        self.progress_rects()
    }

    pub(super) fn current(&self) -> u32 {
        if let Some(pdf) = self.session.pdf() { return pdf.current().min(pdf.total()); }
        ((self.fraction.clamp(0.0, 1.0) * f64::from(self.total)).round() as u32).min(self.total)
    }

    pub(super) fn footer() -> f64 {
        Self::line_height() + size::SPACE_8 * 2.0
    }

    pub(super) fn line_height() -> f64 {
        (f64::from(theme::ui_font_settings().size) * number::FONT_LINE_HEIGHT_NORMAL).round()
    }
}

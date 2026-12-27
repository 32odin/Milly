use super::*;

impl ReaderView {
    pub(super) fn draw(&mut self, ctx: &mut PaintCtx<'_>, painter: &mut Painter<'_>) {
        let tm = theme::current();
        let line = Self::line_height();
        let pages = format!("{} / {}", self.current(), self.total);
        if let Some((track, fill)) = self.progress_rects() {
            painter.fill(track, tm.bg_surface_subtle).draw();
            if fill.width() > 0.0 {
                painter.fill(fill, tm.bg_accent).draw();
            }
        }
        let layout = self.pages_line.layout(ctx, &pages, self.room.width(), Style::ui(line));
        let at = (self.room.center().x - f64::from(layout.width()) / 2.0, self.room.y1 - Self::footer() + size::SPACE_8);
        render_text(painter, Affine::translate(at), layout, &[tm.text_tertiary.into()], true);
        if self.is_pdf() {
            self.draw_pdf(ctx, painter);
        } else {
        if let Some(card) = self.paper_rect() {
            let shape = RoundedRect::from_rect(card, size::RADIUS_2XL);
            box_shadow(painter, shape, tm.elevation_md);
            painter.fill(shape, tm.bg_surface).draw();
            painter.stroke(
                &crate::ui::style::inside_border(card, size::RADIUS_2XL),
                &Stroke::new(size::BORDER_1),
                tm.border_subtle,
            ).draw();
        }
        let body = self.body;
        let offset = body.origin().to_vec2();
        let marks = self.quote_shapes();
        self.quote_rects = marks.iter().map(|(rects, cfi, _)| (cfi.clone(), rects.clone())).collect();
        let selection = self.ordered().map(|(a, b)| self.session.rects(a, b)).unwrap_or_default();
        painter.with_fill_clip(body, |painter| {
            for (index, (rects, cfi, _)) in marks.iter().enumerate() {
                let fill = self.quote_fill(index, cfi);
                for r in rects {
                    painter.fill(*r + offset, fill).draw();
                }
            }
            for r in &selection {
                painter.fill(*r + offset, tm.selection_bg).draw();
            }
        });
        let palette = [tm.text_primary.into(), tm.text_secondary.into()];
        let items = self.session.items();
        painter.with_fill_clip(body, |painter| {
            for (rect, y0, column) in self.session.visible() {
                for piece in &column.pieces {
                    let band = Rect::new(rect.x0 - size::SPACE_24, body.y0 + y0 + piece.y, rect.x1 + size::SPACE_24, body.y0 + y0 + piece.y + (piece.to - piece.from));
                    if band.y1 < body.y0 || band.y0 > body.y1 {
                        continue;
                    }
                    let origin = Vec2::new(rect.x0, band.y0 - piece.from);
                    match &items[piece.item] {
                        Item::Text { x, .. } => {
                            let Some(layout) = self.session.layout(piece.item) else { continue };
                            let at = Affine::translate(origin + Vec2::new(*x, 0.0));
                            let whole = piece.from <= 0.5 && piece.to >= f64::from(layout.height()) - 0.5;
                            if whole {
                                render_text(painter, at, layout, &palette, true);
                            } else {
                                painter.with_fill_clip(band, |painter| render_text(painter, at, layout, &palette, true));
                            }
                        }
                        Item::Image { size: shown, .. } => {
                            let Some(image) = self.session.image(piece.item) else { continue };
                            let k = shown.width / f64::from(image.image.width);
                            let x = rect.x0 + ((rect.width() - shown.width) / 2.0).max(0.0);
                            painter.with_fill_clip(band, |painter| painter.draw_image(image, Affine::translate((x, band.y0 - piece.from)) * Affine::scale(k)));
                        }
                        Item::Rule => {
                            let y = band.y0 + 0.5;
                            painter.stroke(&Segment::new((rect.x0, y), (rect.x1, y)), &Stroke::new(size::BORDER_1), tm.border_subtle).draw();
                        }
                    }
                }
            }
        });

        self.labels.clear();
        self.mark_lines.resize_with(marks.len(), Line::default);
        let mark_size = f64::from(self.settings.size) * MARK_SCALE;
        for ((rects, cfi, label), line) in marks.iter().zip(&mut self.mark_lines) {
            let Some(last) = rects.last().map(|r| *r + offset) else { continue };
            let style = Style { size: mark_size as f32, weight: self.settings.weight, line_height: mark_size };
            let layout = line.layout(ctx, label, f64::MAX, style);
            let at = Point::new(last.x1 + f64::from(self.settings.size) * 0.15, last.y0 + (last.height() - f64::from(self.settings.size)) / 2.0);
            render_text(painter, Affine::translate(at.to_vec2()), layout, &[tm.text_accent.into()], true);
            self.labels.push((Rect::from_origin_size(at, Size::new(f64::from(layout.width()), mark_size)).inflate(4.0, 4.0), cfi.clone()));
        }

        if self.zones.iter().any(|z| z.value() > 0.0) {
            let hover = self.hover.flatten();
            let nav = keymap::pointer::page_zone(PointerType::Mouse, body.width());
            let reach = self.session.visible().first().map_or(nav, |(column, ..)| column.x0.min(nav)) / 2.0;
            for (side, zone_alpha) in [(Side::Prev, self.zones[0].value()), (Side::Next, self.zones[1].value())] {
                let x = if side == Side::Prev { body.x0 + reach } else { body.x1 - reach };
                let active = hover == Some(side);
                let color = if active { tm.text_primary } else { tm.text_secondary }.multiply_alpha(zone_alpha as f32);
                let icon = if side == Side::Prev { icons::CHEVRON_LEFT } else { icons::CHEVRON_RIGHT };
                let glyph = size::READER_PAGE_ICON_SIZE;
                icon.draw(painter, Point::new(x, body.center().y) - Vec2::new(glyph / 2.0, glyph / 2.0), glyph, number::READER_PAGE_ICON_STROKE, color);
            }
        }

        }

        if self.quote_button.is_some() && self.ordered().is_some() && !self.selecting {
            let shape = RoundedRect::from_rect(self.toolbar, size::RADIUS_XL);
            box_shadow(painter, shape, tm.elevation_md);
            painter.fill(shape, tm.bg_surface).draw();
            painter.stroke(&crate::ui::style::inside_border(self.toolbar, size::RADIUS_XL), &Stroke::new(size::BORDER_1), tm.border_subtle).draw();
            let (from, to) = self.ordered().expect("выделение проверено выше");
            let text = self.session.text(from, to);
            let line = Self::line_height();
            let layout = self.preview_line.layout(ctx, &text, self.preview.width().max(1.0), Style::ui(line));
            render_text(painter, Affine::translate((self.preview.x0, self.preview.y0 + ((self.preview.height() - line) / 2.0).round())), layout, &[tm.text_secondary.into()], true);
        }
        self.draw_panel(ctx, painter);
    }

    fn draw_panel(&mut self, ctx: &mut PaintCtx<'_>, painter: &mut Painter<'_>) {
        if !self.panel_open || self.panel_rect.width() <= 1.0 || self.panel_rect.height() <= 1.0 {
            return;
        }
        let rect = self.panel_rect;
        let tm = theme::current();
        let pad = size::SPACE_12;
        let width = (rect.width() - pad * 2.0).max(1.0);
        let line_height = Self::line_height();
        let shape = RoundedRect::from_rect(rect, size::RADIUS_XL);
        box_shadow(painter, shape, tm.elevation_md);
        painter.fill(shape, tm.bg_surface).draw();
        painter.stroke(&crate::ui::style::inside_border(rect, size::RADIUS_XL), &Stroke::new(size::BORDER_1), tm.border_subtle).draw();
        let title = t(match self.panel_kind {
            PanelKind::Sources => "reader.sourcesTitle",
            PanelKind::Contents => "reader.contentsTitle",
        });
        let style = Style { weight: number::FONT_WEIGHT_UI_STRONG as f32, ..Style::ui(line_height) };
        let title_layout = self.panel_title_line.layout(ctx, &title, width, style);
        render_text(
            painter,
            Affine::translate((rect.x0 + pad, rect.y0 + pad)),
            title_layout,
            &[tm.text_primary.into()],
            true,
        );
        let mut y = rect.y0 + pad + f64::from(title_layout.height()) + size::SPACE_8;
        self.panel_hit.clear();
        if self.panel_items.is_empty() {
            let empty = t(match self.panel_kind {
                PanelKind::Sources => "reader.sourcesEmpty",
                PanelKind::Contents => "reader.contentsEmpty",
            });
            let layout = self.panel_empty_line.layout(ctx, &empty, width, Style::ui(line_height));
            render_text(
                painter,
                Affine::translate((rect.x0 + pad, y)),
                layout,
                &[tm.text_tertiary.into()],
                true,
            );
            return;
        }
        let count = self.panel_items.len();
        if self.panel_lines.len() < count {
            self.panel_lines.resize_with(count, Line::default);
        }
        for index in 0..count {
            let item = self.panel_items[index].clone();
            let layout = self.panel_lines[index].layout(ctx, &item.title, width, Style::ui(line_height));
            let height = f64::from(layout.height()).max(line_height);
            if y + height > rect.y1 - pad {
                break;
            }
            let color = if item.quote { tm.text_secondary } else { tm.text_accent };
            render_text(
                painter,
                Affine::translate((rect.x0 + pad, y)),
                layout,
                &[color.into()],
                true,
            );
            let row = Rect::new(
                rect.x0 + size::SPACE_4,
                y - size::SPACE_4,
                rect.x1 - size::SPACE_4,
                y + height + size::SPACE_4,
            );
            self.panel_hit.push((row, index));
            y += height + size::SPACE_6;
        }
    }
}

use super::*;
use crate::ui::editor::resolve::Request;

impl TextEditor {
    fn link_at(&self, point: Point) -> Option<&crate::ui::editor::markdown::Link> {
        self.index_at(point)?;
        self.doc.link_at(point - self.shift())
    }

    fn link_hover_at(&self, point: Point) -> Option<(Rect, String)> {
        self.index_at(point)?;
        self.doc
            .link_hover_at(point - self.shift())
            .map(|(rect, link)| (rect + self.shift(), link.target.clone()))
    }

    fn warning_at(&self, point: Point) -> Option<(Rect, String)> {
        self.index_at(point)?;
        let (spot, text) = self.doc.warning_at(point - self.shift())?;
        Some((spot + self.shift(), text.to_owned()))
    }

    fn task_at(&self, point: Point) -> Option<(Range<usize>, bool)> {
        let i = self.index_at(point)?;
        let p = self.doc.paragraph(i);
        let (range, done) = p.block.item()?.task()?;
        if p.laid().is_none() || matches!(p.fold, Fold::Head | Fold::Member) || markdown::Part::Task.shown(p.decor().selection.as_ref(), &range) {
            return None;
        }
        let rect = self.sheet().checkbox(i, range.start);
        rect.contains(point).then_some((p.start + range.start + 1..p.start + range.end - 1, done))
    }

    fn card_at(&self, point: Point) -> Option<(usize, &crate::ui::editor::embed::Drawing, Point)> {
        match self.head_embed_at(point)? {
            (p, crate::ui::editor::embed::View::Drawing(drawing), local) => Some((p.start, drawing, local + Vec2::new(drawing.scrolled(self.embed_scroll_x(p.start)), 0.0))),
            _ => None,
        }
    }

    fn card_action_at(&self, point: Point) -> Option<crate::ui::editor::embed::Action> {
        self.card_at(point).and_then(|(_, drawing, local)| drawing.action_at(local).cloned())
    }

    fn card_link_at(&self, point: Point) -> Option<(usize, usize)> {
        self.card_at(point).and_then(|(start, drawing, local)| drawing.link_at(local).map(|hit| (start, hit)))
    }

    /// Diagram element under a point, including both the folded preview card
    /// and the live unframed preview drawn under open Mermaid source.
    fn source_hit_at(&self, point: Point) -> Option<(usize, crate::ui::editor::embed::SourceHit)> {
        if self.readonly || self.doc.markdown.is_none() {
            return None;
        }
        if let Some((start, drawing, local)) = self.card_at(point)
            && let Some(hit) = drawing.source_at(local)
        {
            return Some((start, hit));
        }
        let fonts = self.doc.markdown.as_ref()?;
        let i = self.index_at(point)?;
        if !self.doc.block(i).is_code() {
            return None;
        }
        let code = self.sheet().code(i, fonts);
        if self.doc.paragraph(code.last).fold != Fold::Below || !code.panel.contains(point) {
            return None;
        }
        let p = self.doc.paragraph(code.first);
        let Some(crate::ui::editor::embed::View::Drawing(drawing)) = p.embed.map(|e| &e.view) else {
            return None;
        };
        let top = code.panel.y1 - drawing.height;
        if point.y < top || point.y > code.panel.y1 {
            return None;
        }
        let x = self.sheet().embed_x(code.first);
        if point.x < x || point.x > x + drawing.content_width() {
            return None;
        }
        let local = Point::new(point.x - x, point.y - top);
        let hit = drawing.source_at(local)?;
        Some((p.start, hit))
    }

    fn source_line_number(&self, block_start: usize, local_line: usize) -> Option<usize> {
        let line = self.doc.at_offset(block_start);
        let p = self.doc.paragraph(line);
        if p.start != block_start || !self.doc.block(line).is_code() {
            return None;
        }
        let (first, last) = self.doc.code_run(line);
        let fenced = |j: usize| matches!(self.doc.block(j), Block::Code { fence: true, .. });
        let body_first = first + usize::from(fenced(first));
        let body_last = last - usize::from(last > first && fenced(last));
        let at = body_first + local_line;
        (at <= body_last && at < self.doc.line_count()).then_some(at)
    }

    pub(super) fn hover_text(&mut self, ctx: &mut EventCtx<'_>, point: Point) {
        self.bar_hover(ctx, point);
        let warning = self.warning_at(point);
        let hovered = if warning.is_none() { self.link_hover_at(point) } else { None };
        let source = if self.smart.mermaid_hover_highlight && warning.is_none() && hovered.is_none() {
            self.source_hit_at(point)
        } else {
            None
        };
        let current = source.as_ref().map(|(start, hit)| (*start, hit.line));

        if current != self.hovered_source {
            self.hovered_source = current;
            ctx.request_render();
        }
        match (warning, hovered, source) {
            (Some((spot, text)), _, _) => {
                self.preview_target = None;
                self.tip_text = text;
                self.tip.aim(ctx, Some(spot));
            }
            (None, Some((spot, target)), _) => {
                if self.preview_target.as_deref() != Some(target.as_str()) {
                    self.preview_target = Some(target.clone());
                    let preview = self
                        .doc
                        .figure_preview(&target)
                        .or_else(|| self.doc.resolver.as_ref().and_then(|resolver| resolver.preview(&target)))
                        .unwrap_or_else(|| target.clone());
                    self.tip_text = preview;
                }
                self.tip.aim(ctx, Some(spot));
            }
            (None, None, Some((_, hit))) => {
                self.preview_target = None;
                self.tip_text = format!("Line {} · {}", hit.line + 1, hit.text);
                self.tip.aim(ctx, Some(Rect::new(point.x, point.y, point.x + size::BORDER_1, point.y + size::BORDER_1)));
            }
            (None, None, None) => {
                self.preview_target = None;
                self.tip.aim(ctx, None);
            }
        }
        let link = self.button_at(point);
        if link != self.hovered_link {
            self.hovered_link = link;
            ctx.request_render();
        }
    }

    fn button_at(&self, point: Point) -> Option<(usize, usize)> {
        self.card_link_at(point).or(self.copy_hover(point).map(|start| (start, 0)))
    }

    pub(super) fn hand(&self, point: Point) -> bool {
        self.link_at(point).is_some()
            || (!self.readonly
                && (self.task_at(point).is_some()
                    || (self.smart.mermaid_hover_highlight && self.source_hit_at(point).is_some())))
            || self.card_action_at(point).is_some()
            || self.button_at(point).is_some()
    }

    pub(super) fn source_click(&mut self, ctx: &mut EventCtx<'_>, point: Point) -> bool {
        let Some((start, hit)) = self.source_hit_at(point) else { return false };
        let Some(line) = self.source_line_number(start, hit.line) else { return false };
        let offset = self.doc.paragraph(line).start;
        self.anchor = offset;
        self.focus = offset;
        self.affinity = Affinity::Downstream;
        self.column = None;
        self.unit = None;
        self.hovered_source = None;
        ctx.request_focus();
        self.refresh(ctx);
        ctx.set_handled();
        true
    }

    pub(super) fn paint_link_hover(&self, painter: &mut Painter<'_>, i: usize) {
        let p = self.doc.paragraph(i);
        if let Some((_, hit)) = self.hovered_link.filter(|(start, _)| *start == p.start)
            && let Some(crate::ui::editor::embed::View::Drawing(drawing)) = p.embed.map(|e| &e.view)
        {
            drawing.paint_hover(painter, self.embed_x(i) - drawing.scrolled(self.embed_scroll_x(p.start)), self.doc.top(i), hit);
        }
    }

    pub(super) fn card_click(&mut self, ctx: &mut EventCtx<'_>, point: Point, new_tab: bool) -> bool {
        let Some(resolver) = self.doc.resolver.clone() else { return false };
        let Some(action) = self.card_action_at(point) else { return false };
        resolver.request(match action {
            crate::ui::editor::embed::Action::Task { target, line } => Request::ToggleTask { target, line },
            crate::ui::editor::embed::Action::Link { target } => Request::Open { target, wiki: true, new_tab },
            crate::ui::editor::embed::Action::Read { file, page } => Request::Read { file, page },
            crate::ui::editor::embed::Action::InboxMove { target, folder } => Request::InboxMove { target, folder },
            crate::ui::editor::embed::Action::InboxTag { target, tag } => Request::InboxTag { target, tag },
            crate::ui::editor::embed::Action::InboxNew { folder } => Request::InboxNew { folder },
            crate::ui::editor::embed::Action::InboxUndo => Request::InboxUndo,
            crate::ui::editor::embed::Action::CardReview { target, rating } => Request::CardReview { target, rating },
        });
        ctx.set_handled();
        true
    }

    pub(super) fn toggle_task(&mut self, ctx: &mut EventCtx<'_>, point: Point) -> bool {
        let Some((mark, done)) = self.task_at(point) else { return false };
        self.dispatch(vec![(mark, if done { " " } else { "x" }.to_owned())], None, Kind::Other);
        ctx.set_handled();
        self.changed(ctx);
        true
    }

    pub(super) fn open_link(&mut self, ctx: &mut EventCtx<'_>, point: Point, new_tab: bool) -> bool {
        let Some(resolver) = self.doc.resolver.clone() else { return false };
        let Some(link) = self.link_at(point) else { return false };
        resolver.request(Request::Open { target: link.target.clone(), wiki: link.wiki, new_tab });
        ctx.set_handled();
        true
    }
}

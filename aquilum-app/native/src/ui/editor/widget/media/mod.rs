mod keys;
mod mouse;
#[cfg(feature = "memory-probe")]
mod probe;

use super::*;
use crate::ui::editor::embed::media::{self, EmbedLine, FULL};
use crate::ui::editor::embed::{MediaHit, MediaOverlay, MediaView, View};
use crate::ui::editor::resolve::Request;
use crate::ui::player::Session;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Resize { x0: f64, w0: f64, step: f64 },
    Crop { handle: Option<u8>, at: Point, from: [f64; 4] },
    Seek,
}

#[derive(Default)]
pub(super) struct MediaState {
    hover: Option<(usize, MediaHit)>,
    pub(super) selected: Option<usize>,
    crop: Option<(usize, [f64; 4])>,
    drag: Option<(usize, Drag)>,
    bar: Option<(usize, crate::ui::widgets::Intro)>,
    session: (usize, Session),
}

impl MediaState {
    pub(super) fn remap(&mut self, map: impl Fn(usize) -> usize) {
        self.hover = self.hover.map(|(start, hit)| (map(start), hit));
        self.selected = self.selected.map(&map);
        self.crop = self.crop.map(|(start, crop)| (map(start), crop));
        self.drag = self.drag.map(|(start, drag)| (map(start), drag));
        if let Some((start, _)) = &mut self.bar {
            *start = map(*start);
        }
        self.session.0 = map(self.session.0);
    }

    fn session(&mut self, start: usize) -> &mut Session {
        if self.session.0 != start {
            self.session = (start, Session::default());
        }
        &mut self.session.1
    }
}

impl TextEditor {
    pub(super) fn allows_media(&self) -> bool {
        if self.single_line || self.doc.markdown.is_none() {
            return false;
        }
        !matches!(self.doc.paragraph(self.doc.at_offset(self.focus)).block, Block::Code { .. } | Block::Meta | Block::Comment)
    }

    pub(super) fn media_view(&self, start: usize) -> Option<&MediaView> {
        let p = self.doc.paragraph(self.doc.at_offset(start));
        match (p.start == start, p.embed.map(|e| &e.view)) {
            (true, Some(View::Media(view))) => Some(view),
            _ => None,
        }
    }

    pub(super) fn media_under(&self, point: Point, reach: f64) -> Option<(usize, MediaHit)> {
        if self.doc.markdown.is_none() || !self.laid_out() {
            return None;
        }
        let i = self.doc.at_y(point.y.max(0.0));
        let p = self.doc.paragraph(i);
        let Some(View::Media(view)) = p.embed.map(|e| &e.view).filter(|_| matches!(p.fold, Fold::Head | Fold::Above)) else { return None };
        let local = self.embed_local(i, point);
        if local.y >= view.height {
            return None;
        }
        let overlay = self.media_overlay(p.start);
        Some((p.start, view.hit(local, &overlay, reach))).filter(|(_, hit)| *hit != MediaHit::Outside)
    }

    pub(super) fn paint_videos(&self, ctx: &mut PaintCtx<'_>, painter: &mut masonry::imaging::Painter<'_>) {
        let (first, last) = (self.doc.at_y(self.painted.0), self.doc.at_y(self.painted.1));
        for (i, top, _) in self.doc.placed(first..=last) {
            let p = self.doc.paragraph(i);
            let (Fold::Head | Fold::Above, Some(View::Media(view))) = (p.fold, p.embed.map(|e| &e.view)) else { continue };
            let overlay = self.media_overlay(p.start);
            let Some(state) = &overlay.video else { continue };
            let at = Vec2::new(self.embed_x(i), top);
            if let (Some(path), Some(image)) = (&view.path, &state.frame) {
                crate::ui::player::fit(ctx, path, view.drawn(image));
            }
            view.paint_picture(painter, at, &overlay);
            view.controls(at).paint(ctx, painter, state, &overlay.session, overlay.controls());
            view.paint_chrome(painter, at, &overlay);
        }
    }

    /// Arrow navigation skips an embedded media block instead of getting stuck
    /// inside its tall hidden source line (the source-revealed state is left
    /// alone so editing the image markdown still navigates line by line).
    pub(super) fn skip_media(&mut self, forward: bool) {
        if !self.laid_out() {
            return;
        }
        let i = self.doc.at_offset(self.focus);
        let p = self.doc.paragraph(i);
        let embedded = p.fold == Fold::Head && matches!(p.embed.map(|embed| &embed.view), Some(View::Media(_)));
        if !embedded {
            return;
        }
        let target = if forward {
            (p.end() + 1).min(self.doc.len())
        } else {
            p.start.saturating_sub(1)
        };
        self.focus = target;
        self.anchor = target;
    }

    pub(super) fn media_overlay(&self, start: usize) -> MediaOverlay {
        let m = &self.media;
        let crop = m.crop.filter(|(s, _)| *s == start).map(|(_, c)| c);
        let hover = m.hover.filter(|(s, _)| *s == start).map(|(_, h)| h);
        let video = self.media_view(start).filter(|v| v.video).and_then(|v| v.path.as_deref()).filter(|p| self.videos.has(p)).and_then(crate::video::state);
        let fade = m.bar.as_ref().filter(|(s, _)| *s == start).map_or(1.0, |(_, intro)| intro.value() as f32);
        let selected = m.selected == Some(start);
        let session = Some(m.session.1).filter(|_| m.session.0 == start).unwrap_or_default();
        MediaOverlay { hovered: hover.is_some() || crop.is_some() || selected, selected, hover, crop, video, fade, session }
    }

    /// The selected image block and its current caption (empty when none).
    pub fn selected_image_caption(&self) -> Option<(usize, String)> {
        let start = self.media.selected?;
        let view = self.media_view(start)?;
        (!view.video).then(|| (start, view.line.caption.clone().unwrap_or_default()))
    }

    /// Set or clear the caption of an image block as one undoable edit.
    pub fn set_media_caption(this: &mut WidgetMut<'_, Self>, start: usize, caption: &str) -> bool {
        let Some((mut line, video)) = this.widget.media_view(start).map(|view| (view.line.clone(), view.video)) else {
            return false;
        };
        if video {
            return false;
        }
        let caption = caption.trim();
        let next = (!caption.is_empty()).then(|| caption.to_owned());
        if line.caption == next {
            return false;
        }
        line.caption = next;
        this.widget.rewrite(start, &line);
        this.widget.doc.source = None;
        this.widget.follow_caret = true;
        Self::edited(this);
        true
    }

    pub(super) fn media_source(&self, start: usize) -> std::ops::Range<usize> {
        let p = self.doc.paragraph(self.doc.at_offset(start));
        p.start + p.frame.lead..p.end()
    }

    fn rewrite(&mut self, start: usize, line: &EmbedLine) {
        let range = self.media_source(start);
        let text = media::format(line);
        if self.doc.slice(range.clone()) != text {
            self.dispatch(vec![(range, text)], None, Kind::Block);
        }
    }

    pub(super) fn remove_media(&mut self, start: usize) {
        let p = self.doc.paragraph(self.doc.at_offset(start));
        let range = p.start..(p.end() + 1).min(self.doc.len());
        self.media.selected = None;
        self.media.hover = None;
        self.replace(range, "", Kind::Other);
    }

    fn end_crop(&mut self, apply: bool) {
        let Some((start, crop)) = self.media.crop.take() else { return };
        self.doc.uncropped = None;
        if apply && let Some(mut line) = self.media_view(start).map(|v| v.line.clone()) {
            line.params.crop = (crop != FULL).then_some(crop);
            self.rewrite(start, &line);
        }
    }

    fn show_source(&mut self, ctx: &mut EventCtx<'_>, start: usize) {
        self.end_crop(false);
        self.media.selected = None;
        let at = (start + 2).min(self.doc.len());
        self.anchor = at;
        self.focus = at;
        self.doc.source = Some(start);
        ctx.request_focus();
        ctx.request_layout();
    }

    fn request(&self, request: Request) {
        if let Some(resolver) = &self.doc.resolver {
            resolver.request(request);
        }
    }

    pub(super) fn media_tick(&mut self, ctx: &mut UpdateCtx<'_>, interval: u64) -> Option<std::time::Instant> {
        if let Some((_, intro)) = self.media.bar.as_mut().filter(|(_, intro)| intro.running()) {
            if intro.advance(interval) {
                ctx.request_anim_frame();
            }
            ctx.request_render();
        }
        let (repaint, animating, due) = self.media.session.1.tick();
        if animating {
            ctx.request_anim_frame();
        }
        if repaint {
            ctx.request_post_paint();
        }
        due
    }

    pub(super) fn media_leave(&mut self) -> bool {
        if self.media.drag.is_none() {
            self.media.session.1.pointer = None;
        }
        let left = self.media.drag.is_none() && self.media.hover.take().is_some();
        if left {
            self.media.bar = None;
        }
        left
    }
}

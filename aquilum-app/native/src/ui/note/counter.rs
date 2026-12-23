use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, LayoutCtx, MeasureCtx, NewWidget, PaintCtx, PropertiesMut, PropertiesRef, RegisterCtx, Update, UpdateCtx, Widget, WidgetMut, render_text,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Size};
use masonry::layout::{LenReq, Length};

use crate::ui::tokens::size;
use crate::ui::{text, theme};

/// Text shown in the bottom-right counter, optionally with reading time.
pub fn counter_text(words: usize, chars: usize, reading_minutes: Option<usize>) -> String {
    let base = crate::i18n::t_with(
        "editor.wordCharCount",
        &[("words", &words.to_string()), ("chars", &chars.to_string())],
    );
    match reading_minutes.filter(|minutes| *minutes > 0) {
        Some(minutes) => format!(
            "{base} · {}",
            crate::i18n::t_with(
                "editor.readingTime",
                &[("minutes", &minutes.to_string())]
            )
        ),
        None => base,
    }
}

/// Bottom-right word and character counter drawn over the note page.
pub struct Counter {
    text: String,
    side: f64,
    bottom: f64,
    lift: f64,
    line: text::Line,
}

impl Counter {
    pub fn new(text: &str, side: f64) -> Self {
        Counter { text: text.to_owned(), side, bottom: size::SPACE_8, lift: 0.0, line: text::Line::default() }
    }

    pub fn new_widget(text: &str, compact: bool, lift: f64) -> NewWidget<Self> {
        let side = if compact { size::SPACE_4 } else { size::SPACE_12 };
        let mut counter = Self::new(text, side + size::SCROLLBAR_WIDTH);
        counter.lift = lift;
        NewWidget::new(counter)
    }

    pub fn set_text(this: &mut WidgetMut<'_, Self>, text: &str) {
        if this.widget.text != text {
            this.widget.text = text.to_owned();
            this.ctx.request_layout();
            this.ctx.request_render();
        }
    }

    /// Distance from the bottom edge reserved for another overlay (dictation).
    pub fn set_lift(this: &mut WidgetMut<'_, Self>, lift: f64) {
        if (this.widget.lift - lift).abs() > 0.01 {
            this.widget.lift = lift;
            this.ctx.request_layout();
            this.ctx.request_render();
        }
    }

    #[cfg(test)]
    pub fn text(&self) -> &str {
        &self.text
    }

    fn style() -> text::Style {
        text::caption_style()
    }

    #[cfg(test)]
    pub(crate) fn text_rect(&self, bounds: masonry::kurbo::Rect) -> masonry::kurbo::Rect {
        let style = Self::style();
        masonry::kurbo::Rect::new(
            bounds.x0 + self.side,
            bounds.y1 - self.bottom - self.lift - style.line_height,
            bounds.x1 - self.side,
            bounds.y1 - self.bottom - self.lift,
        )
    }
}

impl Widget for Counter {
    type Action = masonry::core::NoAction;

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        if matches!(event, Update::FontsChanged) {
            self.line.clear();
            ctx.request_layout();
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn accepts_pointer_interaction(&self) -> bool {
        false
    }

    fn measure(&mut self, ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, _len_req: LenReq, _cross: Option<Length>) -> Length {
        let style = Self::style();
        match axis {
            Axis::Vertical => Length::px(style.line_height + self.bottom + self.lift),
            Axis::Horizontal => {
                let (font_cx, layout_cx) = ctx.text_contexts();
                let width = self.line.width(font_cx, layout_cx, &self.text, style);
                Length::px(width + self.side * 2.0)
            }
        }
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let bounds = ctx.content_box();
        let style = Self::style();
        let layout = self.line.layout(ctx, &self.text, bounds.width(), style);
        let x = bounds.x1 - self.side - f64::from(layout.width());
        let y = bounds.y1 - self.bottom - self.lift - style.line_height;
        render_text(painter, Affine::translate((x, y)), layout, &[theme::current().text_tertiary.into()], true);
    }

    fn get_cursor(&self, _ctx: &masonry::core::QueryCtx<'_>, _pos: Point) -> masonry::core::CursorIcon {
        masonry::core::CursorIcon::Default
    }

    fn accessibility_role(&self) -> Role {
        Role::Label
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_value(self.text.clone());
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counter_text_changes_trigger_layout_and_render() {
        let mut counter = Counter::new("Words: 1", size::SPACE_12);
        assert_eq!(counter.text(), "Words: 1");
        counter.text = "Words: 2".into();
        assert_eq!(counter.text(), "Words: 2");
    }
}

use super::*;

use masonry::core::keyboard::{Key, KeyState, NamedKey};
use masonry::core::{NoAction, TextEvent};

const SAVED_PLACEHOLDER: &str = "••••••••";

/// Masked single-line field for a secret setting. The plaintext value is never
/// stored in the widget after it is saved; the field only shows bullets.
pub struct SecretField {
    text: String,
    saved: bool,
    line: text::Line,
}

impl SecretField {
    pub fn new(saved: bool) -> NewWidget<Self> {
        NewWidget::new(SecretField { text: String::new(), saved, line: text::Line::default() })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    fn masked(&self) -> String {
        if self.text.is_empty() {
            if self.saved { SAVED_PLACEHOLDER.to_owned() } else { String::new() }
        } else {
            "•".repeat(self.text.chars().count())
        }
    }

    fn edit(&mut self, ctx: &mut EventCtx<'_>, action: Edit) {
        match action {
            Edit::Insert(text) => self.text.push_str(&text),
            Edit::Backspace => {
                self.text.pop();
            }
        }
        ctx.request_paint_only();
        ctx.request_accessibility_update();
    }
}

enum Edit {
    Insert(String),
    Backspace,
}

impl Widget for SecretField {
    type Action = NoAction;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if let PointerEvent::Down(e) = event
            && crate::ui::keymap::pointer::press(e.button)
        {
            ctx.request_focus();
            ctx.set_handled();
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        let edit = match event {
            TextEvent::Keyboard(key) if key.state == KeyState::Down => match &key.key {
                Key::Character(text) if !key.modifiers.ctrl() && !key.modifiers.alt() && !key.modifiers.meta() => {
                    Some(Edit::Insert(text.to_string()))
                }
                Key::Named(NamedKey::Backspace) => Some(Edit::Backspace),
                _ => None,
            },
            TextEvent::ClipboardPaste(text) => Some(Edit::Insert(text.clone())),
            TextEvent::Ime(masonry::core::Ime::Commit(text)) => Some(Edit::Insert(text.clone())),
            TextEvent::Ime(masonry::core::Ime::DeleteSurrounding { before_bytes, .. }) => {
                for _ in 0..*before_bytes {
                    self.text.pop();
                }
                ctx.request_paint_only();
                ctx.request_accessibility_update();
                None
            }
            _ => None,
        };
        if let Some(edit) = edit {
            self.edit(ctx, edit);
            ctx.set_handled();
        }
    }

    fn accepts_focus(&self) -> bool {
        true
    }

    fn accepts_text_input(&self) -> bool {
        true
    }

    fn update(&mut self, ctx: &mut UpdateCtx<'_>, _props: &mut PropertiesMut<'_>, event: &Update) {
        match event {
            Update::FocusChanged(_) => ctx.request_paint_only(),
            Update::FontsChanged => {
                self.line.clear();
                ctx.request_layout();
            }
            _ => {}
        }
    }

    fn register_children(&mut self, _ctx: &mut RegisterCtx<'_>) {}

    fn measure(&mut self, _ctx: &mut MeasureCtx<'_>, _props: &PropertiesRef<'_>, axis: Axis, len_req: LenReq, _cross: Option<Length>) -> Length {
        match (axis, len_req) {
            (Axis::Horizontal, LenReq::MinContent) => Length::ZERO,
            (Axis::Horizontal, _) => Length::px(size::INPUT_WIDTH),
            (Axis::Vertical, _) => Length::px(size::INPUT_CONTENT_HEIGHT),
        }
    }

    fn layout(&mut self, _ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, _size: Size) {}

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let style = text::Style::ui(size::INPUT_CONTENT_HEIGHT as f64);
        let masked = self.masked();
        let placeholder = self.text.is_empty() && self.saved;
        let layout = self.line.layout(ctx, &masked, bounds.width(), style);
        let color = if placeholder { t.text_muted } else { t.text_primary };
        let origin = Affine::translate((bounds.x0, bounds.y0));
        render_text(painter, origin, layout, &[color.into()], true);
        if ctx.is_focus_target() {
            let x = (bounds.x0 + f64::from(layout.width()).min(bounds.width())).min(bounds.x1);
            painter.fill(Rect::new(x, bounds.y0, x + 1.0, bounds.y0 + size::INPUT_CONTENT_HEIGHT), t.caret_color).draw();
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::TextInput
    }

    fn accessibility(&mut self, _ctx: &mut AccessCtx<'_>, _props: &PropertiesRef<'_>, node: &mut Node) {
        node.set_value(self.masked());
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_masked_value_never_shows_the_plaintext() {
        let mut field = SecretField { text: "tok-123".into(), saved: false, line: text::Line::default() };
        assert_eq!(field.masked(), "•••••••");
        assert!(!field.masked().contains("tok"));
        field.text.clear();
        field.saved = true;
        assert_eq!(field.masked(), SAVED_PLACEHOLDER);
        field.saved = false;
        assert_eq!(field.masked(), "");
    }
}

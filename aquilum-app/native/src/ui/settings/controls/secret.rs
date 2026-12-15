use std::ops::Range;

use masonry::core::keyboard::{Key, KeyState};
use masonry::core::{BrushIndex, NoAction, TextEvent};
use masonry::parley::style::StyleProperty;
use masonry::parley::{Affinity, Cursor, FontContext, Layout, LayoutContext, Selection, TextWrapMode};

use super::*;

const SAVED_PLACEHOLDER: &str = "••••••••";
const BULLET: char = '•';

/// Masked single-line field for a secret setting. The plaintext value is never
/// stored in the widget after it is saved; the field only shows bullets.
pub struct SecretField {
    text: String,
    saved: bool,
    anchor: usize,
    focus: usize,
    layout: Option<(String, Layout<BrushIndex>)>,
    scroll_x: f64,
    width: f64,
}

impl SecretField {
    pub fn new(saved: bool) -> NewWidget<Self> {
        NewWidget::new(SecretField { text: String::new(), saved, anchor: 0, focus: 0, layout: None, scroll_x: 0.0, width: 0.0 })
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    fn masked(&self) -> String {
        if self.text.is_empty() {
            if self.saved { SAVED_PLACEHOLDER.to_owned() } else { String::new() }
        } else {
            BULLET.to_string().repeat(self.text.chars().count())
        }
    }

    fn floor(&self, at: usize) -> usize {
        let mut at = at.min(self.text.len());
        while at > 0 && !self.text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    fn ceil(&self, at: usize) -> usize {
        let mut at = at.min(self.text.len());
        while at < self.text.len() && !self.text.is_char_boundary(at) {
            at += 1;
        }
        at
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.focus)..self.anchor.max(self.focus)
    }

    fn prev_char(&self, at: usize) -> usize {
        let at = self.floor(at);
        self.text[..at].char_indices().next_back().map_or(0, |(i, _)| i)
    }

    fn next_char(&self, at: usize) -> usize {
        let at = self.floor(at);
        self.text[at..].chars().next().map_or(self.text.len(), |c| at + c.len_utf8())
    }

    fn word_left(&self, at: usize) -> usize {
        let start = self.floor(at);
        let mut result = start;
        let mut seen_word = false;
        for (i, c) in self.text[..start].char_indices().rev() {
            if c.is_whitespace() {
                if seen_word {
                    break;
                }
            } else {
                seen_word = true;
                result = i;
            }
        }
        result
    }

    fn word_right(&self, at: usize) -> usize {
        let start = self.floor(at);
        let mut result = self.text.len();
        let mut seen_word = false;
        for (offset, c) in self.text[start..].char_indices() {
            let i = start + offset;
            if c.is_whitespace() {
                if seen_word {
                    result = i;
                    break;
                }
            } else {
                seen_word = true;
                result = i + c.len_utf8();
            }
        }
        result
    }

    fn masked_offset(&self, at: usize) -> usize {
        self.text[..self.floor(at)].chars().count() * BULLET.len_utf8()
    }

    fn offset_from_masked(&self, index: usize) -> usize {
        let masked = self.masked();
        let mut index = index.min(masked.len());
        while index > 0 && !masked.is_char_boundary(index) {
            index -= 1;
        }
        let chars = masked[..index].chars().count();
        self.text.char_indices().nth(chars).map_or(self.text.len(), |(i, _)| i)
    }

    fn shape_layout(&mut self, font_cx: &mut FontContext, layout_cx: &mut LayoutContext<BrushIndex>) {
        let masked = self.masked();
        if self.layout.as_ref().is_some_and(|(key, _)| *key == masked) {
            return;
        }
        let family = theme::ui_font_settings().family.clone();
        let style = text::Style::ui(size::INPUT_CONTENT_HEIGHT as f64);
        let mut builder = text::builder(font_cx, layout_cx, &masked, theme::ui_font(&family), style);
        builder.push_default(StyleProperty::TextWrapMode(TextWrapMode::NoWrap));
        let mut layout = builder.build(&masked);
        layout.break_all_lines(None);
        self.layout = Some((masked, layout));
    }

    fn shape_in_event(&mut self, ctx: &mut EventCtx<'_>) {
        let (font_cx, layout_cx) = ctx.text_contexts();
        self.shape_layout(font_cx, layout_cx);
    }

    fn changed(&mut self, ctx: &mut EventCtx<'_>) {
        self.layout = None;
        ctx.request_paint_only();
        ctx.request_accessibility_update();
    }

    fn replace_range(&mut self, ctx: &mut EventCtx<'_>, range: Range<usize>, insert: &str) {
        let start = self.floor(range.start);
        let end = self.ceil(range.end.max(start));
        if insert.is_empty() && start == end {
            return;
        }
        self.text.replace_range(start..end, insert);
        let at = start + insert.len();
        self.anchor = at;
        self.focus = at;
        self.changed(ctx);
    }

    fn insert(&mut self, ctx: &mut EventCtx<'_>, text: &str) {
        let flat = text.replace("\r\n", " ").replace(['\r', '\n'], " ");
        let range = self.selection();
        if flat.is_empty() && range.is_empty() {
            return;
        }
        self.replace_range(ctx, range, &flat);
    }

    fn delete(&mut self, ctx: &mut EventCtx<'_>, forward: bool, word: bool) {
        let range = self.selection();
        if !range.is_empty() {
            self.replace_range(ctx, range, "");
            return;
        }
        let at = self.floor(self.focus);
        let target = match (forward, word) {
            (true, true) => self.word_right(at),
            (true, false) => self.next_char(at),
            (false, true) => self.word_left(at),
            (false, false) => self.prev_char(at),
        };
        if target == at {
            return;
        }
        let range = if forward { at..target } else { target..at };
        self.replace_range(ctx, range, "");
    }

    fn delete_surrounding(&mut self, ctx: &mut EventCtx<'_>, before: usize, after: usize) {
        let range = self.selection();
        let start = self.floor(range.start.saturating_sub(before));
        let end = self.ceil(range.end.saturating_add(after).min(self.text.len()));
        self.replace_range(ctx, start..end, "");
    }

    fn move_to(&mut self, ctx: &mut EventCtx<'_>, offset: usize, extend: bool) {
        let offset = self.floor(offset);
        self.focus = offset;
        if !extend {
            self.anchor = offset;
        }
        ctx.request_paint_only();
    }

    fn hit(&mut self, ctx: &mut EventCtx<'_>, point: Point) -> usize {
        self.shape_in_event(ctx);
        let index = {
            let layout = &self.layout.as_ref().expect("layout built above").1;
            Cursor::from_point(layout, (point.x + self.scroll_x) as f32, point.y as f32).index()
        };
        self.offset_from_masked(index)
    }

    fn keyboard(&mut self, ctx: &mut EventCtx<'_>, event: &TextEvent) {
        use crate::ui::keymap::{self, Command, Scope};

        let TextEvent::Keyboard(key) = event else { return };
        if key.state != KeyState::Down {
            return;
        }
        let command = keymap::command(&[Scope::Text, Scope::Navigation, Scope::Caret], &key.key, key.modifiers);
        let extend = keymap::extend(key.modifiers);
        let handled = match command {
            Some(Command::SelectAll) => {
                self.anchor = 0;
                self.focus = self.text.len();
                ctx.request_paint_only();
                true
            }
            Some(Command::CharLeft) => {
                let range = self.selection();
                let target = if !extend && !range.is_empty() { range.start } else { self.prev_char(self.focus) };
                self.move_to(ctx, target, extend);
                true
            }
            Some(Command::CharRight) => {
                let range = self.selection();
                let target = if !extend && !range.is_empty() { range.end } else { self.next_char(self.focus) };
                self.move_to(ctx, target, extend);
                true
            }
            Some(Command::WordLeft) => {
                let target = self.word_left(self.focus);
                self.move_to(ctx, target, extend);
                true
            }
            Some(Command::WordRight) => {
                let target = self.word_right(self.focus);
                self.move_to(ctx, target, extend);
                true
            }
            Some(Command::LineStart | Command::DocumentStart | Command::LineUp) => {
                self.move_to(ctx, 0, extend);
                true
            }
            Some(Command::LineEnd | Command::DocumentEnd | Command::LineDown) => {
                let end = self.text.len();
                self.move_to(ctx, end, extend);
                true
            }
            Some(Command::DeleteBackward) => {
                self.delete(ctx, false, false);
                true
            }
            Some(Command::DeleteWord) => {
                self.delete(ctx, false, true);
                true
            }
            Some(Command::DeleteForward) => {
                self.delete(ctx, true, false);
                true
            }
            Some(Command::DeleteWordForward) => {
                self.delete(ctx, true, true);
                true
            }
            Some(Command::LineDeleteBackward) => {
                let range = self.selection();
                if !range.is_empty() {
                    self.replace_range(ctx, range, "");
                } else {
                    let start = self.floor(self.focus);
                    if start > 0 {
                        self.replace_range(ctx, 0..start, "");
                    }
                }
                true
            }
            // Clipboard, undo and other text commands are not handled here:
            // paste arrives as ClipboardPaste and copying a secret is not offered.
            Some(Command::Copy | Command::Cut | Command::Paste | Command::PastePlain | Command::Undo | Command::Redo) => false,
            _ => {
                if command.is_none()
                    && keymap::typing(key.modifiers)
                    && let Key::Character(text) = &key.key
                    && !text.is_empty()
                {
                    self.insert(ctx, text);
                    true
                } else {
                    false
                }
            }
        };
        if handled {
            ctx.set_handled();
        }
    }
}

impl Widget for SecretField {
    type Action = NoAction;

    fn on_pointer_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &PointerEvent) {
        if ctx.is_disabled() {
            return;
        }
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                ctx.request_focus();
                let origin = ctx.content_box().origin().to_vec2();
                let point = ctx.local_position(e.state.position) - origin;
                let offset = self.hit(ctx, point);
                if e.state.count >= 2 {
                    self.anchor = 0;
                    self.focus = self.text.len();
                } else if crate::ui::keymap::extend(e.state.modifiers) {
                    self.focus = offset;
                } else {
                    self.anchor = offset;
                    self.focus = offset;
                }
                ctx.capture_pointer();
                ctx.request_paint_only();
                ctx.set_handled();
            }
            PointerEvent::Move(update) if ctx.is_active() => {
                let origin = ctx.content_box().origin().to_vec2();
                let point = ctx.local_position(update.current.position) - origin;
                let offset = self.hit(ctx, point);
                if self.focus != offset {
                    self.focus = offset;
                    ctx.request_paint_only();
                }
            }
            _ => {}
        }
    }

    fn on_text_event(&mut self, ctx: &mut EventCtx<'_>, _props: &mut PropertiesMut<'_>, event: &TextEvent) {
        if ctx.is_disabled() {
            return;
        }
        match event {
            TextEvent::Keyboard(_) => self.keyboard(ctx, event),
            TextEvent::ClipboardPaste(text) => {
                self.insert(ctx, text);
                ctx.set_handled();
            }
            TextEvent::Ime(masonry::core::Ime::Commit(text)) => {
                self.insert(ctx, text);
                ctx.set_handled();
            }
            TextEvent::Ime(masonry::core::Ime::DeleteSurrounding { before_bytes, after_bytes }) => {
                self.delete_surrounding(ctx, *before_bytes, *after_bytes);
                ctx.set_handled();
            }
            _ => {}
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
                self.layout = None;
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
            (Axis::Vertical, _) => Length::px(text::control_line_height(size::INPUT_CONTENT_HEIGHT)),
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _props: &PropertiesRef<'_>, size: Size) {
        self.width = size.width;
        ctx.set_clip_path(size.to_rect());
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _props: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        let t = theme::current();
        let bounds = ctx.content_box();
        let (font_cx, layout_cx) = ctx.text_contexts();
        self.shape_layout(font_cx, layout_cx);

        let focused = ctx.has_focus_target() && !ctx.is_disabled();
        let caret_x = {
            let layout = &self.layout.as_ref().expect("layout built above").1;
            let cursor = Cursor::from_byte_index(layout, self.masked_offset(self.focus), Affinity::Downstream);
            cursor.geometry(layout, size::CARET_WIDTH as f32).x0
        };
        if focused {
            let inner = (self.width - size::CARET_WIDTH).max(0.0);
            if caret_x < self.scroll_x {
                self.scroll_x = caret_x;
            } else if caret_x > self.scroll_x + inner {
                self.scroll_x = caret_x - inner;
            }
        }
        self.scroll_x = self.scroll_x.max(0.0);

        let layout = &self.layout.as_ref().expect("layout built above").1;
        let placeholder = self.text.is_empty() && self.saved;
        let color = if placeholder || ctx.is_disabled() { t.text_muted } else { t.text_primary };
        let origin = masonry::kurbo::Vec2::new(bounds.x0 - self.scroll_x, bounds.y0);
        if focused {
            let range = self.selection();
            if !range.is_empty() && !self.text.is_empty() {
                let start = self.masked_offset(range.start);
                let end = self.masked_offset(range.end);
                let selection = Selection::new(
                    Cursor::from_byte_index(layout, start, Affinity::Downstream),
                    Cursor::from_byte_index(layout, end, Affinity::Upstream),
                );
                for (rect, _) in selection.geometry(layout) {
                    painter.fill(Rect::new(rect.x0, rect.y0, rect.x1, rect.y1) + origin, t.selection_bg).draw();
                }
            }
        }
        render_text(painter, Affine::translate((bounds.x0 - self.scroll_x, bounds.y0)), layout, &[color.into()], true);
        if focused {
            let cursor = Cursor::from_byte_index(layout, self.masked_offset(self.focus), Affinity::Downstream);
            let rect = cursor.geometry(layout, size::CARET_WIDTH as f32);
            let x = bounds.x0 - self.scroll_x + rect.x0;
            let caret = Rect::new(x, bounds.y0 + rect.y0, x + size::CARET_WIDTH, bounds.y0 + rect.y1);
            painter.fill(RoundedRect::from_rect(caret, size::CARET_RADIUS), t.caret_color).draw();
        }
    }

    fn get_cursor(&self, ctx: &QueryCtx<'_>, _pos: Point) -> CursorIcon {
        if ctx.is_disabled() { CursorIcon::Default } else { CursorIcon::Text }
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
    use masonry::core::keyboard::{Key, Modifiers, NamedKey};
    use masonry::core::{NewWidget, TextEvent, WidgetId};

    use super::*;
    use crate::test_dir;

    fn mount(field: NewWidget<SecretField>) -> (masonry::app::RenderRoot, WidgetId) {
        let id = field.id();
        let (mut root, _) = test_dir::watched(field.erased(), 240, 40);
        let _ = root.redraw();
        (root, id)
    }

    fn text(root: &masonry::app::RenderRoot, id: WidgetId) -> String {
        root.get_widget(id).unwrap().downcast::<SecretField>().unwrap().inner().text().to_owned()
    }

    fn key(root: &mut masonry::app::RenderRoot, key: Key) {
        test_dir::key(root, key, Modifiers::empty());
    }

    #[test]
    fn the_masked_value_never_shows_the_plaintext() {
        let mut field = SecretField { text: "tok-123".into(), saved: false, anchor: 0, focus: 0, layout: None, scroll_x: 0.0, width: 0.0 };
        assert_eq!(field.masked(), "•••••••");
        assert!(!field.masked().contains("tok"));
        field.text.clear();
        field.saved = true;
        assert_eq!(field.masked(), SAVED_PLACEHOLDER);
        field.saved = false;
        assert_eq!(field.masked(), "");
    }

    #[test]
    fn the_caret_moves_and_selection_edits_like_a_single_line_text_field() {
        let _theme = crate::ui::theme::test_lock();
        let (mut root, id) = mount(SecretField::new(false));
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), Some(id));
        key(&mut root, Key::Character("tok-123".into()));
        key(&mut root, Key::Named(NamedKey::ArrowLeft));
        key(&mut root, Key::Named(NamedKey::ArrowLeft));
        key(&mut root, Key::Character("X".into()));
        assert_eq!(text(&root, id), "tok-1X23");

        test_dir::key(&mut root, Key::Named(NamedKey::ArrowLeft), Modifiers::SHIFT);
        key(&mut root, Key::Character("Z".into()));
        assert_eq!(text(&root, id), "tok-1Z23");

        key(&mut root, Key::Named(NamedKey::Home));
        key(&mut root, Key::Named(NamedKey::Delete));
        assert_eq!(text(&root, id), "ok-1Z23");

        key(&mut root, Key::Character("a".into()));
        key(&mut root, Key::Character("b".into()));
        key(&mut root, Key::Named(NamedKey::Backspace));
        assert_eq!(text(&root, id), "aok-1Z23");

        test_dir::key(&mut root, Key::Character("a".into()), test_dir::command());
        test_dir::key(&mut root, Key::Character("x".into()), test_dir::command());
        root.handle_text_event(TextEvent::ClipboardPaste("new token".into()));
        assert_eq!(text(&root, id), "new token");
        let field = root.get_widget(id).unwrap().downcast::<SecretField>().unwrap();
        assert!(!field.inner().masked().contains("new"));
        assert_eq!(field.inner().masked(), "•••••••••");
    }

    #[test]
    fn pointer_click_places_the_caret_at_the_click_and_drag_selects() {
        let _theme = crate::ui::theme::test_lock();
        let (mut root, id) = mount(SecretField::new(false));
        let bounds = root.get_widget(id).unwrap().ctx().bounding_box();
        let click = |root: &mut masonry::app::RenderRoot, x: f64| {
            let mut state = test_dir::pointer_at(x, bounds.center().y, 1.0);
            root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
            state.buttons.clear();
            root.handle_pointer_event(PointerEvent::Up(test_dir::primary(state)));
            let _ = root.redraw();
        };
        click(&mut root, bounds.x0 + 1.0);
        key(&mut root, Key::Character("ab".into()));
        click(&mut root, bounds.x1 - 1.0);
        key(&mut root, Key::Character("c".into()));
        assert_eq!(text(&root, id), "abc");

        let mut state = test_dir::pointer_at(bounds.x0 + 1.0, bounds.center().y, 1.0);
        state.buttons.insert(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Down(test_dir::primary(state.clone())));
        state.position = masonry::dpi::PhysicalPosition::new(bounds.x1 - 1.0, bounds.center().y);
        root.handle_pointer_event(test_dir::moved(test_dir::MOUSE, state.clone()));
        state.buttons.remove(masonry::core::PointerButton::Primary);
        root.handle_pointer_event(PointerEvent::Up(test_dir::primary(state)));
        let _ = root.redraw();
        key(&mut root, Key::Character("z".into()));
        assert_eq!(text(&root, id), "z");
    }

    #[test]
    fn a_disabled_secret_field_neither_focuses_nor_edits() {
        let _theme = crate::ui::theme::test_lock();
        let field = SecretField::new(false).disabled(true);
        let id = field.id();
        let (mut root, _) = test_dir::watched(field.erased(), 240, 40);
        let _ = root.redraw();
        root.focus_on(Some(id));
        assert_eq!(root.focused_widget(), None);
        test_dir::key(&mut root, Key::Character("tok".into()), Modifiers::empty());
        assert_eq!(text(&root, id), "");
    }
}

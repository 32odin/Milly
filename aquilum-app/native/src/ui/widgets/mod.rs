//! Мелкие элементы оформления: кнопка-иконка (`IconButton.tsx`), кнопка в стиле строки дерева
//! (переключатель базы в подвале), граница с одной стороны.

mod buttons;
mod appear;
mod capsule;
mod caption;
mod collapse;
mod countdown;
mod document_item;
mod items;
mod kbd;
mod label;
mod layout;
pub mod open_dot;
mod plugin_tile;
mod reveal;
mod sash;
mod size;
mod states;
mod theme_preview;
mod tip;
#[cfg(test)]
mod focus_tests;

pub use buttons::*;
pub use appear::*;
pub use capsule::{Capsule, FloatingDock};
pub(crate) use capsule::{dock_fit, dock_measure, paint_shell};
pub use caption::Caption;
pub use collapse::*;
pub use countdown::Countdown;
pub use document_item::*;
pub use items::*;
pub use kbd::{kbd, ICON_STROKE_GRID as KEY_ICON_STROKE, icon as key_icon};
pub use label::{Font, Label, Leading, Paint, Scale};
pub use layout::*;
pub use plugin_tile::{PluginTile, PluginTone};
pub use reveal::Reveal;
pub use sash::{Edge, Edged, Sash, SashAction};
pub use size::*;
pub use states::row_fill;
pub use theme_preview::ThemePreview;
pub use tip::Tip;

use masonry::accesskit::Action;
use masonry::core::{AccessEvent, EventCtx, PointerButtonEvent, PointerEvent, TextEvent};

/// One focus ring for every focusable control: a 2px focus ring just outside
/// the control bounds.
pub fn focus_ring<S: masonry::imaging::PaintSink + ?Sized>(painter: &mut masonry::imaging::Painter<'_, S>, bounds: masonry::kurbo::Rect, radius: f64) {
    let ring = crate::ui::style::outside_border(bounds, radius);
    painter
        .stroke(
            &ring,
            &masonry::kurbo::Stroke::new(crate::ui::tokens::size::BORDER_2),
            crate::ui::theme::current().border_focus_ring,
        )
        .draw();
}

fn key_down(event: &TextEvent) -> Option<&masonry::core::keyboard::KeyboardEvent> {
    match event {
        TextEvent::Keyboard(key) if key.state == masonry::core::keyboard::KeyState::Down => Some(key),
        _ => None,
    }
}

/// Whether a keyboard event is Enter or Space, the standard button activation.
pub fn activates_key(event: &TextEvent) -> bool {
    use masonry::core::keyboard::{Key, NamedKey};
    key_down(event).is_some_and(|key| {
        matches!(&key.key, Key::Named(NamedKey::Enter))
            || matches!(&key.key, Key::Character(text) if text.as_str() == " ")
    })
}

/// Whether a keyboard event asks for a context menu: the Menu key or Shift+F10.
pub fn shows_context_menu(event: &TextEvent) -> bool {
    use masonry::core::keyboard::{Key, NamedKey};
    key_down(event).is_some_and(|key| {
        matches!(&key.key, Key::Named(NamedKey::ContextMenu))
            || matches!(&key.key, Key::Named(NamedKey::F10) if key.modifiers.shift())
    })
}

/// Нажатие кнопки.
#[derive(Debug)]
pub struct Pressed;

/// Общая логика нажатия: захват указателя, действие при отпускании над кнопкой.
#[derive(Default)]
pub struct Press {
    pub down: bool,
}

impl Press {
    pub fn pointer(&mut self, ctx: &mut EventCtx<'_>, event: &PointerEvent) -> bool {
        self.click(ctx, event).is_some()
    }

    pub fn tap(&mut self, ctx: &mut EventCtx<'_>, event: &PointerEvent) {
        if self.pointer(ctx, event) {
            ctx.submit_action::<Pressed>(Pressed);
        }
    }

    pub fn access(ctx: &mut EventCtx<'_>, event: &AccessEvent) {
        if event.action == Action::Click && !ctx.is_disabled() {
            ctx.submit_action::<Pressed>(Pressed);
        }
    }

    pub fn click<'e>(&mut self, ctx: &mut EventCtx<'_>, event: &'e PointerEvent) -> Option<&'e PointerButtonEvent> {
        if ctx.is_disabled() {
            self.down = false;
            return None;
        }
        match event {
            PointerEvent::Down(e) if crate::ui::keymap::pointer::press(e.button) => {
                self.down = true;
                ctx.capture_pointer();
                ctx.request_paint_only();
                None
            }
            PointerEvent::Up(e) if crate::ui::keymap::pointer::press(e.button) && self.down => {
                self.down = false;
                ctx.request_paint_only();
                ctx.is_hovered().then_some(e)
            }
            PointerEvent::Cancel(_) => {
                self.down = false;
                None
            }
            _ => None,
        }
    }
}

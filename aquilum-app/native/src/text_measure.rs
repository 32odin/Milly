//! Parley-backed text measurement for plugins and block renderers.
//!
//! Plugin code runs on the UI thread during layout, so the contexts live in a
//! thread-local instead of being shared: `TextMeasure` must be `Send + Sync`,
//! while Parley contexts are neither.

use std::cell::RefCell;

use masonry::core::BrushIndex;
use masonry::parley::{FontContext, LayoutContext};
use milly_api::{TextMeasure, TextMetrics};

use crate::ui::{text, theme};

#[derive(Clone, Copy, Debug, Default)]
pub struct Native;

thread_local! {
    static CONTEXTS: RefCell<Option<(FontContext, LayoutContext<BrushIndex>)>> = const { RefCell::new(None) };
}

impl TextMeasure for Native {
    fn measure_text(&self, text: &str, size: f32, max_width: Option<f64>) -> TextMetrics {
        CONTEXTS.with(|slot| {
            let mut slot = slot.borrow_mut();
            let contexts = slot.get_or_insert_with(|| {
                let mut font_cx = FontContext::default();
                for font in theme::bundled_fonts() {
                    font_cx.collection.register_fonts(font.data.clone(), None);
                }
                (font_cx, LayoutContext::new())
            });
            let (font_cx, layout_cx) = contexts;
            let settings = theme::ui_font_settings();
            let builder = text::font_builder(
                font_cx,
                layout_cx,
                text,
                theme::ui_font(&settings.family),
                size.max(1.0),
                settings.weight,
            );
            let mut layout = builder.build(text);
            layout.break_all_lines(max_width.map(|width| width as f32));
            TextMetrics {
                width: f64::from(layout.width()),
                height: f64::from(layout.height()),
            }
        })
    }
}

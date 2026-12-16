//! Editor presentation primitives that sit between pure `milly-editor` models
//! and the native host.
//!
//! This crate may depend on Masonry/Parley and `milly-editor`, but never on the
//! native app, theme tokens, host services or plugin APIs.

use std::borrow::Cow;
use std::sync::Arc;

use masonry::core::BrushIndex;
use masonry::parley::{FontFamily, Layout};

const MONO_FONT_STACK: &str = "\"iA Writer Mono\", monospace, \"Segoe UI Emoji\", \"Apple Color Emoji\", \"Noto Color Emoji\", \"Segoe UI Symbol\", \"Cambria Math\", \"Apple Symbols\", \"STIX Two Math\", \"Noto Sans Math\", \"Noto Sans Symbols 2\", \"DejaVu Sans\"";

/// Cached editor font metrics and per-digit layouts.
#[derive(Clone)]
pub struct Fonts {
    pub size: f32,
    pub mono: FontFamily<'static>,
    pub ch: f32,
    pub mark: f32,
    pub space: f32,
    pub line: f32,
    pub digits: Arc<Vec<Layout<BrushIndex>>>,
    pub callouts: bool,
    pub tags: bool,
}

impl Fonts {
    pub fn new(size: f32, callouts: bool, tags: bool) -> Fonts {
        Fonts {
            size,
            mono: FontFamily::Source(Cow::Borrowed(MONO_FONT_STACK)),
            ch: 0.0,
            mark: 0.0,
            space: 0.0,
            line: 0.0,
            digits: Default::default(),
            callouts,
            tags,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fonts_start_unmeasured_with_requested_flavors() {
        let fonts = Fonts::new(18.0, true, false);
        assert_eq!(fonts.size, 18.0);
        assert_eq!((fonts.ch, fonts.mark, fonts.space, fonts.line), (0.0, 0.0, 0.0, 0.0));
        assert!(fonts.callouts && !fonts.tags);
        assert!(fonts.digits.is_empty());
    }
}

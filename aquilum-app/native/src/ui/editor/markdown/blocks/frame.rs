use super::super::metrics::{Fonts, LIST_LEVEL, LIST_START, QUOTE_BAR};
use super::Frame;
use milly_editor_ui::frame::{self, FrameMetrics};

const PAD: f64 = crate::ui::tokens::size::GAP_XL;
const METRICS: FrameMetrics = FrameMetrics { pad: PAD, list_start: LIST_START, list_level: LIST_LEVEL, quote_bar: QUOTE_BAR };

/// Native layout metrics for a pure [`Frame`] parsed by `milly-editor`.
pub trait FrameLayout {
    fn shell(&self, line: &str, k: u8, fonts: &Fonts) -> f64;
    fn origin(&self, line: &str, fonts: &Fonts) -> f64;
    fn right(&self) -> f64;
    fn x(&self, line: &str, fonts: &Fonts) -> f64;
    fn bar(&self, line: &str, level: u8, fonts: &Fonts) -> f64;
}

impl FrameLayout for Frame {
    fn shell(&self, line: &str, k: u8, fonts: &Fonts) -> f64 {
        frame::shell_at(self, line, k, fonts, METRICS)
    }

    fn origin(&self, line: &str, fonts: &Fonts) -> f64 {
        frame::origin(self, line, fonts, METRICS)
    }

    fn right(&self) -> f64 {
        frame::right(self, METRICS)
    }

    fn x(&self, line: &str, fonts: &Fonts) -> f64 {
        frame::x(self, line, fonts, METRICS)
    }

    fn bar(&self, line: &str, level: u8, fonts: &Fonts) -> f64 {
        frame::bar(self, line, level, fonts, METRICS)
    }
}

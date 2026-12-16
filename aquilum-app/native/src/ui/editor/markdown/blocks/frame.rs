use super::super::super::embed::panel::PAD;
use super::super::metrics::{Fonts, LIST_LEVEL, LIST_START, QUOTE_BAR};
use super::Frame;

fn base(frame: &Frame, fonts: &Fonts) -> f64 {
    frame.list.map_or(0.0, |nest| LIST_START + LIST_LEVEL * nest.level as f64 + f64::from(fonts.ch) * nest.width as f64)
}

fn at(frame: &Frame, line: &str, level: u8) -> usize {
    line[frame.inset..].match_indices('>').nth(usize::from(level).saturating_sub(1)).map_or(0, |(at, _)| at)
}

fn shell(frame: &Frame, line: &str, k: u8, fonts: &Fonts) -> f64 {
    base(frame, fonts) + at(frame, line, frame.outer) as f64 * f64::from(fonts.ch) + f64::from(k.saturating_sub(1)) * PAD
}

fn left(frame: &Frame, line: &str, fonts: &Fonts) -> f64 {
    match frame.panels {
        0 => base(frame, fonts),
        panels => shell(frame, line, panels + 1, fonts),
    }
}

fn prefix(frame: &Frame, line: &str, fonts: &Fonts) -> f64 {
    let marks = usize::from(frame.quote - frame.panel);
    f64::from(fonts.mark) * marks as f64 + f64::from(fonts.space) * (frame.marker - frame.cut(line) - marks) as f64
}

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
        shell(self, line, k, fonts)
    }

    fn origin(&self, line: &str, fonts: &Fonts) -> f64 {
        left(self, line, fonts) + if self.quote > self.panel { QUOTE_BAR } else { 0.0 }
    }

    fn right(&self) -> f64 {
        f64::from(self.panels) * PAD
    }

    fn x(&self, line: &str, fonts: &Fonts) -> f64 {
        self.origin(line, fonts) + prefix(self, line, fonts)
    }

    fn bar(&self, line: &str, level: u8, fonts: &Fonts) -> f64 {
        left(self, line, fonts) + (self.inset + at(self, line, level)).saturating_sub(self.cut(line)) as f64 * f64::from(fonts.ch)
    }
}

use masonry::core::BrushIndex;
use masonry::kurbo::{Point, Rect};
use masonry::parley::Alignment;

use super::super::super::math::formula;
use super::super::super::super::markdown::SECONDARY;
use super::super::super::panel::Tone as Hue;
use super::FONT;
use crate::ui::tokens::size;

pub(super) use super::super::style::CHIP;
const SEMIBOLD: f32 = 600.0;
const MEDIUM: f32 = 500.0;

fn plain(text: &str, size: f64) -> f64 {
    let measured = mermaid_rs_renderer::measure_text_width(text, size as f32, "");
    f64::from(measured.unwrap_or(text.chars().count() as f32 * size as f32 * 0.6))
}

pub(super) fn pieces(line: &str) -> impl Iterator<Item = (bool, &str)> {
    let parts: Vec<&str> = line.split("$$").collect();
    let n = parts.len();
    parts.into_iter().enumerate().map(move |(i, s)| (i % 2 == 1 && i + 1 < n, s))
}

pub(in super::super) fn width(text: &str, size: f64) -> f64 {
    if !text.contains("$$") {
        return plain(text, size);
    }
    pieces(text).map(|(math, s)| math.then(|| formula(s, size, true)).flatten().map_or_else(|| plain(s, size), |f| f64::from(f.width))).sum()
}

pub(super) fn tall(line: &str, size: f64) -> f64 {
    let maths = pieces(line).filter(|(math, _)| *math).filter_map(|(_, s)| formula(s, size, true));
    maths.map(|f| f64::from(f.ascent + f.depth) + size * 0.5).fold(size * 1.5, f64::max)
}

pub(super) fn aligned(align: Alignment, x: f64, w: f64) -> f64 {
    match align {
        Alignment::Start => x,
        Alignment::End => x - w,
        _ => x - w / 2.0,
    }
}

#[derive(Clone, Debug, Default)]
pub(in super::super) struct Text {
    pub lines: Vec<String>,
    pub width: f64,
}

pub(in super::super) fn single(text: &str) -> Text {
    Text { lines: vec![text.to_owned()], width: width(text, FONT) }
}

pub(in super::super) fn chip_rect(at: Point, text: &Text) -> Rect {
    Label::block(at, text, CHIP, SECONDARY).rect().inflate(size::GAP_MD, size::GAP_XS)
}

pub(in super::super) fn clean(line: &str) -> String {
    let line = line.trim().trim_matches('"');
    if line.matches('~').count() % 2 != 0 || line.contains("$$") {
        return line.to_owned();
    }
    let mut open = false;
    line.chars().map(|c| if c == '~' { open = !open; if open { '<' } else { '>' } } else { c }).collect()
}

pub(in super::super) struct Label {
    pub at: Point,
    pub text: String,
    pub size: f64,
    pub brush: BrushIndex,
    pub weight: Option<f32>,
    pub mono: bool,
    pub align: Alignment,
    pub width: f64,
    pub chip: Option<Hue>,
    pub backed: bool,
    pub rotation: f64,
}

impl Label {
    pub fn new(at: Point, text: impl Into<String>, size: f64, brush: BrushIndex) -> Self {
        Label { at, text: text.into(), size, brush, weight: None, mono: false, align: Alignment::Center, width: 0.0, chip: None, backed: false, rotation: 0.0 }
    }

    pub fn backed(self) -> Self {
        Label { backed: true, ..self }
    }

    pub fn rotated(self, degrees: f64) -> Self {
        Label { rotation: degrees, ..self }
    }

    pub fn block(at: Point, block: &Text, size: f64, brush: BrushIndex) -> Self {
        let text = block.lines.iter().map(|line| clean(line)).collect::<Vec<_>>().join("\n");
        Label { width: block.width * size / FONT, ..Label::new(at, text, size, brush) }
    }

    pub fn bold(self) -> Self {
        Label { weight: Some(SEMIBOLD), ..self }
    }

    pub fn medium(self) -> Self {
        Label { weight: Some(MEDIUM), ..self }
    }

    pub fn mono(self) -> Self {
        Label { mono: true, ..self }
    }

    pub fn start(self, width: f64) -> Self {
        Label { align: Alignment::Start, width, ..self }
    }

    pub fn beside(self, toward: f64) -> Self {
        Label { align: if toward < 0.0 { Alignment::End } else { Alignment::Start }, ..self }
    }

    pub fn rect(&self) -> Rect {
        let longest = self.text.lines().map(|line| line.chars().count()).max().unwrap_or(0) as f64;
        let w = match (self.width > 0.0, self.text.contains("$$")) {
            (true, _) => self.width,
            (false, true) => self.text.lines().map(|l| width(l, self.size)).fold(0.0, f64::max),
            (false, false) => longest * self.size * 0.6,
        };
        let h = self.text.lines().map(|l| tall(l, self.size)).sum::<f64>().max(self.size * 1.5);
        let x = aligned(self.align, self.at.x, w);
        let rect = Rect::new(x, self.at.y - h / 2.0, x + w, self.at.y + h / 2.0);
        if self.rotation == 0.0 {
            return rect;
        }
        let radians = self.rotation.to_radians();
        let (sin, cos) = (radians.sin(), radians.cos());
        let anchor = self.at;
        let corners = [
            Point::new(rect.x0, rect.y0),
            Point::new(rect.x1, rect.y0),
            Point::new(rect.x1, rect.y1),
            Point::new(rect.x0, rect.y1),
        ];
        let mut bounds: Option<Rect> = None;
        for corner in corners {
            let dx = corner.x - anchor.x;
            let dy = corner.y - anchor.y;
            let point = Point::new(
                anchor.x + dx * cos - dy * sin,
                anchor.y + dx * sin + dy * cos,
            );
            bounds = Some(match bounds {
                Some(existing) => existing.union(Rect::new(point.x, point.y, point.x, point.y)),
                None => Rect::new(point.x, point.y, point.x, point.y),
            });
        }
        bounds.unwrap_or(rect)
    }
}

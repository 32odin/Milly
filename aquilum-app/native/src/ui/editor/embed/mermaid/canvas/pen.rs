use masonry::kurbo::{BezPath, Cap, Join, PathEl, Shape, Stroke};

use super::super::super::panel::Tone as Hue;
use super::super::super::shade::{Look, Shade, narrow, small};
use super::super::super::tone::{Paint, Tone};
use super::BORDER;
use super::super::style::DASH;

#[derive(Clone, Copy)]
pub struct Pen {
    pub tone: Tone,
    pub width: f64,
    pub dashed: bool,
    pub to: Option<Hue>,
    pub rounded: bool,
    pub edge: bool,
}

impl Pen {
    pub fn new(tone: Tone, width: f64) -> Self {
        Pen { tone, width, dashed: false, to: None, rounded: false, edge: false }
    }

    /// Marks this stroke as a connector so the user's line-width preset scales it.
    pub fn edge(self) -> Self {
        Pen { edge: true, ..self }
    }

    pub fn border(tone: Tone) -> Self {
        Pen::new(tone, BORDER)
    }

    pub fn dashed(self) -> Self {
        Pen { dashed: true, ..self }
    }

    pub fn towards(self, to: Option<Hue>) -> Self {
        Pen { to, ..self }
    }

    pub fn ending(self) -> Self {
        Pen { tone: self.to.map_or(self.tone, Tone::Ink), to: None, ..self }
    }

    /// Round joins and caps at polyline corners.
    pub fn softened(self) -> Self {
        Pen { rounded: true, ..self }
    }

    pub(super) fn stroke(self) -> Stroke {
        let width = if self.edge {
            super::super::style::edge_width(self.width)
        } else {
            self.width
        };
        let mut stroke = Stroke::new(width);
        if self.dashed {
            stroke = stroke.with_dashes(0.0, DASH);
        } else if self.rounded {
            stroke = stroke.with_join(Join::Round).with_caps(Cap::Round);
        }
        stroke
    }

    pub(super) fn paint(self, fill: Option<Paint>) -> Paint {
        let rimmed = |look: Look| look.rimmed();
        match (self.tone, fill) {
            (Tone::Ink(_) | Tone::Role(..) | Tone::Panel(_), Some(Paint::Shade(s))) if rimmed(s.look) => Paint::Shade(Shade { rim: true, ..s }),
            (Tone::Ink(hue), _) => Paint::Shade(Shade {
                hue,
                look: Look::Line(self.to.filter(|_| super::super::style::appearance().gradients)),
                rim: false,
            }),
            (Tone::Solid(hue), _) => Paint::Shade(Shade { hue, look: Look::Flat, rim: false }),
            (Tone::Role(hue, look), _) => Paint::Shade(Shade { hue, look, rim: false }),
            (tone, _) => Paint::Tone(tone),
        }
    }
}

fn round(path: &BezPath) -> bool {
    small(path.bounding_box()) && !path.elements().iter().any(|el| matches!(el, PathEl::LineTo(_)))
}

pub(super) fn fill(path: &BezPath, tone: Tone) -> Paint {
    let (hue, look) = match tone {
        Tone::Panel(hue) => (hue, Look::Tile),
        Tone::Ink(hue) if round(path) => (hue, Look::Dot),
        Tone::Ink(hue) if narrow(path.bounding_box()) => (hue, Look::Flat),
        Tone::Ink(hue) => (hue, Look::Solid),
        Tone::Solid(hue) => (hue, Look::Flat),
        Tone::Faint(hue) => (hue, Look::Faint),
        Tone::Fade(hue) => (hue, Look::Area),
        Tone::Role(hue, look) => (hue, look),
        tone => return Paint::Tone(tone),
    };
    Paint::Shade(Shade { hue, look, rim: false })
}

pub(super) fn rim(fill: Option<Paint>) -> Option<Pen> {
    match fill? {
        Paint::Shade(Shade { hue, look, .. }) if look.rimmed() => {
            let width = if look == Look::Ring { super::LINK * 2.0 } else { super::BORDER };
            Some(Pen { dashed: look == Look::Bound, ..Pen::new(Tone::Role(hue, look), width) })
        }
        _ => None,
    }
}

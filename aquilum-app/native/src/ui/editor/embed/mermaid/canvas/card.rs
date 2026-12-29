use masonry::kurbo::{Circle, Point};

use super::super::super::super::markdown::{SECONDARY, TEXT};
use super::super::super::panel::Tone as Hue;
use super::super::super::tone::Tone;
use super::{Canvas, FONT, Label, width};
use crate::ui::tokens::size;

const DOT: f64 = 8.0;
const KEY: f64 = 12.0;
const KEY_LINE: f64 = 15.0;
const TITLE_LINE: f64 = 17.0;
const HEAD_PAD: f64 = size::GAP_2XL;
const TITLE_GAP: f64 = size::GAP_MD;
const LEGEND_GAP: f64 = size::GAP_MD;

#[derive(Default)]
pub(super) struct Head {
    title: Option<String>,
    legend: Vec<(Hue, String)>,
}

impl Canvas {
    pub fn card(&mut self, title: Option<&str>, legend: Vec<(Hue, String)>) {
        self.head = Some(Head { title: title.map(str::to_owned), legend });
    }

    pub fn title(&mut self, title: Option<&str>, legend: Vec<(Hue, String)>) {
        self.head = Some(Head { title: title.map(str::to_owned), legend });
    }

    /// Fills in a generic source/frontmatter title when a renderer did not
    /// produce its own, keeping any legend it registered.
    pub fn supply_title(&mut self, title: Option<&str>) {
        let Some(title) = title.filter(|title| !title.trim().is_empty()) else { return };
        let head = self.head.get_or_insert_with(Head::default);
        if head.title.as_deref().is_none_or(|current| current.trim().is_empty()) {
            head.title = Some(title.to_owned());
        }
    }

    /// One heading recipe for every Mermaid diagram: centered semibold title
    /// above the content, consistent top/side padding and a left-aligned legend
    /// row beneath the title (above the body).
    pub(super) fn heading(&mut self) {
        let Some(body) = self.bounds else { return };
        let head = self.head.take().unwrap_or_default();
        let mut top = body.y0;
        if !head.legend.is_empty() {
            let y = top - LEGEND_GAP - KEY_LINE / 2.0;
            let mut x = body.x0;
            for (hue, name) in head.legend {
                self.shape(Circle::new((x + DOT / 2.0, y), DOT / 2.0), Some(Tone::Solid(hue)), None);
                x += DOT + size::GAP_MD;
                let w = width(&name, KEY);
                self.label(Label::new(Point::new(x, y), name, KEY, SECONDARY).medium().start(w));
                x += w + size::GAP_2XL;
            }
            top = y - KEY_LINE / 2.0;
        }
        if let Some(title) = head.title.filter(|t| !t.trim().is_empty()) {
            let center_x = body.center().x;
            let y = top - TITLE_GAP - TITLE_LINE / 2.0;
            self.label(Label::new(Point::new(center_x, y), title, FONT, TEXT).bold());
        }
        self.grow(body.inflate(HEAD_PAD, HEAD_PAD));
    }
}

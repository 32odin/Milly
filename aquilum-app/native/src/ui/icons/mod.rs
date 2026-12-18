mod app;
mod arrows;
mod editor;
mod files;
mod links;
pub mod logos;
mod lucide;

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use masonry::imaging::{PaintSink, Painter};
use masonry::kurbo::{Affine, BezPath, Cap, Circle, Join, Point, RoundedRect, Shape as _, Stroke};
use masonry::peniko::Color;

pub use app::*;
pub use arrows::*;
pub use editor::*;
pub use files::*;
pub use links::*;

pub enum Shape {
    Path(&'static str),
    Rect { x: f64, y: f64, w: f64, h: f64, rx: f64 },
    Circle { cx: f64, cy: f64, r: f64 },
}

#[derive(Clone, Copy)]
enum Source {
    Shapes(&'static [Shape]),
    Named(&'static str),
    Drawing(u16),
}

#[derive(Clone, Copy)]
pub struct Icon {
    source: Source,
    grid: f64,
    turn: f64,
}

#[derive(Default)]
struct Outline {
    stroke: BezPath,
    fill: BezPath,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Key {
    Shapes(usize, usize),
    Drawing(u16),
}

thread_local! {
    static OUTLINES: RefCell<HashMap<Key, Rc<Outline>>> = RefCell::new(HashMap::new());
}

pub fn names() -> Vec<&'static str> {
    lucide::names().collect()
}

pub fn search(query: &str) -> Vec<usize> {
    lucide::search(query).into_iter().map(usize::from).collect()
}

impl Icon {
    pub const fn named(name: &'static str) -> Self {
        Icon { source: Source::Named(name), grid: 24.0, turn: 0.0 }
    }

    pub fn find(name: &str) -> Option<Self> {
        lucide::find(name).map(|drawing| Self::nth(drawing.into()))
    }

    pub fn nth(index: usize) -> Self {
        Icon { source: Source::Drawing(index as u16), grid: 24.0, turn: 0.0 }
    }

    pub const fn on_grid(shapes: &'static [Shape], grid: f64) -> Self {
        Icon { source: Source::Shapes(shapes), grid, turn: 0.0 }
    }

    pub fn turned(self, turn: f64) -> Self {
        Icon { turn, ..self }
    }

    pub fn draw(
        &self,
        painter: &mut Painter<'_, impl PaintSink + ?Sized>,
        origin: Point,
        size: f64,
        stroke_width: f64,
        color: Color,
    ) {
        let scale = size / self.grid;
        let center = Point::new(self.grid / 2.0, self.grid / 2.0);
        let transform = Affine::translate(origin.to_vec2()) * Affine::scale(scale) * Affine::rotate_about(self.turn, center);
        let stroke = Stroke::new(stroke_width * scale).with_caps(Cap::Round).with_join(Join::Round);
        let outline = self.outline();
        painter.stroke(&(transform * &outline.stroke), &stroke, color).draw();
        if !outline.fill.is_empty() {
            painter.fill(transform * &outline.fill, color).draw();
        }
    }

    fn outline(&self) -> Rc<Outline> {
        let (key, own) = match self.source {
            Source::Shapes(shapes) => (Key::Shapes(shapes.as_ptr() as usize, shapes.len()), shapes),
            Source::Named(name) => (Key::Drawing(lucide::find(name).unwrap_or(u16::MAX)), &[][..]),
            Source::Drawing(drawing) => (Key::Drawing(drawing), &[][..]),
        };
        OUTLINES.with_borrow_mut(|outlines| {
            Rc::clone(outlines.entry(key).or_insert_with(|| {
                let mut outline = Outline::default();
                let mut add = |filled: bool, shape: &Shape| {
                    let path = match *shape {
                        Shape::Path(d) => BezPath::from_svg(d).unwrap_or_default(),
                        Shape::Rect { x, y, w, h, rx } => RoundedRect::new(x, y, x + w, y + h, rx).to_path(0.1),
                        Shape::Circle { cx, cy, r } => Circle::new((cx, cy), r).to_path(0.1),
                    };
                    if filled {
                        outline.fill.extend(path.iter());
                    }
                    outline.stroke.extend(path);
                };
                own.iter().for_each(|shape| add(false, shape));
                if let Key::Drawing(drawing) = key {
                    lucide::shapes(drawing).for_each(|(filled, shape)| add(filled, &shape));
                }
                Rc::new(outline)
            }))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_geometry_is_shared_across_repaints_and_turns_cover_audit() {
        for icon in [CHEVRON_DOWN, MORE_HORIZONTAL, FILE, UPLOAD] {
            let first = icon.outline();
            assert!(!first.stroke.elements().is_empty());
            assert!(Rc::ptr_eq(&first, &icon.outline()));
            assert!(Rc::ptr_eq(&first, &icon.turned(0.75).outline()));
        }
    }

    #[test]
    fn every_named_icon_is_in_the_lucide_table_and_found_by_keywords() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ui/icons");
        let sources: String = std::fs::read_dir(folder).unwrap().map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap()).collect();
        let named = sources.split("named(\"").skip(1).filter_map(|rest| rest.split_once('"').map(|(name, _)| name));
        let missing: Vec<&str> = named.filter(|name| Icon::find(name).is_none()).collect();
        assert!(missing.is_empty(), "нет в Lucide: {missing:?}");
        assert!(Icon::find("LiStar").is_none() && Icon::find("history").is_some(), "старые имена Lucide находятся, чужие нет");
        let house = names().iter().position(|name| *name == "house");
        assert_eq!(search("дом").first().copied(), house, "по русскому слову первым находится дом");
        assert_eq!(search("home").first().copied(), house, "по второму имени первым находится дом");
        assert_eq!(search("").len(), names().len(), "без запроса видны все иконки");
    }

    #[test]
    fn small_dots_are_filled_like_in_lucide() {
        assert!(!PALETTE.outline().fill.is_empty(), "точки палитры должны быть залиты, а не только обведены");
        assert!(SEARCH.outline().fill.is_empty());
    }

    #[test]
    fn app_icons_have_transparent_corners() {
        let icons: [(&str, &[u8]); 4] = [
            ("icon-64", include_bytes!("../../../assets/icon-64.png")),
            ("32x32", include_bytes!("../../../icons/32x32.png")),
            ("128x128", include_bytes!("../../../icons/128x128.png")),
            ("128x128@2x", include_bytes!("../../../icons/128x128@2x.png")),
        ];
        for (name, bytes) in icons {
            let image = image::load_from_memory(bytes).unwrap_or_else(|error| panic!("{name}: {error}")).to_rgba8();
            let (width, height) = image.dimensions();
            for (x, y) in [(0, 0), (width - 1, 0), (0, height - 1), (width - 1, height - 1)] {
                assert_eq!(image.get_pixel(x, y)[3], 0, "{name}: corner ({x}, {y}) must be transparent");
            }
            assert_eq!(image.get_pixel(width / 2, height / 2)[3], 255, "{name}: center must stay opaque");
        }
    }
}

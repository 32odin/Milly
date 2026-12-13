//! Neutral display list. Plugins return a `Scene`; the native layer draws it
//! without exposing Masonry, vello or any other UI type.

/// Everything a plugin may draw in v0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Scene {
    pub items: Vec<SceneItem>,
    /// Clickable regions that map back to plugin-provided identifiers.
    pub hits: Vec<HitRegion>,
}

impl Scene {
    pub fn new() -> Self {
        Scene::default()
    }

    pub fn push(&mut self, item: SceneItem) {
        self.items.push(item);
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum SceneItem {
    Group {
        transform: Transform,
        clip: Option<Rect>,
        items: Vec<SceneItem>,
    },
    Rect {
        rect: Rect,
        radius: f64,
        fill: Option<Brush>,
        stroke: Option<Stroke>,
    },
    Text {
        spans: Vec<TextSpan>,
        at: Point,
        size: f32,
        /// Default brush for spans that do not set their own.
        brush: Brush,
    },
    Image {
        source: String,
        rect: Rect,
    },
    Path {
        segments: Vec<PathSegment>,
        fill: Option<Brush>,
        stroke: Option<Stroke>,
    },
}

/// A run of text with its own brush inside one [`SceneItem::Text`].
#[derive(Clone, Debug, PartialEq)]
pub struct TextSpan {
    pub text: String,
    pub brush: Option<Brush>,
}

impl TextSpan {
    pub fn new(text: impl Into<String>) -> Self {
        TextSpan {
            text: text.into(),
            brush: None,
        }
    }

    pub fn brushed(text: impl Into<String>, brush: impl Into<Brush>) -> Self {
        TextSpan {
            text: text.into(),
            brush: Some(brush.into()),
        }
    }
}

/// Measures text without exposing fonts. Hosts with real fonts override the
/// default approximation.
pub trait TextMeasure: Send + Sync {
    fn measure_text(&self, text: &str, size: f32, max_width: Option<f64>) -> TextMetrics;
}

/// Headless fallback: 0.6 em per character, 1.3 em line height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Approximate;

impl TextMeasure for Approximate {
    fn measure_text(&self, text: &str, size: f32, max_width: Option<f64>) -> TextMetrics {
        let size = f64::from(size.max(1.0));
        let mut widest: f64 = 0.0;
        let mut lines = 0;
        for line in text.split('\n') {
            lines += 1;
            let width = line.chars().count() as f64 * size * 0.6;
            widest = widest.max(max_width.map_or(width, |room| width.min(room.max(0.0))));
        }
        TextMetrics {
            width: widest,
            height: lines as f64 * size * 1.3,
        }
    }
}

/// Result of laying out text with the host font, in logical pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TextMetrics {
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Point { x, y }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Rect {
            x,
            y,
            width,
            height,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color { r, g, b, a }
    }

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color::rgba(r, g, b, 255)
    }
}

/// A concrete color or a host theme token such as `"text-accent"`.
#[derive(Clone, Debug, PartialEq)]
pub enum Brush {
    Color(Color),
    Token(String),
}

impl From<Color> for Brush {
    fn from(color: Color) -> Self {
        Brush::Color(color)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    pub width: f64,
    pub brush: Brush,
}

impl Stroke {
    pub fn new(width: f64, brush: impl Into<Brush>) -> Self {
        Stroke {
            width,
            brush: brush.into(),
        }
    }
}

/// A 2D affine transform in column-major order: `[a, b, c, d, e, f]` maps
/// `(x, y)` to `(a*x + c*y + e, b*x + d*y + f)`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub matrix: [f64; 6],
}

impl Default for Transform {
    fn default() -> Self {
        Transform::identity()
    }
}

impl Transform {
    pub fn identity() -> Self {
        Transform {
            matrix: [1.0, 0.0, 0.0, 1.0, 0.0, 0.0],
        }
    }

    pub fn translate(dx: f64, dy: f64) -> Self {
        Transform {
            matrix: [1.0, 0.0, 0.0, 1.0, dx, dy],
        }
    }

    pub fn scale(sx: f64, sy: f64) -> Self {
        Transform {
            matrix: [sx, 0.0, 0.0, sy, 0.0, 0.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathSegment {
    MoveTo(Point),
    LineTo(Point),
    QuadTo(Point, Point),
    CubicTo(Point, Point, Point),
    Close,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HitRegion {
    pub id: String,
    pub rect: Rect,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_empty_scene_has_nothing_to_draw() {
        let scene = Scene::new();
        assert!(scene.is_empty());
        assert!(scene.hits.is_empty());
    }

    #[test]
    fn a_rect_scene_keeps_its_geometry_and_theme_token() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Rect {
            rect: Rect::new(1.0, 2.0, 30.0, 40.0),
            radius: 4.0,
            fill: Some(Brush::Token("surface".into())),
            stroke: Some(Stroke::new(1.0, Color::rgb(255, 0, 0))),
        });
        assert!(!scene.is_empty());
        assert!(matches!(&scene.items[0], SceneItem::Rect { rect, .. } if rect.width == 30.0));
    }

    #[test]
    fn a_text_item_keeps_its_spans() {
        let mut scene = Scene::new();
        scene.push(SceneItem::Text {
            spans: vec![
                TextSpan::new("Hello "),
                TextSpan::brushed("world", Brush::Token("accent".into())),
            ],
            at: Point::new(1.0, 2.0),
            size: 14.0,
            brush: Brush::Color(Color::rgb(0, 0, 0)),
        });
        assert!(
            matches!(&scene.items[0], SceneItem::Text { spans, .. } if spans.len() == 2 && spans[1].brush.is_some())
        );
    }

    #[test]
    fn the_default_measurement_wraps_at_the_given_width() {
        let metrics = Approximate.measure_text("abcd\nef", 10.0, Some(12.0));
        assert_eq!(metrics.width, 12.0);
        assert!((metrics.height - 26.0).abs() < f64::EPSILON);
    }

    #[test]
    fn transforms_start_as_identity() {
        assert_eq!(Transform::default(), Transform::identity());
    }
}

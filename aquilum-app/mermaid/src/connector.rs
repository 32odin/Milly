//! Shared connector appearance settings and smooth/straight path geometry.

use crate::layout::Point;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Appearance {
    pub smooth_connectors: bool,
    pub shadows: bool,
    pub line_scale: f64,
    pub density: f64,
    pub gradients: bool,
    pub corner_scale: f64,
}

impl Default for Appearance {
    fn default() -> Self {
        Self {
            smooth_connectors: true,
            shadows: true,
            line_scale: 1.0,
            density: 1.0,
            gradients: true,
            corner_scale: 1.0,
        }
    }
}

impl Appearance {
    pub fn from_presets(
        connectors: &str,
        shadows: bool,
        line_width: &str,
        density: &str,
        gradients: bool,
        corners: &str,
    ) -> Self {
        const LINE_THIN: f64 = 0.75;
        const LINE_NORMAL: f64 = 1.0;
        const LINE_BOLD: f64 = 1.35;
        const DENSITY_COMPACT: f64 = 0.82;
        const DENSITY_NORMAL: f64 = 1.0;
        const DENSITY_SPACIOUS: f64 = 1.22;
        const CORNERS_MINIMAL: f64 = 0.35;
        const CORNERS_NORMAL: f64 = 1.0;
        const CORNERS_SOFT: f64 = 1.5;
        Self {
            smooth_connectors: connectors != "straight",
            shadows,
            line_scale: match line_width {
                "thin" => LINE_THIN,
                "bold" => LINE_BOLD,
                _ => LINE_NORMAL,
            },
            density: match density {
                "compact" => DENSITY_COMPACT,
                "spacious" => DENSITY_SPACIOUS,
                _ => DENSITY_NORMAL,
            },
            gradients,
            corner_scale: match corners {
                "square" => CORNERS_MINIMAL,
                "soft" => CORNERS_SOFT,
                _ => CORNERS_NORMAL,
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PathOp {
    Move(Point),
    Line(Point),
    Quad { ctrl: Point, to: Point },
}

fn distance(a: Point, b: Point) -> f64 {
    (a.x - b.x).hypot(a.y - b.y)
}

/// Builds a connector path from routed points. Smooth mode rounds every bend
/// with a quadratic corner; straight mode keeps the raw polyline.
pub fn connector_path(points: &[Point], smooth: bool, corner_radius: f64) -> Vec<PathOp> {
    let mut clean: Vec<Point> = Vec::new();
    for point in points {
        if clean
            .last()
            .is_none_or(|last| distance(*last, *point) > 0.25)
        {
            clean.push(*point);
        }
    }
    if clean.len() < 2 {
        return Vec::new();
    }
    if !smooth || corner_radius <= 0.01 {
        let mut out = Vec::with_capacity(clean.len());
        out.push(PathOp::Move(clean[0]));
        out.extend(clean[1..].iter().copied().map(PathOp::Line));
        return out;
    }
    let mut out = Vec::with_capacity(clean.len() * 2);
    out.push(PathOp::Move(clean[0]));
    for index in 1..clean.len() - 1 {
        let prev = clean[index - 1];
        let curr = clean[index];
        let next = clean[index + 1];
        let in_len = distance(prev, curr);
        let out_len = distance(curr, next);
        if in_len < 0.01 || out_len < 0.01 {
            continue;
        }
        let ux = (prev.x - curr.x) / in_len;
        let uy = (prev.y - curr.y) / in_len;
        let vx = (next.x - curr.x) / out_len;
        let vy = (next.y - curr.y) / out_len;
        // Nearly straight continuation: no corner to round.
        if ux * vx + uy * vy < -0.985 {
            out.push(PathOp::Line(curr));
            continue;
        }
        let radius = corner_radius.min(in_len / 2.0).min(out_len / 2.0);
        let start = Point::new(curr.x + ux * radius, curr.y + uy * radius);
        let end = Point::new(curr.x + vx * radius, curr.y + vy * radius);
        out.push(PathOp::Line(start));
        out.push(PathOp::Quad {
            ctrl: curr,
            to: end,
        });
    }
    out.push(PathOp::Line(*clean.last().unwrap()));
    out
}

/// Builds a closed quadratic-rounded polygon path (radar areas, pie wedges,
/// etc.). `tension` in `0..=1` scales each corner radius; zero keeps straight
/// polygon edges while negative values are clamped to zero.
pub fn rounded_closed_path(points: &[Point], tension: f64) -> Vec<PathOp> {
    let clean: Vec<Point> = points
        .iter()
        .copied()
        .filter(|point| point.x.is_finite() && point.y.is_finite())
        .collect();
    let n = clean.len();
    if n < 2 {
        return Vec::new();
    }
    let tension = tension.clamp(0.0, 1.0);
    let mut out = Vec::with_capacity(n * 2 + 1);
    let mut first_enter = None;
    for index in 0..n {
        let prev = clean[(index + n - 1) % n];
        let here = clean[index];
        let next = clean[(index + 1) % n];
        let in_len = distance(prev, here);
        let out_len = distance(here, next);
        let radius = if in_len < 0.001 || out_len < 0.001 {
            0.0
        } else {
            (in_len.min(out_len) * tension * 0.5).min(in_len.min(out_len) * 0.45)
        };
        if radius <= 0.01 {
            if index == 0 {
                out.push(PathOp::Move(here));
            } else {
                out.push(PathOp::Line(here));
            }
            first_enter.get_or_insert(here);
            continue;
        }
        let enter = Point::new(
            here.x + (prev.x - here.x) / in_len * radius,
            here.y + (prev.y - here.y) / in_len * radius,
        );
        let exit = Point::new(
            here.x + (next.x - here.x) / out_len * radius,
            here.y + (next.y - here.y) / out_len * radius,
        );
        first_enter.get_or_insert(enter);
        if index == 0 {
            out.push(PathOp::Move(enter));
        } else {
            out.push(PathOp::Line(enter));
        }
        out.push(PathOp::Quad {
            ctrl: here,
            to: exit,
        });
    }
    if let Some(first) = first_enter {
        out.push(PathOp::Line(first));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Point {
        Point::new(x, y)
    }

    #[test]
    fn straight_mode_preserves_polyline_points() {
        let points = [p(0.0, 0.0), p(40.0, 0.0), p(40.0, 30.0)];
        assert_eq!(
            connector_path(&points, false, 8.0),
            vec![
                PathOp::Move(points[0]),
                PathOp::Line(points[1]),
                PathOp::Line(points[2]),
            ]
        );
    }

    #[test]
    fn smooth_mode_rounds_bends_and_clamps_short_segments() {
        let points = [p(0.0, 0.0), p(40.0, 0.0), p(40.0, 30.0)];
        let path = connector_path(&points, true, 8.0);
        assert_eq!(path[0], PathOp::Move(points[0]));
        assert_eq!(path[1], PathOp::Line(p(32.0, 0.0)));
        assert_eq!(
            path[2],
            PathOp::Quad {
                ctrl: points[1],
                to: p(40.0, 8.0)
            }
        );
        assert_eq!(path[3], PathOp::Line(points[2]));
        let short = connector_path(&[p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0)], true, 20.0);
        assert_eq!(
            short[2],
            PathOp::Quad {
                ctrl: p(4.0, 0.0),
                to: p(4.0, 2.0)
            }
        );
    }

    #[test]
    fn deduplicates_repeated_points_and_skips_straight_continuations() {
        let points = [p(0.0, 0.0), p(10.0, 0.0), p(10.0, 0.0), p(20.0, 0.0)];
        let path = connector_path(&points, true, 8.0);
        assert_eq!(
            path,
            vec![
                PathOp::Move(p(0.0, 0.0)),
                PathOp::Line(p(10.0, 0.0)),
                PathOp::Line(p(20.0, 0.0)),
            ]
        );
    }

    #[test]
    fn empty_and_single_point_paths_are_empty() {
        assert!(connector_path(&[], true, 8.0).is_empty());
        assert!(connector_path(&[p(1.0, 1.0)], true, 8.0).is_empty());
    }
}

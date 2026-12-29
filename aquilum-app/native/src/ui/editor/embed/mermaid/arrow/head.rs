use masonry::kurbo::{Circle, Line, Point, Vec2};
use mermaid_rs_renderer::{Edge, EdgeArrowhead, EdgeDecoration as Mark, EdgeStyle};

use super::super::super::shade::Look;
use super::super::super::tone::Tone;
use super::super::canvas::{Canvas, LINK, Pen};
use super::super::shape::polygon;
use super::super::style::{ARROW_HEAD as HEAD, ARROW_MARK as MARK};

const DIAMOND: f64 = HEAD * std::f64::consts::SQRT_2;

pub(super) fn pen(style: EdgeStyle, tone: Tone) -> Pen {
    let pen = Pen::new(tone, if style == EdgeStyle::Thick { LINK + 1.0 } else { LINK }).edge();
    if style == EdgeStyle::Dotted { pen.dashed() } else { pen }
}

#[derive(Clone, Copy)]
pub(super) enum End {
    None,
    Arrow,
    Hollow,
    Open,
    Mark(Mark),
}

impl End {
    fn of(arrow: bool, kind: Option<EdgeArrowhead>, mark: Option<Mark>) -> End {
        match (mark, arrow, kind) {
            (Some(mark), ..) => End::Mark(mark),
            (None, true, Some(EdgeArrowhead::OpenTriangle)) => End::Hollow,
            (None, true, Some(EdgeArrowhead::ClassDependency)) => End::Open,
            (None, true, None) => End::Arrow,
            (None, false, _) => End::None,
        }
    }

    pub fn pair(edge: &Edge) -> [End; 2] {
        [
            End::of(edge.arrow_start, edge.arrow_start_kind, edge.start_decoration),
            End::of(edge.arrow_end, edge.arrow_end_kind, edge.end_decoration),
        ]
    }

    pub fn inset(self) -> f64 {
        match self {
            End::Arrow => HEAD - 1.0,
            End::Hollow => HEAD * 1.3,
            End::Mark(Mark::Circle) => MARK * 1.2,
            End::Mark(Mark::Diamond | Mark::DiamondFilled) => DIAMOND,
            End::Mark(Mark::CrowsFootOne | Mark::CrowsFootZeroOne | Mark::CrowsFootMany | Mark::CrowsFootZeroMany) => MARK * 2.2,
            _ => 0.0,
        }
    }

    pub fn draw(self, tip: Point, dir: Vec2, pen: Pen, canvas: &mut Canvas) {
        let side = Vec2::new(-dir.y, dir.x);
        let at = |along: f64, across: f64| tip - dir * along + side * across;
        let pen = Pen { dashed: false, to: None, ..pen };
        let line = |canvas: &mut Canvas, a: Point, b: Point| canvas.shape(Line::new(a, b), None, Some(pen));
        let ring = |canvas: &mut Canvas, along: f64| canvas.shape(Circle::new(at(along, 0.0), MARK * 0.6), Some(Tone::Editor), Some(pen));
        let solid = if let Tone::Ink(h) = pen.tone { Tone::Role(h, Look::Tip) } else { pen.tone };
        match self {
            End::None => {}
            End::Arrow => canvas.shape(polygon(&[tip, at(HEAD, HEAD * 0.45), at(HEAD, -HEAD * 0.45)], true), Some(solid), None),
            End::Hollow => canvas.shape(polygon(&[tip, at(HEAD * 1.3, HEAD * 0.6), at(HEAD * 1.3, -HEAD * 0.6)], true), Some(Tone::Editor), Some(pen)),
            End::Open => canvas.shape(polygon(&[at(HEAD, HEAD * 0.5), tip, at(HEAD, -HEAD * 0.5)], false), None, Some(pen)),
            End::Mark(Mark::Circle) => ring(canvas, MARK * 0.6),
            End::Mark(Mark::Cross) => {
                line(canvas, at(MARK * 1.4, MARK * 0.7), at(0.0, -MARK * 0.7));
                line(canvas, at(MARK * 1.4, -MARK * 0.7), at(0.0, MARK * 0.7));
            }
            End::Mark(mark @ (Mark::Diamond | Mark::DiamondFilled)) => {
                let half = DIAMOND / 2.0;
                let diamond = polygon(&[tip, at(half, half), at(DIAMOND, 0.0), at(half, -half)], true);
                if mark == Mark::DiamondFilled {
                    canvas.shape(diamond, Some(solid), None);
                } else {
                    canvas.shape(diamond, None, Some(pen));
                }
            }
            End::Mark(mark @ (Mark::CrowsFootOne | Mark::CrowsFootZeroOne | Mark::CrowsFootMany | Mark::CrowsFootZeroMany)) => {
                let soft = Pen { rounded: true, ..pen };
                let bar = MARK * 0.78;
                let tick = |canvas: &mut Canvas, along: f64| canvas.shape(Line::new(at(along, -bar), at(along, bar)), None, Some(soft));
                let circle = |canvas: &mut Canvas, along: f64| canvas.shape(Circle::new(at(along, 0.0), MARK * 0.55), Some(Tone::Editor), Some(soft));
                let fan = |canvas: &mut Canvas, base: f64| {
                    let root = at(base, 0.0);
                    for foot in [at(0.4, bar), at(0.4, 0.0), at(0.4, -bar)] {
                        canvas.shape(Line::new(root, foot), None, Some(soft));
                    }
                };
                match mark {
                    Mark::CrowsFootOne => {
                        tick(canvas, 1.8);
                        tick(canvas, 6.0);
                    }
                    Mark::CrowsFootZeroOne => {
                        tick(canvas, 1.8);
                        circle(canvas, 7.2);
                    }
                    Mark::CrowsFootMany => {
                        fan(canvas, 5.8);
                        tick(canvas, 7.4);
                    }
                    Mark::CrowsFootZeroMany => {
                        fan(canvas, 5.4);
                        circle(canvas, 8.6);
                    }
                    _ => {}
                }
            }
        }
    }
}

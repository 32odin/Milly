mod plan;
#[cfg(test)]
mod tests;

use masonry::kurbo::{Circle, Line, Point, Rect, RoundedRect, RoundedRectRadii};
use mermaid_rs_renderer::Graph;

use super::super::super::markdown::{ON_ACCENT, TEXT};
use super::super::panel::Tone as Hue;
use super::super::shade::Look;
use super::super::tone::{Tone, ink};
use super::canvas::{BODY, Canvas, FONT, LINK, Label, Pen, SMALL};
use super::{arrow, graph, hue};
use crate::i18n::t;
use crate::ui::tokens::size;
use plan::{INSET, LOOP, Plan, TAB, lead, plan, tab, words};

const NUMBER: f64 = 9.0;

fn frames(graph: &Graph, plan: &Plan, backgrounds: bool, canvas: &mut Canvas) {
    let accent = Pen::border(Tone::Accent).dashed();
    let mut order: Vec<(usize, f64)> = plan.frames.iter().enumerate().map(|(i, (_, r, _))| (i, r.width() * r.height())).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (index, _) in order {
        let (k, r, dividers) = &plan.frames[index];
        let frame = &graph.sequence_frames[*k];
        match (words(frame.kind), backgrounds) {
            (None, true) => canvas.shape(RoundedRect::from_rect(*r, size::RADIUS_XL), Some(Tone::Panel(Hue::Accent)), None),
            (Some((first, next)), false) => {
                canvas.shape(RoundedRect::from_rect(*r, size::RADIUS_XL), None, Some(accent));
                let heads = std::iter::once((r.y0, first, size::RADIUS_XL)).chain(dividers.iter().map(|y| (*y, next, 0.0)));
                for ((y, word, corner), section) in heads.zip(&frame.sections) {
                    if corner == 0.0 {
                        canvas.shape(Line::new((r.x0, y), (r.x1, y)), None, Some(accent));
                    }
                    let (word, condition) = (t(word), section.label.clone().unwrap_or_default());
                    let plate = Rect::new(r.x0, y, r.x0 + tab(&word, &condition), y + TAB);
                    canvas.shape(RoundedRect::from_rect(plate, RoundedRectRadii::new(corner, 0.0, size::RADIUS_LG, 0.0)), Some(Tone::Accent), None);
                    let mid = plate.center().y;
                    canvas.label(Label::new(Point::new(plate.x0 + lead(&word), mid), condition, FONT - 1.0, ON_ACCENT).start(0.0));
                    canvas.label(Label::new(Point::new(plate.x0 + INSET * 0.75, mid), word, FONT - 1.0, ON_ACCENT).bold().start(0.0));
                }
            }
            _ => {}
        }
    }
}

pub(super) fn draw(graph: &Graph, canvas: &mut Canvas) {
    let plan = plan(graph);
    let Some(first) = plan.columns.first() else { return };
    let column = |id: &String| graph.sequence_participants.iter().position(|p| p == id).unwrap_or(0);
    let x = |id: &String| plan.columns.get(column(id)).map_or(first.x, |c| c.x);
    for (i, group) in graph.sequence_boxes.iter().enumerate() {
        let members: Vec<usize> = group.participants.iter().map(column).collect();
        if members.is_empty() {
            continue;
        }
        let (Some(left), Some(right)) = (members.iter().map(|&k| plan.columns[k].x - plan.columns[k].width / 2.0).reduce(f64::min), members.iter().map(|&k| plan.columns[k].x + plan.columns[k].width / 2.0).reduce(f64::max)) else {
            continue;
        };
        let rect = Rect::new(left - size::GAP_LG, 0.0, right + size::GAP_LG, plan.top + plan.head);
        canvas.shape(RoundedRect::from_rect(rect, size::RADIUS_XL), Some(Tone::Panel(hue(i))), None);
        if let Some(label) = group.label.as_deref().filter(|label| !label.trim().is_empty()) {
            canvas.label(Label::new(Point::new(rect.x0 + size::GAP_XL, plan.top / 2.0), label, SMALL, ink(hue(i))).bold().start(0.0));
        }
    }
    frames(graph, &plan, true, canvas);
    for (k, c) in plan.columns.iter().enumerate() {
        canvas.shape(Line::new((c.x, plan.top + plan.head), (c.x, plan.bottom)), None, Some(Pen::new(Tone::Role(hue(k), Look::Life), LINK * 4.0 / 3.0).dashed()));
    }
    frames(graph, &plan, false, canvas);
    struct Bar {
        column: usize,
        depth: usize,
        top: f64,
        bottom: f64,
        first: usize,
        last: usize,
    }
    let mut active: std::collections::HashMap<usize, Vec<(usize, f64)>> = std::collections::HashMap::new();
    let mut bars: Vec<Bar> = Vec::new();
    for activation in &graph.sequence_activations {
        let k = column(&activation.participant);
        let y = plan.messages.get(activation.index).map_or(plan.bottom, |(y, _)| *y);
        match activation.kind {
            mermaid_rs_renderer::SequenceActivationKind::Activate => active.entry(k).or_default().push((activation.index, y)),
            mermaid_rs_renderer::SequenceActivationKind::Deactivate => {
                let stack = active.entry(k).or_default();
                if let Some((first, top)) = stack.pop() {
                    let depth = stack.len();
                    bars.push(Bar { column: k, depth, top, bottom: y.max(top + 18.0), first, last: activation.index });
                }
            }
        }
    }
    for (k, stack) in active {
        for (n, (first, top)) in stack.into_iter().enumerate() {
            bars.push(Bar { column: k, depth: n, top, bottom: plan.bottom, first, last: usize::MAX });
        }
    }
    bars.sort_by_key(|bar| bar.depth);
    let half_at = |k: usize, message: usize| -> f64 {
        bars.iter()
            .filter(|bar| bar.column == k && message >= bar.first && message <= bar.last)
            .map(|bar| 5.0 + bar.depth as f64 * 3.0)
            .fold(0.0, f64::max)
    };
    for bar in &bars {
        let x = plan.columns[bar.column].x;
        let half = 5.0 + bar.depth as f64 * 3.0;
        let r = RoundedRect::from_rect(Rect::new(x - half, bar.top, x + half, bar.bottom), size::RADIUS_SM);
        canvas.shape(r, Some(Tone::Panel(hue(bar.column))), Some(Pen::border(Tone::Ink(hue(bar.column)))));
    }
    for (i, (e, (y, label))) in graph.edges.iter().zip(&plan.messages).enumerate() {
        let (ka, kb) = (column(&e.from), column(&e.to));
        let (a, b) = (x(&e.from), x(&e.to));
        let numbered = graph.sequence_autonumber.map(|first| first + i);
        let lead = if numbered.is_some() { NUMBER + size::GAP_XS } else { 0.0 };
        let (points, text) = if e.from == e.to {
            let half = half_at(ka, i).max(5.0);
            let points = vec![Point::new(a + lead + half, *y), Point::new(a + LOOP + half, *y), Point::new(a + LOOP + half, y + LOOP * 0.8), Point::new(a + half, y + LOOP * 0.8)];
            (points, Label::block(Point::new(a + LOOP + half + size::GAP_LG, y + LOOP * 0.4), label, SMALL, TEXT).medium().start(label.width).backed())
        } else {
            let (dir, above) = ((b - a).signum(), label.height() / 2.0 + size::GAP_XS);
            let start = a + dir * (lead + half_at(ka, i));
            let end = b - dir * half_at(kb, i);
            (vec![Point::new(start, *y), Point::new(end.max(start + dir), *y)], Label::block(Point::new((start + end) / 2.0, y - above), label, SMALL, TEXT).medium().backed())
        };
        arrow::message(e.style, points, (hue(ka), hue(kb)), canvas);
        canvas.label(text);
        if let Some(number) = numbered {
            canvas.shape(Circle::new((a, *y), NUMBER), Some(Tone::Accent), None);
            canvas.label(Label::new(Point::new(a, *y), number.to_string(), FONT - 3.0, ON_ACCENT).bold());
        }
    }
    for (r, text) in &plan.notes {
        graph::note(canvas, *r, text);
    }
    for (k, c) in plan.columns.iter().enumerate() {
        let r = Rect::new(c.x - c.width / 2.0, plan.top, c.x + c.width / 2.0, plan.top + plan.head);
        canvas.shape(RoundedRect::from_rect(r, size::RADIUS_XL), Some(Tone::Panel(hue(k))), None);
        canvas.label(Label::block(r.center(), &c.name, BODY, ink(hue(k))).bold());
    }
}

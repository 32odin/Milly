//! Classic Mermaid backend: preserves the existing renderers unchanged.

use masonry::core::BrushIndex;
use masonry::parley::Layout;
use mermaid_rs_renderer::DiagramKind;

use super::super::{Drawing, Spec};
use super::canvas::Canvas;
use super::{VERTICAL_WIDTH, gantt, graph, laid_with, lines, own, pie, sequence, source_title, unsupported_card, unsupported_family};

pub(super) fn render(source: &str, available: f64, print: bool, make: &mut dyn FnMut(&Spec) -> Layout<BrushIndex>) -> Option<Drawing> {
    let title = source_title(source);
    let lines = lines(source);
    let head = lines.first()?.trim().to_lowercase();
    if let Some(family) = unsupported_family(&head) {
        return unsupported_card(family, title.as_deref(), available, print, make);
    }
    let mut canvas = Canvas::new(available - super::super::panel::PAD * 2.0);
    if let Some(draw) = own(&head) {
        draw(&lines[1..], &mut canvas);
    } else {
        let vertical = !print && available < VERTICAL_WIDTH;
        let laid = laid_with(source, vertical)?;
        match laid.graph.kind {
            DiagramKind::Sequence => sequence::draw(&laid.graph, &mut canvas),
            DiagramKind::Pie => pie::draw(&laid.graph, available - super::super::panel::PAD * 2.0, &mut canvas),
            DiagramKind::Gantt => gantt::draw(&laid.graph, &mut canvas),
            _ => graph::draw(&laid.graph, laid.scene.as_ref()?, &laid.loops, &mut canvas),
        }
    }
    canvas.supply_title(title.as_deref());
    canvas.finish(available, print, make)
}

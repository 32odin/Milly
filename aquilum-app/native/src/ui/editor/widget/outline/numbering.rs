use super::*;
use milly_editor::outline::Numbering;

fn listed(doc: &Document, i: usize) -> bool {
    let p = doc.paragraph(i);
    matches!(p.block, Block::Item(_) | Block::Code { .. }) || p.frame.list.is_some() || doc.slice(p.range()).trim().is_empty()
}

pub(in super::super) fn renumbered(doc: &Document, edited: Range<usize>) -> Vec<(Range<usize>, String)> {
    let (mut i, last) = (doc.at_offset(edited.start), doc.at_offset(edited.end));
    while i > 0 && listed(doc, i - 1) {
        i -= 1;
    }
    let mut numbering = Numbering::default();
    let mut out = Vec::new();
    while i < doc.line_count() && (i <= last || listed(doc, i)) {
        let p = doc.paragraph(i);
        match &p.block {
            Block::Item(item) => {
                if let Some(edit) = numbering.item(item.level(), item.ordered, doc.slice(p.range()), p.start) {
                    out.push(edit);
                }
            }
            _ if let Some(nest) = p.frame.list => numbering.nest(nest.level),
            _ if listed(doc, i) => {}
            _ => numbering.clear(),
        }
        i += 1;
    }
    out
}

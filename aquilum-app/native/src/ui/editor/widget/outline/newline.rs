use super::item::Item;
use super::*;
use aquilum_core::markdown::indent::Indent;

impl TextEditor {
    fn continued(&self, i: usize) -> Option<Item<'_>> {
        let p = self.doc.paragraph(i);
        let (Block::Text, Some(nest)) = (p.block, p.frame.list) else { return None };
        let owner = (0..i).rev().map(|j| self.doc.paragraph(j)).find(|p| matches!(&p.block, Block::Item(item) if item.level() == nest.level))?;
        let item = Item::parse(self.doc.slice(owner.range()))?;
        let line = self.doc.line(i);
        let (marker, _) = milly_content::markdown::quote::markers(line, usize::MAX);
        (Indent::of(&line[marker..]).columns == item.content_column()).then_some(item)
    }

    pub(in super::super) fn newline(&mut self, hard: bool) -> bool {
        let range = self.selection();
        if !range.is_empty() {
            return false;
        }
        let at = range.start;
        let i = self.doc.at_offset(at);
        let p = self.doc.paragraph(i);
        let Range { start, end } = p.range();
        let line = self.doc.slice(start..end);
        let item = Item::parse(line);
        let code_lead = p.block.is_code().then_some(p.frame.lead);
        let continued = if code_lead.is_none() && item.is_none() { self.continued(i) } else { None };
        let quote_marker = (p.frame.quote > 0).then_some(p.frame.marker);
        match milly_editor::outline::newline(line, at - start, hard, code_lead, item.as_ref(), continued.as_ref(), quote_marker) {
            milly_editor::outline::Newline::None => false,
            milly_editor::outline::Newline::Outdent => self.indent(false),
            milly_editor::outline::Newline::Insert(text) => {
                self.replace(at..at, &text, Kind::Other);
                true
            }
            milly_editor::outline::Newline::Replace(text) => {
                self.replace(start..end, &text, Kind::Other);
                true
            }
        }
    }
}

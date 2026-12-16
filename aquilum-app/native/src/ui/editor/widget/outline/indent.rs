use super::*;

impl TextEditor {
    pub(in super::super) fn indents(&self) -> bool {
        self.relay.is_none() || matches!(self.doc.paragraph(self.doc.at_offset(self.selection().start)).block, Block::Item(_))
    }

    pub(in super::super) fn indent(&mut self, more: bool) -> bool {
        let range = self.selection();
        let last = if range.end > range.start && self.doc.byte(range.end - 1) == b'\n' { range.end - 1 } else { range.end };
        let (start, end) = (self.doc.line_at(range.start).start, self.doc.line_at(last).end);
        let lines = self.doc.copy(start..end);
        let deepest = |at: usize| matches!(&self.doc.paragraph(self.doc.at_offset(at)).block, Block::Item(item) if item.deepest());
        let edits = milly_editor::outline::indent_edits(start, &lines, more, deepest);
        if edits.is_empty() {
            return false;
        }
        self.dispatch(edits, None, Kind::Other);
        true
    }
}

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
        (Indent::of(line).columns == item.content_column()).then_some(item)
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
        if p.block.is_code() {
            let lead = p.frame.lead;
            if lead == 0 || at < start + lead {
                return false;
            }
            self.replace(at..at, &format!("\n{}", &line[..lead]), Kind::Other);
            return true;
        }
        let item = Item::parse(line);
        if item.as_ref().is_some_and(|item| at < start + item.content()) {
            return false;
        }
        let (range, insert) = if hard {
            let Some(open) = item.or_else(|| self.continued(i)) else { return false };
            (at..at, format!("\n{}", open.hanging()))
        } else if let Some(item) = item {
            match (line[item.content()..].trim().is_empty(), item.indent.is_empty()) {
                (true, false) => return self.indent(false),
                (true, true) => (start..end, String::new()),
                (false, _) => (at..at, format!("\n{}{}", item.indent, item.next())),
            }
        } else if let Some(open) = self.continued(i) {
            (at..at, format!("\n{}{}", open.indent, open.next()))
        } else if p.frame.quote > 0 {
            match milly_editor::outline::quote_break(line, p.frame.marker) {
                milly_editor::outline::QuoteBreak::Remove => (start..end, "\n".to_owned()),
                milly_editor::outline::QuoteBreak::Insert(text) => (at..at, text),
            }
        } else {
            return false;
        };
        self.replace(range, &insert, Kind::Other);
        true
    }
}

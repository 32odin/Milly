use super::item::Item;
use super::*;

impl TextEditor {
    pub(in super::super) fn pasted_items(&self, text: &str) -> Option<String> {
        let range = self.selection();
        let p = self.doc.paragraph(self.doc.at_offset(range.start));
        if self.doc.markdown.is_none() || !text.contains('\n') || range.end > p.end() {
            return None;
        }
        let item = Item::parse(self.doc.slice(p.range()))?;
        if range.start < p.start + item.content() {
            return None;
        }
        milly_editor::outline::paste_items(text, &item)
    }
}

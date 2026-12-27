use super::*;
use crate::ui::editor::change::Change;

impl milly_editor::outline::OutlineSource for Document {
    fn line_count(&self) -> usize {
        self.line_count()
    }

    fn block(&self, line: usize) -> &Block {
        Document::block(self, line)
    }

    fn quote(&self, line: usize) -> u8 {
        self.paragraph(line).frame.quote
    }

    fn list_level(&self, line: usize) -> Option<usize> {
        self.paragraph(line).frame.list.map(|nest| nest.level)
    }

    fn text(&self, line: usize) -> &str {
        let p = self.paragraph(line);
        self.slice(p.range())
    }

    fn start(&self, line: usize) -> usize {
        self.paragraph(line).start
    }
}

pub(in super::super) fn restart_after(changes: &[Change]) -> Option<usize> {
    changes
        .iter()
        .filter(|change| {
            !change.removed.is_empty()
                && change.removed.split('\n').any(|line| {
                    milly_editor::outline::Item::parse(line)
                        .is_some_and(|item| item.number().is_some())
                })
        })
        .map(|change| change.at)
        .min()
}

pub(in super::super) fn renumbered(doc: &Document, edited: Range<usize>, restart: Option<usize>) -> Vec<(Range<usize>, String)> {
    let (first, last) = (doc.at_offset(edited.start), doc.at_offset(edited.end));
    match restart {
        Some(at) => milly_editor::outline::renumber_restarted(doc, first, last, Some(at)),
        None => milly_editor::outline::renumber(doc, first, last),
    }
}

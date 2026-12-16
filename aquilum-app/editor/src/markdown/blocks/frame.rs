use milly_content::markdown::indent::Indent;
use milly_content::markdown::quote as syntax;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Nest {
    pub level: usize,
    pub width: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Frame {
    pub list: Option<Nest>,
    pub quote: u8,
    pub panels: u8,
    pub panel: u8,
    pub outer: u8,
    pub closes: u8,
    pub inset: usize,
    pub marker: usize,
    pub lead: usize,
}

impl Frame {
    pub fn follow(&self, line: &str) -> Option<Frame> {
        let inset = if self.inset == 0 { 0 } else { Indent::of(line).bytes.min(self.inset) };
        let depth = usize::from(self.quote);
        let marker = match depth {
            0 => inset,
            _ => match syntax::markers(&line[inset..], depth) {
                (marker, found) if found == depth => inset + marker,
                _ => return None,
            },
        };
        Some(Frame { inset, marker, lead: marker, ..*self })
    }

    pub fn plain(self) -> Frame {
        Frame { panels: 0, panel: 0, outer: 0, closes: 0, ..self }
    }

    pub fn cut(&self, line: &str) -> usize {
        match self.panel {
            0 => self.inset,
            panel => self.inset + syntax::markers(&line[self.inset..], usize::from(panel)).0,
        }
    }
}

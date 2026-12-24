use milly_content::markdown::fence::language;
use milly_editor::document::runs::{self, Lines};
use milly_editor::highlight::Lang;
use milly_editor::markdown::{Block, Part, Reveal};

use super::Document;

impl Document {
    pub(super) fn run_end(&self, i: usize) -> Option<(usize, Reveal)> {
        runs::run_end(self, i)
    }

    pub(super) fn run_start(&self, i: usize) -> usize {
        runs::run_start(self, i)
    }

    fn plugin_active(&self, language: &str) -> bool {
        self.resolver
            .as_ref()
            .is_none_or(|resolver| resolver.plugin_active(language))
    }

    fn drawn(&self, i: usize, lang: Option<Lang>) -> Option<Part> {
        match lang {
            Some(Lang::Mermaid) if self.plugin_active("mermaid") => Some(Part::Mermaid),
            Some(Lang::Math) if self.plugin_active("math") => Some(Part::Math),
            Some(Lang::Dataview) if self.resolver.is_some() && self.plugin_active("dataview") => {
                Some(Part::Dataview)
            }
            _ => {
                let language = language(self.line(i));
                self.resolver
                    .as_ref()
                    .filter(|resolver| resolver.can_render(&language))
                    .map(|_| Part::Plugin)
            }
        }
    }
}

impl Lines for Document {
    fn line_count(&self) -> usize {
        self.lines.count()
    }

    fn block(&self, line: usize) -> &Block {
        &self.blocks.get(line).1
    }

    fn quote(&self, line: usize) -> u8 {
        self.blocks.get(line).0.quote
    }

    fn is_blank(&self, line: usize) -> bool {
        self.text[self.lines.range(line)]
            .trim_matches(|c: char| c.is_whitespace() || c == '>')
            .is_empty()
    }

    fn drawn(&self, line: usize, lang: Option<Lang>) -> Option<Part> {
        Document::drawn(self, line, lang)
    }

    fn has_resolver(&self) -> bool {
        self.resolver.is_some()
    }
}

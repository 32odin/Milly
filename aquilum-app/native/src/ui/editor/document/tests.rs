use masonry::core::StyleSet;
use masonry::parley::{FontContext, LayoutContext};

use super::super::markdown::{self, Block, Fonts, Frame};
use super::super::resolve::Unresolved;
use super::{Document, text};

pub(super) fn markdown(text: &str) -> Document {
    let mut doc = Document::new(text);
    doc.set_markdown(Some(Fonts::new(16.0, true, true)));
    doc
}

pub(super) fn laid(mut doc: Document) -> Document {
    doc.keep = (0.0, 10_000.0);
    doc.layout(&mut FontContext::default(), &mut LayoutContext::new(), &StyleSet::new(16.0), Some(600.0), None, None);
    doc
}

pub(super) fn blocks(doc: &Document) -> Vec<(Frame, Block)> {
    doc.paragraphs().map(|p| (*p.frame, p.block.clone())).collect()
}

#[test]
fn a_link_under_the_pointer_reports_its_target_and_rect() {
    let doc = laid(markdown("до [[b|Б]] после"));
    let link = doc
        .paragraph(0)
        .decor()
        .links
        .first()
        .cloned()
        .expect("ссылка");
    let layout = doc.paragraph(0).laid().expect("свёрстан");
    let rect = markdown::range_rects(layout, link.label.start, link.label.end)
        .first()
        .expect("прямоугольник ссылки")
        .0
        + doc.origin(0);

    let (spot, found) = doc.link_hover_at(rect.center()).expect("ссылка под курсором");

    assert_eq!(found.target, "b");
    assert!(spot.width() > 0.0);
}

const TYPED: &str = "![610](https://via.placeholder.com/300x120?text=Title \"Подсказка\")
https://example.com/auto — голая автоссылка, www.example.com и <mail@example.com>
[Ссылка `код`](https://example.com 'title') и [[Заметка#Раздел|текст]] и ![[image.png|300x200]]
**жирный *курсив* `код`** ~~зачёркнутый~~ ==выделение== **** `` `` ** ** _ _
# Заголовок с закрывающими #
> [!note]+ Выноска с **текстом**
- [x] задача #тег/вложенный и ^block-id
\t1. [ ] вложенная задача
---
$E = mc^2$ и $$x$$ и %% комментарий %%";

#[test]
fn blank_lines_collapse_until_double_line_break_is_enabled() {
    let mut doc = laid(markdown("a\n\n\nb"));
    let line = doc.line_height();
    assert!((doc.top(2) - doc.top(1)).abs() < 1e-6, "blank lines take no height by default");
    assert!((doc.top(2) - doc.top(0)).abs() < line * 1.25, "the next text line follows immediately");
    doc.set_flavors(true, true, true);
    let doc = laid(doc);
    assert!((doc.top(1) - doc.top(0) - line).abs() < line * 0.3, "blank line keeps its height");
    assert!(doc.top(2) - doc.top(1) > line * 0.5, "every blank line adds spacing");
    assert!(doc.top(3) - doc.top(2) > line * 0.5);
}

#[test]
fn headings_and_list_items_get_comfortable_vertical_rhythm() {
    use crate::ui::tokens::size;
    let doc = laid(markdown("# Title\n\nText\n\n## Sub\n\n### Small\n\n- one\n- two"));
    let pad = |line: usize| doc.paragraph(line).decor().pad;
    assert_eq!(doc.paragraph(0).block, &Block::Heading { level: 1, marker: 2 });
    assert_eq!(pad(0), (0.0, size::EDITOR_HEADING_1_SPACE_BOTTOM), "H1 has no top margin at the document start");
    assert_eq!(doc.paragraph(4).block, &Block::Heading { level: 2, marker: 3 });
    assert_eq!(pad(4), (size::EDITOR_HEADING_2_SPACE_TOP, size::EDITOR_HEADING_2_SPACE_BOTTOM));
    assert_eq!(doc.paragraph(6).block, &Block::Heading { level: 3, marker: 4 });
    assert_eq!(pad(6), (size::EDITOR_HEADING_3_SPACE_TOP, size::EDITOR_HEADING_3_SPACE_BOTTOM));
    assert_eq!(pad(8), (size::EDITOR_LIST_ITEM_GAP, size::EDITOR_LIST_ITEM_GAP), "list items get a small gap");
    assert_eq!(pad(9), (size::EDITOR_LIST_ITEM_GAP, size::EDITOR_LIST_ITEM_GAP));
    let single = laid(markdown("# Only"));
    assert_eq!(single.paragraph(0).decor().pad, (0.0, 0.0), "a lone heading has no outer margins");
}

#[test]
fn the_caret_keeps_its_blank_line_visible_and_it_collapses_again() {
    let collapsed = laid(markdown("a\n\nb"));
    let collapsed_gap = collapsed.top(2) - collapsed.top(0);
    let line = collapsed.line_height();
    let mut doc = markdown("a\n\nb");
    let at_blank = 2..2;
    doc.keep = (0.0, 10_000.0);
    doc.layout(&mut FontContext::default(), &mut LayoutContext::new(), &StyleSet::new(16.0), Some(600.0), None, Some(at_blank));
    let expanded = doc.top(2) - doc.top(0);
    assert!(expanded > collapsed_gap + line * 0.8, "the blank line under the caret takes height: {expanded} vs {collapsed_gap}");
    let away = 0..0;
    doc.layout(&mut FontContext::default(), &mut LayoutContext::new(), &StyleSet::new(16.0), Some(600.0), None, Some(away));
    assert!((doc.top(2) - doc.top(0) - collapsed_gap).abs() < 0.5, "off the caret the blank line collapses again: {} vs {collapsed_gap}", doc.top(2) - doc.top(0));
}

#[test]
fn typing_markdown_never_breaks_layout() {
    let mut fcx = FontContext::default();
    let mut lcx = LayoutContext::new();
    let styles = StyleSet::new(16.0);
    let fonts = Fonts { ch: 8.0, ..Fonts::new(16.0, true, true) };
    let unresolved = Unresolved::new();
    let context = markdown::Context { fonts: &fonts, unresolved: &unresolved, resolver: None, figures: None, inside: false, gutter: 0, print: false };
    for line in TYPED.lines() {
        for end in line.char_indices().map(|(i, _)| i).chain([line.len()]) {
            let text = &line[..end];
            let (frame, block) = markdown::classify(std::iter::once(text)).remove(0);
            for caret in [None, Some(end..end)] {
                let _ = text::build(&mut fcx, &mut lcx, &styles, text, Some(end..end), Some(400.0), Some((&context, &frame, &block, caret)));
            }
        }
    }
}

#[test]
fn blank_line_turns_indented_text_into_code_and_back() {
    let mut text = "абзац\n    отступ\n    ещё\nконец".to_owned();
    let mut doc = markdown(&text);
    for (from, to) in [("абзац\n", "абзац\n\n"), ("абзац\n\n", "абзац\n"), ("    ещё", "\n    ещё")] {
        let at = text.find(from).unwrap();
        doc.replace(at..at + from.len(), to);
        text.replace_range(at..at + from.len(), to);
        assert_eq!(blocks(&doc), markdown::classify(text.split('\n')), "после правки «{from:?}» → «{to:?}»");
    }
}

#[test]
fn partial_classification_matches_a_full_pass() {
    let base = "# Заголовок\n\nтекст\n\n- пункт\n\n\t- вложенный\n\t  продолжение\n\n> цитата\n> [!note] выноска\n\n| а | б |\n| --- | --- |\n| 1 | 2 |\n\n```rust\nlet x = 1;\n```\n\nконец";
    let edits: [(&str, &str); 15] = [
        ("\n```rust", "| 5 | 6 |\n```rust"),
        ("| --- | --- |", "текст2"),
        ("текст2", "| --- | --- |"),
        ("текст", "```\nоткрыли"),
        ("открыли", "открыли\n```"),
        ("| 1 | 2 |", "| 1 | 2 |\n| 3 | 4 |"),
        ("\n| --- | --- |", ""),
        ("| а | б |", "| а | б |\n| --- | --- |"),
        ("- пункт", "1. пункт"),
        ("\n\n\t- вложенный", "\n\t- вложенный"),
        ("> цитата", "цитата"),
        ("```rust", "~~~rust"),
        ("~~~rust", "```rust"),
        ("let x = 1;\n```", "let x = 1;"),
        ("конец", "конец\n```"),
    ];
    let mut text = base.to_owned();
    let mut doc = markdown(&text);
    for (from, to) in edits {
        let at = text.find(from).unwrap_or_else(|| panic!("нет «{from}» в тексте"));
        doc.replace(at..at + from.len(), to);
        text.replace_range(at..at + from.len(), to);
        assert_eq!(doc.whole(), text);
        assert_eq!(blocks(&doc), markdown::classify(text.split('\n')), "после правки «{from}» → «{to}»");
    }
}

#[test]
fn frontmatter_lines_are_metadata_and_follow_the_block_boundary() {
    let mut doc = markdown("---\ntitle: **не жирный**\n# не заголовок\n- не пункт\n---\n# Заголовок\n- пункт");
    let leaves = |doc: &Document| -> Vec<Block> { doc.paragraphs().map(|p| p.block.clone()).collect() };
    let kinds = leaves(&doc);
    let framed = |kinds: &[Block]| kinds[0] == Block::Rule && kinds[4] == Block::Rule && kinds[1..4].iter().all(|b| *b == Block::Meta);
    assert!(framed(&kinds), "{kinds:?}");
    assert!(matches!(kinds[5], Block::Heading { .. }));
    assert!(matches!(kinds[6], Block::Item(_)));
    doc.replace(0..0, "x");
    assert!(leaves(&doc).iter().all(|b| *b != Block::Meta), "без открывающей черты блока метаданных нет");
    doc.replace(0..1, "");
    assert!(framed(&leaves(&doc)));
    let closing = doc.whole().rfind("\n---").unwrap();
    doc.replace(closing + 1..closing + 4, "--");
    assert!(leaves(&doc).iter().all(|b| *b != Block::Meta), "без закрывающей черты блока метаданных нет");
}

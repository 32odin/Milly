use super::*;
use crate::highlight::Lang;

fn blocks(text: &str) -> Vec<Block> {
    classify(text.split('\n')).into_iter().map(|(_, block)| block).collect()
}

fn frames(text: &str) -> Vec<Frame> {
    classify(text.split('\n')).into_iter().map(|(frame, _)| frame).collect()
}

#[test]
fn classifies_lines() {
    let text = "# Заголовок\n- пункт\n\t- вложенный\n\t\t\t- глубже\n1. раз\n> цитата\n---\n```rust\nlet x;\n```\nтекст";
    let b = blocks(text);
    assert_eq!(b[0], Block::Heading { level: 1, marker: 2 });
    assert!(matches!(b[1], Block::Item(i) if i.level() == 0 && !i.ordered));
    assert!(matches!(b[2], Block::Item(i) if i.level() == 1 && i.indent() == 1));
    assert!(matches!(b[3], Block::Item(i) if i.level() == 3 && i.indent() == 3));
    assert!(matches!(b[4], Block::Item(i) if i.ordered && i.marker() == (0..3)));
    assert_eq!((&b[5], frames(text)[5].quote, frames(text)[5].lead), (&Block::Text, 1, 2));
    assert_eq!(b[6], Block::Rule);
    assert!(matches!(b[7], Block::Code { first: true, fence: true, lang: Some(_), .. }));
    assert!(matches!(b[8], Block::Code { first: false, last: false, fence: false, .. }));
    assert!(matches!(b[9], Block::Code { last: true, fence: true, .. }));
    assert_eq!(b[10], Block::Text);
}

#[test]
fn indented_code_outside_lists() {
    let b = blocks("Блок:\n\n    function x() {\n\t    return 1;\n    }\n\nтекст\n    продолжение абзаца\n\n    - пункт с отступом\n- пункт\n\n    дальше в пункте");
    assert!(matches!(b[2], Block::Code { first: true, last: false, fence: false, lang: None, .. }));
    assert!(matches!(b[3], Block::Code { first: false, last: false, .. }));
    assert!(matches!(b[4], Block::Code { first: false, last: true, .. }));
    assert_eq!(b[7], Block::Text, "отступ внутри абзаца стал кодом");
    assert!(!matches!(b[9], Block::Code { .. }), "пункт списка с отступом стал кодом");
    assert!(!matches!(b[12], Block::Code { .. }), "продолжение пункта стало кодом");
}

#[test]
fn nested_quote_markers_are_one_prefix() {
    let text = "> > Второй уровень\n> > > Третий\n>> плотно\n> ### Заголовок в цитате #";
    let quotes: Vec<_> = frames(text).iter().map(|f| (f.quote, f.lead)).collect();
    assert_eq!(quotes, [(2, 4), (3, 6), (2, 3), (1, 2)]);
    assert_eq!(blocks(text)[3], Block::Heading { level: 3, marker: 4 });
    assert_eq!(heading("### Заголовок в цитате #"), Some(Block::Heading { level: 3, marker: 4 }));
}

#[test]
fn list_items_inside_quotes_keep_their_marker_and_box_after_the_quote_prefix() {
    let b = blocks("> - [x] задача\n> > 1. пункт\n> текст");
    let task = b[0].item().expect("пункт в цитате");
    assert_eq!((task.marker(), task.task()), (2..4, Some((4..7, true))));
    let ordered = b[1].item().expect("пункт во вложенной цитате");
    assert!(ordered.ordered && ordered.marker() == (4..7));
    assert_eq!(b[2].item(), None);
}

#[test]
fn quoted_list_continuations_and_nesting_keep_their_level() {
    let text = "> - parent\n>   continuation\n> \t- child";
    let blocks = blocks(text);
    let frames = frames(text);
    assert!(frames[1].list.is_some(), "a continuation belongs to the quoted item");
    assert_eq!(frames[1].lead, 4, "the continuation indent is hidden");
    assert!(matches!(blocks[1], Block::Text));
    assert!(frames[2].list.is_some());
    assert_eq!(blocks[2].item().unwrap().level(), 1, "the child stays nested under the parent");
}

#[test]
fn a_fence_inside_a_quote_is_code_until_the_quote_ends() {
    let text = "> ```js\n> > не цитата\n>\nтекст\n> ```\n> код";
    let b = blocks(text);
    assert!(matches!(b[0], Block::Code { first: true, fence: true, lang: Some(_), .. }));
    assert!(matches!(b[1], Block::Code { fence: false, .. }));
    assert!(matches!(b[2], Block::Code { last: true, .. }));
    assert_eq!(frames(text)[..3].iter().map(|f| (f.quote, f.lead)).collect::<Vec<_>>(), [(1, 2), (1, 2), (1, 1)]);
    assert_eq!(b[3], Block::Text);
    assert!(matches!(b[4], Block::Code { first: true, .. }));
    assert!(matches!(b[5], Block::Code { last: true, fence: false, .. }));
}

#[test]
fn unclosed_fence_ends_at_document_end() {
    let b = blocks("```\nкод\nещё");
    assert!(matches!(b[2], Block::Code { first: false, last: true, fence: false, .. }));
}

#[test]
fn quote_callouts() {
    let b = blocks("> [!quote] текст\n> дальше\n\n> [!book] [[Книга]]");
    assert_eq!(b[0], Block::Callout { range: 2..11, kind: Callout::Quote });
    assert_eq!(b[1], Block::Text);
    assert!(matches!(b[3], Block::Callout { kind: Callout::Book, .. }));
}

#[test]
fn media_lines_follow_tauri_rules() {
    let b = blocks("![](a.png)
![[кадр.mp4|300]]
![[Заметка]]
![a](x.png) ![b](y.png)
![](<с пробелом.png>)
![[a[b].png]]
![](f(1).png)");
    assert_eq!(b[0], Block::Image);
    assert_eq!(b[1], Block::Image);
    assert_eq!(b[2], Block::Image, "вики-вставка заметки — отдельный блок-встраивание");
    assert_ne!(b[3], Block::Image, "две картинки в строке — не блок картинки");
    assert_eq!(b[4], Block::Image);
    assert_ne!(b[5], Block::Image);
    assert_ne!(b[6], Block::Image);
}

#[test]
fn setext_headings_and_their_underline() {
    let b = blocks("Заголовок\n=========\n\nВторой\n---\n\nтекст\n---\n- пункт\n---");
    assert_eq!(b[0], Block::Heading { level: 1, marker: 0 });
    assert_eq!(b[1], Block::Underline);
    assert_eq!(b[3], Block::Heading { level: 2, marker: 0 });
    assert_eq!(b[4], Block::Underline);
    assert_eq!(b[6], Block::Heading { level: 2, marker: 0 });
    assert_eq!(b[7], Block::Underline);
    assert!(matches!(b[8], Block::Item(_)));
    assert_eq!(b[9], Block::Rule, "линия после пункта списка остаётся линией");
}

#[test]
fn definitions_follow_a_term() {
    let b = blocks("Термин\n: Первое\n: Второе\n\n: без термина");
    assert_eq!(b[0], Block::Text);
    assert_eq!(b[1], Block::Definition { marker: 2 });
    assert_eq!(b[2], Block::Definition { marker: 2 });
    assert_eq!(b[4], Block::Text);
}

#[test]
fn html_comments_are_muted_blocks_even_across_lines() {
    let b = blocks("до\n<!-- один -->\n<!--\nмного\n```\n$$\n-->\nпосле\n- [ ] пункт");
    assert_eq!(b[0], Block::Text);
    assert_eq!(b[1], Block::Comment);
    assert!(b[2..=6].iter().all(|b| *b == Block::Comment), "{b:?}");
    assert_eq!(b[7], Block::Text);
    assert!(matches!(b[8], Block::Item(_)));
}

#[test]
fn display_math_is_kept_as_source_between_dollar_lines() {
    let b = blocks("$$\n\\int_0^1 x\\,dx\n$$\nтекст");
    assert!(matches!(b[0], Block::Code { first: true, fence: true, lang: Some(Lang::Math), .. }));
    assert!(matches!(b[1], Block::Code { first: false, last: false, fence: false, .. }));
    assert!(matches!(b[2], Block::Code { last: true, fence: true, .. }));
    assert_eq!(b[3], Block::Text);
}

fn levels(text: &str) -> Vec<Option<usize>> {
    blocks(text).iter().map(|b| if let Block::Item(i) = b { Some(i.level()) } else { None }).collect()
}

fn owners(text: &str) -> Vec<Option<usize>> {
    frames(text).iter().map(|f| f.list.map(|nest| nest.level)).collect()
}

#[test]
fn nesting_follows_indent_columns_not_the_characters() {
    assert_eq!(levels("- a\n  - b\n    - c\n\t- d\n- e"), [Some(0), Some(1), Some(2), Some(2), Some(0)]);
    assert_eq!(levels("- a\n\t- b\n    - c\n\t\t\t- d\n        - e\n    - f"), [Some(0), Some(1), Some(1), Some(3), Some(2), Some(1)]);
    assert_eq!(levels("* a\n+ b\n- c\n1. d\n2) e"), [Some(0); 5]);
    assert_eq!(levels("\t\t\t- сирота\n- пункт"), [None, Some(0)]);
}

#[test]
fn list_content_stays_in_its_item() {
    let text = "1. Пункт\n\n   Абзац\n\n   ```bash\n   echo\n   ```\n   после кода\n2. Второй";
    let (b, f) = (blocks(text), frames(text));
    assert_eq!((&b[2], f[2].list, f[2].lead), (&Block::Text, Some(Nest { level: 0, width: 3 }), 3));
    assert!(matches!(b[4], Block::Code { first: true, fence: true, lang: Some(_), .. }));
    assert_eq!((f[4].list, f[4].lead), (Some(Nest { level: 0, width: 3 }), 3));
    assert!(matches!(b[5], Block::Code { first: false, fence: false, .. }));
    assert!(matches!(b[6], Block::Code { last: true, fence: true, .. }));
    assert_eq!((&b[7], owners(text)[7]), (&Block::Text, Some(0)));
    assert!(matches!(b[8], Block::Item(i) if i.ordered && i.level() == 0));
}

#[test]
fn a_line_without_a_marker_or_an_indent_closes_the_list() {
    let text = "- пункт\nабзац\n- новый список\n\tвложенный текст пункта";
    let b = blocks(text);
    assert_eq!((&b[1], owners(text)[1]), (&Block::Text, None));
    assert!(matches!(b[2], Block::Item(i) if i.level() == 0));
    assert_eq!((&b[3], owners(text)[3]), (&Block::Text, Some(0)));
}

#[test]
fn every_tab_moves_an_item_one_level_deeper() {
    assert_eq!(levels("1. a\n\t\t1. b\n\t\t\t\t- c\n\t1. d\n2. e"), [Some(0), Some(2), Some(4), Some(1), Some(0)]);
    assert_eq!(levels("- a\n\t\t- b\n- c"), [Some(0), Some(2), Some(0)]);
}

#[test]
fn a_continuation_goes_to_the_item_it_is_indented_past() {
    let text = "- a\n  - b\n    текст b\n  текст a\n  - c";
    assert_eq!(owners(text)[2..4], [Some(1), Some(0)]);
    assert!(matches!(blocks(text)[4], Block::Item(i) if i.level() == 1));
}

#[test]
fn task_items_are_found() {
    let b = blocks("- [ ] дело\n- [x] сделано\n1. [ ] номер");
    assert!(matches!(b[0], Block::Item(i) if i.task() == Some((2..5, false)) && i.content() == 6));
    assert!(matches!(b[1], Block::Item(i) if matches!(i.task(), Some((_, true)))));
    assert!(matches!(b[2], Block::Item(i) if i.task().is_some()));
}

#[test]
fn list_callouts_and_continuations() {
    let text = "- $ деньги\n\t2) пункт\n\t   продолжение\n\t1) дальше";
    let b = blocks(text);
    assert!(matches!(b[0], Block::Item(i) if i.callout() == Some((2, 5))));
    assert_eq!((frames(text)[2].lead, frames(text)[2].list.map(|nest| nest.width)), (4, Some(3)));
    assert!(matches!(b[3], Block::Item(i) if i.ordered));
}

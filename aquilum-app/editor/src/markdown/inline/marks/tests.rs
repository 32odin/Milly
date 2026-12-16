use milly_content::highlight::HighlightColor;

use super::{Kind, extra};

fn kinds(text: &str) -> Vec<(Kind, &str)> {
    extra(text, &[]).into_iter().map(|s| (s.kind, &text[s.inner])).collect()
}

fn colored(text: &str) -> Vec<(HighlightColor, &str)> {
    extra(text, &[])
        .into_iter()
        .filter(|span| span.kind == Kind::Highlight)
        .map(|span| (span.color, &text[span.inner]))
        .collect()
}

#[test]
fn highlight_needs_flanking_double_marks() {
    assert_eq!(kinds("==Выделенный текст== тут"), [(Kind::Highlight, "Выделенный текст")]);
    assert_eq!(kinds("a == b == c"), []);
    assert_eq!(kinds("==a == b=="), [(Kind::Highlight, "a == b")]);
    assert_eq!(kinds("===x==="), []);
    assert_eq!(kinds("==один== и ==два=="), [(Kind::Highlight, "один"), (Kind::Highlight, "два")]);
    assert_eq!(kinds("==не закрыто"), []);
}

#[test]
fn emoji_and_brace_prefixes_color_a_highlight_and_stay_out_of_the_text_range() {
    assert_eq!(colored("==🔴красный=="), [(HighlightColor::Red, "красный")]);
    assert_eq!(colored("==🟠оранжевый=="), [(HighlightColor::Orange, "оранжевый")]);
    assert_eq!(colored("==🟡желтый=="), [(HighlightColor::Yellow, "желтый")]);
    assert_eq!(colored("==🔵синий=="), [(HighlightColor::Blue, "синий")]);
    assert_eq!(colored("==🟢зелёный=="), [(HighlightColor::Green, "зелёный")]);
    assert_eq!(colored("==🟣фиолетовый=="), [(HighlightColor::Purple, "фиолетовый")]);
    assert_eq!(colored("=={default}текст=="), [(HighlightColor::Default, "текст")]);
    for (alias, color) in [
        ("red", HighlightColor::Red),
        ("orange", HighlightColor::Orange),
        ("yellow", HighlightColor::Yellow),
        ("blue", HighlightColor::Blue),
        ("green", HighlightColor::Green),
        ("purple", HighlightColor::Purple),
    ] {
        assert_eq!(colored(&format!("=={{{alias}}}text==")), [(color, "text")]);
    }
    assert_eq!(colored("=={красный}текст=="), [(HighlightColor::Red, "текст")]);
    assert_eq!(colored("=={жёлтый}текст=="), [(HighlightColor::Yellow, "текст")]);
    assert_eq!(colored("=={зелёный}текст=="), [(HighlightColor::Green, "текст")]);
    assert_eq!(colored("=={#12ab34}text=="), [(HighlightColor::Custom([0x12, 0xab, 0x34]), "text")]);
    assert_eq!(colored("==plain=="), [(HighlightColor::Default, "plain")]);
}

#[test]
fn unknown_or_empty_markers_fall_back_to_default_highlight() {
    assert_eq!(colored("=={unknown}text=="), [(HighlightColor::Default, "{unknown}text")]);
    assert_eq!(colored("=={red text=="), [(HighlightColor::Default, "{red text")]);
    assert_eq!(colored("=={red}=="), [(HighlightColor::Default, "{red}")]);
    assert_eq!(colored("=={red=="), [(HighlightColor::Default, "{red")]);
    assert_eq!(colored("==🔴=="), [(HighlightColor::Default, "🔴")]);
}

#[test]
fn markers_are_not_parsed_inside_code_math_links_or_other_literals() {
    let text = "`==🔴code==` $==🔴math==$ [==🔴label==](https://example.com) [[==🔴wiki==]]";
    let spans = super::super::inline(text);
    assert!(spans.iter().all(|span| span.kind != Kind::Highlight), "{spans:?}");
    let mixed = "`==🔴code==` ==🔴ok== [==🔴link==](https://example.com)";
    let spans = super::super::inline(mixed);
    let found: Vec<_> = spans.iter().filter(|span| span.kind == Kind::Highlight).collect();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].color, HighlightColor::Red);
    assert_eq!(&mixed[found[0].inner.clone()], "ok");
}

#[test]
fn a_comment_keeps_its_markers_in_the_inner_range() {
    assert_eq!(kinds("до %%скрыто%% после"), [(Kind::Comment, "%%скрыто%%")]);
    assert_eq!(kinds("100%% не пара"), []);
}

#[test]
fn footnote_references_and_block_ids_are_found() {
    assert_eq!(kinds("Текст[^1] и ещё[^note-2]."), [(Kind::Footnote, "[^1]"), (Kind::Footnote, "[^note-2]")]);
    assert_eq!(kinds("[^ нет] и [^] тоже нет"), []);
    assert_eq!(kinds("Абзац ^block-id"), [(Kind::BlockId, "^block-id")]);
    assert_eq!(kinds("^abc"), [(Kind::BlockId, "^abc")]);
    assert_eq!(kinds("E = mc^2 и дальше"), []);
    assert_eq!(kinds("x^2^"), [(Kind::Sup, "2")]);
}

#[test]
fn scripts_work_inside_a_word_and_never_swallow_spaces() {
    assert_eq!(kinds("H~2~O и E = mc^2^."), [(Kind::Sub, "2"), (Kind::Sup, "2")]);
    assert_eq!(kinds("a ~ b ~ c, cd ~/foo и ~/bar, 2^10 и x^"), []);
    assert_eq!(kinds("~~зачёркнуто~~"), []);
    assert_eq!(kinds("[^1][^2] и ^id"), [(Kind::Footnote, "[^1]"), (Kind::Footnote, "[^2]"), (Kind::BlockId, "^id")]);
    assert_eq!(kinds("x^(n+1)^"), [(Kind::Sup, "(n+1)")]);
}

#[test]
fn html_tags_and_backslash_escapes_become_spans() {
    let text = r"<kbd>Ctrl</kbd> + <mark>да</mark> и <u>под</u>, \*не курсив\*, \\ и C:\Users";
    let found: Vec<(Kind, &str)> = extra(text, &[]).into_iter().map(|s| (s.kind, &text[s.inner])).collect();
    assert!(found.contains(&(Kind::Code, "Ctrl")), "{found:?}");
    assert!(found.contains(&(Kind::Highlight, "да")), "{found:?}");
    assert!(found.contains(&(Kind::Underline, "под")), "{found:?}");
    assert_eq!(found.iter().filter(|(kind, _)| *kind == Kind::Escape).map(|(_, s)| *s).collect::<Vec<_>>(), ["*", "*", r"\"]);
    assert!(extra("<kbd></kbd> <b>без закрытия", &[]).is_empty());
}

#[test]
fn marks_inside_taken_ranges_are_dropped() {
    let text = "`==код==` и ==да==";
    let range = 0..text.find(" и").unwrap();
    let found = extra(text, std::slice::from_ref(&range));
    assert_eq!(found.len(), 1);
    assert_eq!(&text[found[0].inner.clone()], "да");
}

use std::ops::Range;
use std::sync::Arc;

use masonry::core::StyleSet;
use masonry::parley::{Affinity, Cursor, FontContext, LayoutContext};

use super::super::resolve::{Book, Fetch, Grid, Media, Request, Resolver};
use super::tests::{laid, markdown};
use super::{Document, Fold};

struct Files;

impl Resolver for Files {
    fn dataview(&self, _: &str) -> (Fetch<Grid>, u64) {
        (Fetch::Pending, 0)
    }
    fn media(&self, source: &str, _: bool) -> (Fetch<Media>, u64) {
        match source {
            "есть.png" => (Fetch::Pending, 0),
            _ => (Fetch::Missing(source.to_owned()), 0),
        }
    }
    fn book(&self, _: &str) -> (Fetch<Book>, u64) {
        (Fetch::Pending, 0)
    }
    fn request(&self, _: Request) {}
}

#[test]
fn missing_media_stays_visible_as_text() {
    let mut doc = markdown("![](есть.png)\n![](нет.png)\n![[тоже нет.png|300]]");
    doc.resolver = Some(Arc::new(Files));
    let doc = laid(doc);
    let embedded: Vec<bool> = doc.paragraphs().map(|p| p.embed.is_some()).collect();
    assert_eq!(embedded, [true, false, false], "ненайденная картинка спряталась вместо того, чтобы показать строку");
    let shown: Vec<(f64, Fold)> = doc.paragraphs().enumerate().map(|(i, p)| (doc.bottom(i) - doc.top(i), p.fold)).collect();
    assert!(shown[1..].iter().all(|(h, f)| *h > 0.0 && *f == Fold::None), "{shown:?}");
}

struct Pages;

impl Resolver for Pages {
    fn dataview(&self, _: &str) -> (Fetch<Grid>, u64) {
        (Fetch::Pending, 0)
    }
    fn media(&self, source: &str, _: bool) -> (Fetch<Media>, u64) {
        if matches!(source, "Заметка" | "Список") {
            (Fetch::Pending, 0)
        } else {
            (Fetch::Missing(source.to_owned()), 0)
        }
    }
    fn book(&self, _: &str) -> (Fetch<Book>, u64) {
        (Fetch::Pending, 0)
    }
    fn request(&self, _: Request) {}
    fn page(&self, target: &str) -> Option<super::super::resolve::Page> {
        match target {
            "Заметка" => Some(super::super::resolve::Page { title: "Заметка".into(), excerpt: "первая строка".into() }),
            "Список" => Some(super::super::resolve::Page {
                title: "Список".into(),
                excerpt: "# Навигация\n- [[Цель|цель]]\n- [План](План.md)\n- [ ] задача".into(),
            }),
            _ => None,
        }
    }
    fn page_stamp(&self) -> u64 {
        7
    }
}

#[test]
fn a_wiki_page_embed_renders_a_clickable_page_card() {
    let mut doc = markdown("![[Заметка]]\n\n![[Нет такой]]");
    doc.resolver = Some(Arc::new(Pages));
    let doc = laid(doc);
    assert!(doc.paragraph(0).embed.is_some(), "page embed did not render a card");
    let Some(super::super::embed::View::Drawing(drawing)) = doc.paragraph(0).embed.map(|embed| &embed.view) else {
        panic!("page embed is not a drawing");
    };
    assert!(drawing.height > 0.0);
    assert!(
        drawing.hits.iter().any(|(_, action, _)| matches!(action, crate::ui::editor::embed::Action::Link { target } if target == "Заметка")),
        "page card title is not clickable"
    );
    assert!(doc.paragraph(2).embed.is_none(), "a missing page stays as source text");
}

#[test]
fn a_page_embed_renders_lists_and_makes_inner_links_clickable() {
    use super::super::embed::Action;
    let mut doc = markdown("![[Список]]");
    doc.resolver = Some(Arc::new(Pages));
    let doc = laid(doc);
    let Some(super::super::embed::View::Drawing(drawing)) = doc.paragraph(0).embed.map(|embed| &embed.view) else {
        panic!("page embed is not a drawing");
    };
    assert!(drawing.height > 40.0, "the rendered list adds height below the title: {}", drawing.height);
    for target in ["Список", "Цель", "План.md"] {
        assert!(
            drawing.hits.iter().any(|(_, action, _)| matches!(action, Action::Link { target: found } if found == target)),
            "embedded note link {target} is clickable",
        );
    }
}

#[test]
fn a_dataviewjs_block_stays_code_and_is_not_run_as_a_query() {
    let mut doc = markdown("```dataview\nLIST\n```\n```dataviewjs\nconst status = items.length ? \"OK\" : \"Empty\";\n```");
    doc.resolver = Some(Arc::new(Files));
    let doc = laid(doc);
    let folds: Vec<Fold> = doc.paragraphs().map(|p| p.fold).collect();
    assert_eq!(folds[..3], [Fold::Head, Fold::Member, Fold::Member], "запрос dataview не собрался в карточку");
    assert!(folds[3..].iter().all(|fold| *fold == Fold::None), "код dataviewjs ушёл в разбор запросов: {folds:?}");
}

#[test]
fn the_first_table_row_is_marked_as_the_header() {
    let doc = laid(markdown("| Заголовок |\n| --- |\n| текст |"));
    let (_, view) = doc.table_at(0).expect("таблица свёрстана");
    assert!(view.labels);
    assert!(view.cell(0, 0).unwrap().doc.header, "row 0 is the header");
    assert!(!view.cell(1, 0).unwrap().doc.header, "body rows stay regular");
}

#[test]
fn table_labels_can_be_turned_off_in_the_document() {
    let mut doc = markdown("| a | b |\n| --- | --- |\n| 1 | 2 |");
    let (mut fcx, mut lcx, styles) = (FontContext::default(), LayoutContext::new(), StyleSet::new(16.0));
    doc.layout(&mut fcx, &mut lcx, &styles, Some(600.0), None, None);
    let labels = doc.table_at(0).expect("table").1;
    let labelled = labels.height;
    assert!(labels.labels && labels.corner > 0.0);
    doc.set_table_coordinates(false);
    doc.layout(&mut fcx, &mut lcx, &styles, Some(600.0), None, None);
    let hidden = doc.table_at(0).expect("table").1;
    assert!(!hidden.labels && hidden.corner == 0.0 && hidden.height < labelled, "coordinates toggle relayouts the embed");
}

#[test]
fn table_cells_use_editor_markdown() {
    let doc = laid(markdown("| **жирный** | [[Заметка\\|алиас]] |\n| --- | --- |\n| `код` | #тег и [сайт](https://e.com) |"));
    let (_, view) = doc.table_at(0).expect("таблица свёрстана");
    let cell = |r, c| view.cell(r, c).expect("ячейка");
    let decor = |r, c| cell(r, c).doc.paragraph(0).decor();
    let link = &decor(0, 1).links[0];
    assert_eq!((link.target.as_str(), link.wiki, &view.model.value(0, 1)[link.label.clone()]), ("Заметка", true, "алиас"));
    assert_eq!(decor(1, 0).codes.len(), 1, "код в ячейке не оформлен");
    assert_eq!(decor(1, 1).tags.len(), 1, "тег в ячейке не оформлен");
    assert_eq!(decor(1, 1).links[0].target, "https://e.com");
    let layout = cell(0, 1).doc.paragraph(0).layout();
    let b = Cursor::from_byte_index(layout, link.label.start + 2, Affinity::Downstream).geometry(layout, 0.0);
    let point = masonry::kurbo::Point::new(b.x0 + 1.0, (b.y0 + b.y1) / 2.0) + cell(0, 1).doc.origin(0);
    assert_eq!(cell(0, 1).doc.link_at(point).map(|l| l.target.as_str()), Some("Заметка"), "щелчок по псевдониму не находит ссылку");
}

#[test]
fn clicks_in_a_table_cell_place_caret_word_and_cell() {
    let doc = laid(markdown("| слово другое третье |\n| --- |\n| x |"));
    let (_, view) = doc.table_at(0).unwrap();
    let cell = view.cell(0, 0).unwrap();
    let at = |byte: usize| {
        let layout = cell.doc.paragraph(0).layout();
        let b = Cursor::from_byte_index(layout, byte, Affinity::Downstream).geometry(layout, 0.0);
        view.cell_origin(cell, 0.0) + cell.doc.origin(0) + masonry::kurbo::Vec2::new(b.x0 + 2.0, (b.y0 + b.y1) / 2.0)
    };
    let word = "слово ".len();
    let mut session = crate::ui::editor::table::Session::new(0);
    for count in 1..=3 {
        let _ = session.press(view, at(word + 2), false, count, crate::ui::keymap::gesture::GRIP);
        let (anchor, caret) = session.entry.map(|(a, b)| (a.min(b), a.max(b))).unwrap();
        let expected = match count {
            1 => word + 2..word + 2,
            2 => word..word + "другое".len(),
            _ => 0.."слово другое третье".len(),
        };
        assert_eq!(anchor..caret, expected, "щелчков: {count}");
    }
}

struct Shelf;

impl Resolver for Shelf {
    fn dataview(&self, _: &str) -> (Fetch<Grid>, u64) {
        (Fetch::Pending, 0)
    }
    fn media(&self, _: &str, _: bool) -> (Fetch<Media>, u64) {
        (Fetch::Pending, 0)
    }
    fn book(&self, target: &str) -> (Fetch<Book>, u64) {
        (Fetch::Ready(Book { title: target.to_owned(), linked: true, author: "Автор".into(), cover: None, pages: None, file: None, page: None }), 0)
    }
    fn request(&self, _: Request) {}
}

#[test]
fn a_book_group_opens_whole_wherever_layout_starts() {
    const BOOKS: usize = 60;
    let text: String = (0..BOOKS).map(|i| format!("> [!book] [[Книга {i}]]
")).collect::<String>() + "после";
    let mut doc = markdown(&text);
    doc.resolver = Some(Arc::new(Shelf));
    doc.keep = (0.0, 100_000.0);
    let (mut fcx, mut lcx, styles) = (FontContext::default(), LayoutContext::new(), StyleSet::new(16.0));
    let mut folds = |doc: &mut Document, selection: Option<Range<usize>>| {
        doc.layout(&mut fcx, &mut lcx, &styles, Some(600.0), None, selection);
        (0..BOOKS).map(|i| doc.paragraph(i).fold).collect::<Vec<_>>()
    };
    let closed = folds(&mut doc, None);
    assert!(closed[0] == Fold::Head && closed[1..].iter().all(|f| *f == Fold::Member), "группа книг не собралась в одну карточку: {closed:?}");
    let first = Some(0..0);
    let open = |folds: &[Fold]| folds.iter().all(|f| *f == Fold::None);
    assert!(open(&folds(&mut doc, first.clone())), "каретка в первой книге раскрыла не всю группу");
    let middle = doc.paragraph(40).start;
    doc.keep = (doc.top(40), doc.top(45));
    folds(&mut doc, first.clone());
    doc.invalidate(middle);
    assert!(open(&folds(&mut doc, first.clone())), "раскладка с середины открытой группы снова свернула её хвост в карточку");
    doc.invalidate(middle);
    assert_eq!(folds(&mut doc, None), closed, "уход каретки, замеченный с середины группы, не свернул её целиком");
}

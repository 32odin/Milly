use std::rc::Rc;

use masonry::kurbo::{Rect, Shape};
use masonry::parley::Layout;

use super::super::drawing::Item;
use super::super::tone::Paint;
use super::super::panel::PAD;
use super::{laid, laid_with, mermaid};
use crate::ui::editor::embed::Drawing;

const NOTE: &str = include_str!("../../../../../testdata/markdown-test.md");

fn blocks() -> Vec<String> {
    let mut out = Vec::new();
    let mut body: Option<String> = None;
    for line in NOTE.lines() {
        match (body.as_mut(), line.trim()) {
            (None, "```mermaid") => body = Some(String::new()),
            (Some(_), "```") => out.extend(body.take()),
            (Some(text), _) => {
                text.push_str(line);
                text.push('\n');
            }
            _ => {}
        }
    }
    out
}

fn draw(source: &str, available: f64) -> Option<Drawing> {
    mermaid(source, available, false, &mut |_| Layout::default())
}

fn next_draw(source: &str, available: f64) -> Option<Drawing> {
    super::engine::render(super::engine::Engine::Next, source, available, false, &mut |_| Layout::default())
}

fn chain() -> String {
    blocks().into_iter().find(|b| b.starts_with("flowchart LR")).expect("в заметке есть широкая цепочка")
}

#[test]
fn every_example_in_the_spec_note_is_drawn_or_left_as_code() {
    let blocks = blocks();
    assert!(blocks.len() >= 15, "{}", blocks.len());
    for body in &blocks {
        let head = body.lines().next().unwrap_or_default();
        let kept_as_code = head.starts_with("this is not") || body.trim().lines().count() < 2;
        match draw(body, 700.0) {
            Some(drawing) => {
                assert!(!kept_as_code, "{head}: этот тип пока показывается кодом");
                assert!(drawing.height > PAD * 2.0, "{head}: {}", drawing.height);
                assert!(drawing.items.iter().any(|i| matches!(i, Item::Text(..))), "{head}: без подписей");
                assert!(drawing.items.iter().any(|i| matches!(i, Item::Path(..))), "{head}: без фигур");
            }
            None => assert!(kept_as_code, "{head}: не нарисовано"),
        }
    }
}

#[test]
fn colors_come_from_the_theme_at_paint_time() {
    for body in blocks() {
        let Some(drawing) = draw(&body, 700.0) else { continue };
        assert!(drawing.items.iter().all(|i| !matches!(i, Item::Path(_, Paint::Fixed(_), _))), "{body}");
    }
}

#[test]
fn a_wide_diagram_shrinks_on_desktop_and_stacks_on_a_phone() {
    let narrow = draw(&chain(), 600.0).unwrap();
    let natural = (narrow.width - PAD * 2.0) / 0.85 + PAD * 2.0;
    assert!(natural > 1000.0, "{natural}");
    assert_eq!(draw(&chain(), natural + 50.0).unwrap().max_scroll(), 0.0, "помещается без ужатия");
    assert_eq!(draw(&chain(), natural * 0.9).unwrap().max_scroll(), 0.0, "ужимается до колонки");
    let phone = draw(&chain(), 360.0).unwrap();
    assert_eq!(phone.max_scroll(), 0.0, "на телефоне диаграмма складывается вертикально без боковой прокрутки");
    assert!(phone.height > draw(&chain(), natural + 50.0).unwrap().height, "вертикальная структура выше горизонтальной");
}

#[test]
fn a_small_diagram_stays_centered_and_unscaled() {
    let body = blocks().into_iter().find(|b| b.contains("Очень длинная подпись")).unwrap();
    let wide = draw(&body, 2000.0).unwrap();
    let left = wide.items.iter().filter_map(|i| if let Item::Path(path, ..) = i { Some(path.bounding_box().x0) } else { None }).fold(f64::MAX, f64::min);
    assert!(left > 600.0, "диаграмма по центру колонки: {left}");
    assert_eq!(wide.max_scroll(), 0.0);
}

#[test]
fn formulas_in_labels_are_drawn_as_math() {
    let drawing = draw("flowchart LR\n    A[\"$$\\frac{1}{2}$$\"] -->|\"$$x^2$$\"| B[Площадь $$\\pi r^2$$]", 700.0).unwrap();
    let glyphs = drawing.items.iter().filter(|i| matches!(i, Item::Glyphs(..))).count();
    assert!(glyphs >= 3, "формулы в узлах и на стрелке нарисованы модулем формул: {glyphs}");
    assert!(drawing.items.iter().all(|i| !matches!(i, Item::Text(_, _, t) if t.contains("$$"))), "исходник формулы не выводится текстом");
}

#[test]
fn layouts_are_cached_by_source_text() {
    let body = chain();
    let first = laid(&body).unwrap();
    assert!(Rc::ptr_eq(&first, &laid(&body).unwrap()), "раскладка не пересчитывается при смене ширины");
    assert!(laid("this is not valid mermaid syntax").is_none());
    let vertical = laid_with(&body, true).unwrap();
    assert_eq!(vertical.graph.direction, mermaid_rs_renderer::Direction::TopDown, "узкий экран перестраивает LR в TD");
    assert!(!Rc::ptr_eq(&first, &vertical));
}

#[test]
fn label_plates_keep_their_lines_whatever_the_letter_case() {
    let mut wraps = Vec::new();
    let source = "flowchart TD\n    A -->|да| B\n    A -->|ДА| C\n    A -->|Подпись ПРОПИСНЫМИ| D";
    mermaid(source, 700.0, false, &mut |spec| {
        if !["A", "B", "C", "D"].contains(&spec.text) {
            wraps.push(spec.wrap);
        }
        Layout::default()
    })
    .unwrap();
    assert!(wraps.len() >= 3 && wraps.iter().all(Option::is_none), "строки плашки не переносятся по оценке ширины, высота одна при любом регистре: {wraps:?}");
}

#[test]
fn slash_command_templates_parse_into_their_diagrams_and_draw() {
    use mermaid_rs_renderer::DiagramKind;
    let bodies: Vec<String> = crate::ui::editor::slash::ALL.iter().filter_map(|slash| slash.text().0.strip_prefix("```mermaid\n")?.strip_suffix("\n```").map(str::to_owned)).collect();
    assert_eq!(bodies.len(), 4, "{bodies:?}");
    for body in &bodies {
        let graph = &laid(body).unwrap_or_else(|| panic!("не разобрана: {body}")).graph;
        let parts = match graph.kind {
            DiagramKind::Flowchart => graph.nodes.len().min(graph.edges.len() * 2),
            DiagramKind::Sequence => graph.sequence_participants.len(),
            DiagramKind::Gantt => graph.gantt_tasks.len() * 2,
            DiagramKind::Mindmap => graph.mindmap.nodes.len(),
            kind => panic!("неожиданный вид {kind:?}: {body}"),
        };
        assert!(parts >= 2, "{:?} разобрана не полностью: {body}", graph.kind);
        assert!(draw(body, 600.0).is_some(), "не нарисована: {body}");
    }
}

fn parsed_edges(source: &str) -> Vec<(String, String, Option<String>)> {
    let laid = laid(source).unwrap_or_else(|| panic!("not parsed: {source}"));
    laid.graph.edges.iter().map(|e| (e.from.clone(), e.to.clone(), e.label.clone())).collect()
}

fn parsed_nodes(source: &str) -> Vec<(String, String)> {
    let laid = laid(source).unwrap_or_else(|| panic!("not parsed: {source}"));
    laid.graph.nodes.iter().map(|(id, n)| (id.clone(), n.label.clone())).collect()
}

#[test]
fn chained_labelled_edges_keep_every_node_and_label() {
    let source = "flowchart LR\n    A[Сбор] -->|сырые данные| B[Очистка] -->|таблица| C[Анализ] -->|выводы| D[Отчёт]\n    B -->|ошибки| E[Журнал]";
    assert_eq!(
        parsed_nodes(source),
        vec![
            ("A".into(), "Сбор".into()),
            ("B".into(), "Очистка".into()),
            ("C".into(), "Анализ".into()),
            ("D".into(), "Отчёт".into()),
            ("E".into(), "Журнал".into()),
        ]
    );
    assert_eq!(
        parsed_edges(source),
        vec![
            ("A".into(), "B".into(), Some("сырые данные".into())),
            ("B".into(), "C".into(), Some("таблица".into())),
            ("C".into(), "D".into(), Some("выводы".into())),
            ("B".into(), "E".into(), Some("ошибки".into())),
        ]
    );
}

#[test]
fn chains_support_all_flowchart_link_kinds_and_text_labels() {
    use mermaid_rs_renderer::EdgeStyle;
    let cases: [(&str, Vec<(&str, &str, Option<&str>)>); 7] = [
        (
            "flowchart TD\n    A -- one --> B -- two --> C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A -.->|one| B -.->|two| C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A -. one .-> B -. two .-> C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A ==>|one| B ==>|two| C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A == one ==> B == two ==> C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A <-->|one| B <-->|two| C",
            vec![("A", "B", Some("one")), ("B", "C", Some("two"))],
        ),
        (
            "flowchart TD\n    A -->|one| B -.-> C ==> D",
            vec![("A", "B", Some("one")), ("B", "C", None), ("C", "D", None)],
        ),
    ];
    for (source, expected) in cases {
        let edges: Vec<(String, String, Option<String>)> = parsed_edges(source);
        let expected: Vec<(String, String, Option<String>)> = expected.into_iter().map(|(a, b, l)| (a.into(), b.into(), l.map(str::to_owned))).collect();
        assert_eq!(edges, expected, "{source}");
    }
    let dotted = laid("flowchart TD\n    A -.->|one| B -.-> C").unwrap();
    assert!(dotted.graph.edges.iter().all(|e| e.style == EdgeStyle::Dotted));
    let thick = laid("flowchart TD\n    A ==>|one| B ==> C").unwrap();
    assert!(thick.graph.edges.iter().all(|e| e.style == EdgeStyle::Thick));
}

#[test]
fn chained_nodes_keep_quoted_labels_groups_classes_and_subgraphs() {
    let quoted = "flowchart TD\n    A[\"x --> y\"] -->|\"one | two\"| B[\"a | b\"] --> C";
    assert_eq!(
        parsed_nodes(quoted),
        vec![
            ("A".into(), "x --> y".into()),
            ("B".into(), "a | b".into()),
            ("C".into(), "C".into()),
        ]
    );
    assert_eq!(
        parsed_edges(quoted),
        vec![
            ("A".into(), "B".into(), Some("\"one | two\"".into())),
            ("B".into(), "C".into(), None),
        ]
    );
    let grouped = parsed_edges("flowchart TD\n    A & B -->|one| C & D --> E");
    assert_eq!(
        grouped,
        vec![
            ("A".into(), "C".into(), Some("one".into())),
            ("A".into(), "D".into(), Some("one".into())),
            ("B".into(), "C".into(), Some("one".into())),
            ("B".into(), "D".into(), Some("one".into())),
            ("C".into(), "E".into(), None),
            ("D".into(), "E".into(), None),
        ]
    );
    let subgraph = parsed_edges("flowchart TD\n    subgraph G [Группа]\n    A -->|one| B:::hot --> C\n    end");
    assert_eq!(
        subgraph,
        vec![
            ("A".into(), "B".into(), Some("one".into())),
            ("B".into(), "C".into(), None),
        ]
    );
    let s = laid("flowchart TD\n    subgraph G [Группа]\n    A -->|one| B:::hot --> C\n    end").unwrap();
    assert_eq!(s.graph.subgraphs.len(), 1);
    assert_eq!(s.graph.subgraphs[0].label, "Группа");
}

#[test]
fn corpus_labels_never_contain_raw_link_syntax() {
    let cases = include_str!("../../../../../testdata/mermaid-cases.md");
    let figma = include_str!("../../../../../testdata/mermaid-figma.md");
    let mut checked = 0;
    for body in blocks().iter().map(String::as_str).chain(cases.split("```mermaid").skip(1).filter_map(|b| b.find("```").map(|e| b[..e].trim()))).chain(figma.split("```mermaid").skip(1).filter_map(|b| b.find("```").map(|e| b[..e].trim()))) {
        let Some(laid) = super::laid(body) else { continue };
        checked += 1;
        for (id, node) in &laid.graph.nodes {
            for token in ["-->", "-.->", "==>", ":::", "] -->"] {
                assert!(!node.label.contains(token), "{id} swallowed {token:?}: {}", node.label);
            }
        }
        for edge in &laid.graph.edges {
            for token in ["-->", "-.->", "==>", ":::"] {
                assert!(!edge.label.as_deref().unwrap_or_default().contains(token), "{} -> {} swallowed {token:?}: {:?}", edge.from, edge.to, edge.label);
            }
        }
    }
    assert!(checked > 40, "{checked}");
}

#[test]
fn diagram_fill_labels_use_light_fill_ink() {
    use crate::ui::editor::markdown::ON_FILL;

    let mut labels = Vec::new();
    let packet = "packet-beta\n    title TCP\n    0-15: \"Source Port\"\n    16-31: \"Destination Port\"";
    let drawing = mermaid(packet, 700.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .expect("packet diagram draws");
    assert!(drawing.height > 0.0);
    assert!(
        labels.iter().any(|(text, brush)| text == "Source Port" && *brush == ON_FILL),
        "packet field names use fill ink: {labels:?}"
    );
    assert!(
        labels.iter().any(|(text, brush)| text == "0–15" && *brush == ON_FILL),
        "packet ranges use fill ink: {labels:?}"
    );

    labels.clear();
    let treemap = "treemap-beta\n\"Root\"\n    \"Leaf\": 10";
    let drawing = mermaid(treemap, 700.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .expect("treemap draws");
    assert!(drawing.height > 0.0);
    assert!(
        labels.iter().any(|(text, brush)| text == "Leaf" && *brush == ON_FILL),
        "treemap leaf labels use fill ink: {labels:?}"
    );
    assert!(
        labels.iter().any(|(text, brush)| text == "10" && *brush == ON_FILL),
        "treemap values use fill ink: {labels:?}"
    );

    labels.clear();
    let class = "classDiagram\n    class Animal {\n        +String name\n    }";
    let drawing = mermaid(class, 700.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .expect("class diagram draws");
    assert!(drawing.height > 0.0);
    assert!(
        labels.iter().any(|(text, brush)| text == "Animal" && *brush == ON_FILL),
        "class headers use fill ink: {labels:?}"
    );

    labels.clear();
    let gantt = "gantt\n    dateFormat YYYY-MM-DD\n    Task :done, t1, 2024-01-01, 10d";
    let drawing = mermaid(gantt, 700.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .expect("gantt draws");
    assert!(drawing.height > 0.0);
    assert!(
        labels.iter().any(|(text, brush)| text.replace(' ', "") == "100%" && *brush == ON_FILL),
        "gantt bar percentages use fill ink: {labels:?}"
    );
}

#[test]
fn a_wide_diagram_scrolls_on_screen_but_fits_the_page_when_printed() {
    let source = chain();
    let screen = draw(&source, 700.0).expect("цепочка нарисована");
    assert!(screen.max_scroll() > 0.0, "на широком экране диаграмма не ужимается мельче MIN_SCALE и прокручивается");
    let paper = mermaid(&source, 300.0, true, &mut |_| Layout::default()).expect("цепочка нарисована");
    assert_eq!(paper.max_scroll(), 0.0, "в печати диаграмма шире страницы и обрезается справа");
}

fn text_rects(drawing: &Drawing) -> Vec<(Rect, String)> {
    drawing
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text(at, layout, text) => Some((Rect::from_origin_size(*at, (f64::from(layout.width()), f64::from(layout.height()))), text.clone())),
            _ => None,
        })
        .collect()
}

#[test]
fn titles_share_the_same_centering_top_margin_and_typography() {
    let sources = [
        ("quadrantChart\n title Shared\n x-axis Low --> High\n y-axis Low --> High\n quadrant-1 A\n P: [0.5, 0.5]", "Shared"),
        ("journey\n title Shared\n section Work\n Make tea: 5: Cat, Me", "Shared"),
        ("radar-beta\n title Shared\n axis a[\"A\"], b[\"B\"], c[\"C\"]\n curve x[\"X\"]{1,2,3}\n max 5", "Shared"),
        ("packet-beta\n title Shared\n 0-7: \"A\"", "Shared"),
        ("timeline\n title Shared\n 2026 : Start", "Shared"),
        ("pie title Shared\n \"A\" : 1\n \"B\" : 2", "Shared"),
        ("gantt\n title Shared\n dateFormat YYYY-MM-DD\n section S\n Task :a1, 2026-01-01, 2d", "Shared"),
        ("xychart-beta\n title Shared\n x-axis [a, b]\n y-axis 0 --> 10\n bar [1, 2]", "Shared"),
    ];
    let mut tops = Vec::new();
    for (source, title) in sources {
        let drawing = draw(source, 700.0).unwrap_or_else(|| panic!("not drawn: {source}"));
        let at = drawing
            .items
            .iter()
            .find_map(|item| match item {
                Item::Text(at, _, text) if text == title => Some(*at),
                _ => None,
            })
            .unwrap_or_else(|| panic!("missing title for {source}"));
        assert!((at.x - 350.0).abs() < 1.0, "{source}: title is not centered: {at:?}");
        tops.push((source, at.y));
    }
    let first = tops[0].1;
    for (source, y) in tops {
        assert!((y - first).abs() < 0.1, "{source}: title top margin drifted: {y} vs {first}");
    }
}

#[test]
fn quadrant_labels_stay_inside_the_chart_even_when_long() {
    let source = "quadrantChart\n title Bounds\n x-axis Очень длинная подпись слева --> Очень длинная подпись справа\n y-axis Низкая сложность --> Очень высокая сложность\n quadrant-1 Очень длинное название квадранта один\n quadrant-2 Длинное название два\n quadrant-3 Название три\n quadrant-4 Название четыре\n Очень длинная точка: [0.98, 0.98]\n Точка у левого края: [0.02, 0.5]";
    let drawing = draw(source, 700.0).unwrap();
    for (rect, text) in text_rects(&drawing) {
        assert!(rect.x0 >= -0.5 && rect.x1 <= 700.5, "quadrant text {text:?} overflows horizontally: {rect:?}");
        assert!(rect.y0 >= -0.5 && rect.y1 <= drawing.height + 0.5, "quadrant text {text:?} overflows vertically: {rect:?}");
    }
}

#[test]
fn journey_shows_actor_legend_sections_task_cards_and_axis() {
    let source = "journey\n title My working day\n section Go to work\n Make tea: 5: Cat, Me\n Go upstairs: 3: Me\n Do work: 1: Cat\n section Go home\n Go downstairs: 5: Me\n Sit down: 5: Cat, Me";
    let drawing = draw(source, 900.0).unwrap();
    let texts = text_rects(&drawing);
    for expected in ["My working day", "Cat", "Me", "Go to work", "Go home", "Make tea", "Sit down"] {
        assert!(texts.iter().any(|(_, text)| text == expected), "journey is missing {expected:?}: {texts:?}");
    }
    assert!(drawing.items.iter().filter(|item| matches!(item, Item::Path(..))).count() > 25, "journey draws cards, bands, faces and the axis");
}

#[test]
fn architecture_icons_are_vector_and_cloud_stays_outside_computer_group() {
    let lines = [
        "group computer[Компьютер]",
        "service app(server)[Редактор] in computer",
        "service data(database)[Данные] in computer",
        "service cloud(cloud)[Облако]",
    ];
    let (graph, scene) = super::architecture::scene(&lines).expect("architecture scene");
    for (_, node) in &graph.nodes {
        assert!(node.label.chars().all(|c| !matches!(c, '🗄' | '💾' | '☁' | '🌐' | '🖥')), "old emoji icon leaked into label: {}", node.label);
    }
    let frame = scene.frames[0].rect;
    let cloud = scene.nodes["cloud"].rect;
    let p = cloud.center();
    assert!(!(p.x > frame.x0 && p.x < frame.x1 && p.y > frame.y0 && p.y < frame.y1), "cloud visually falls inside computer group: {cloud:?} in {frame:?}");
    assert!(draw(&format!("architecture-beta\n{}", lines.join("\n")), 700.0).is_some());
}

#[test]
fn block_diagrams_support_labelled_groups_arrows_spaces_and_skip_styles() {
    let source = "block-beta\n    columns 4\n    block:group[\"Group label\"]:2\n        A[\"Alpha\"]\n        space:1\n    end\n    B<[\"Arrow\"]>(right)\n    A --> B\n    style A fill:#f9f\n    direction LR";
    let drawing = draw(source, 700.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    for expected in ["Group label", "Alpha", "Arrow"] {
        assert!(texts.iter().any(|text| text == expected), "missing {expected:?}: {texts:?}");
    }
    assert!(!texts.iter().any(|text| text.contains("fill:") || text == "style" || text == "direction" || text == "columns"), "directives leaked into blocks: {texts:?}");
}

#[test]
fn sequence_activation_bars_are_drawn_for_activate_and_deactivate_messages() {
    let plain = draw("sequenceDiagram\n    A->>B: request\n    B-->>A: response", 700.0).unwrap();
    let activated = draw("sequenceDiagram\n    A->>+B: request\n    B-->>-A: response", 700.0).unwrap();
    let paths = |d: &Drawing| d.items.iter().filter(|item| matches!(item, Item::Path(..))).count();
    assert!(paths(&activated) >= paths(&plain) + 2, "activation bars should add paths: {} vs {}", paths(&activated), paths(&plain));
}

const GALLERY: &str = include_str!("../../../../../../../vault_test/Notes/Галерея Mermaid.md");
const NEW_FAMILIES: &str = include_str!("../../../../../../../vault_test/Notes/Mermaid — новые семейства.md");

fn gallery_blocks() -> Vec<&'static str> {
    GALLERY
        .split("```mermaid")
        .skip(1)
        .filter_map(|rest| rest.find("```").map(|end| rest[..end].trim()))
        .collect()
}

fn new_family_blocks() -> Vec<&'static str> {
    NEW_FAMILIES
        .split("```mermaid")
        .skip(1)
        .filter_map(|rest| rest.find("```").map(|end| rest[..end].trim()))
        .collect()
}

#[test]
fn every_new_family_example_is_recognized_by_the_notice_or_renderer() {
    let blocks = new_family_blocks();
    assert!(
        blocks.is_empty(),
        "all official families now live in the gallery; new-family note still has {} blocks",
        blocks.len()
    );
}

#[test]
fn every_mermaid_block_in_the_gallery_draws_a_clean_diagram() {
    let blocks = gallery_blocks();
    assert!(blocks.len() >= 41, "gallery should keep growing with regressions: {}", blocks.len());
    for body in blocks {
        let head = body.lines().next().unwrap_or_default();
        let drawing = next_draw(body, 700.0).unwrap_or_else(|| panic!("gallery diagram did not draw: {head}"));
        assert!(drawing.height > PAD * 2.0, "{head}: empty drawing");
        let texts = text_rects(&drawing);
        assert!(!texts.is_empty(), "{head}: diagram has no labels");
        assert!(
            texts.iter().all(|(_, text)| !text.contains("[[") && !text.contains("]]")),
            "{head}: raw wiki syntax leaked into a diagram label",
        );
        for (rect, text) in &texts {
            assert!(rect.x0 >= -1.0 && rect.x1 <= 701.0, "{head}: label {text:?} leaves the card: {rect:?}");
        }
    }
}

#[test]
fn the_gallery_covers_every_supported_mermaid_family() {
    let lower = GALLERY.to_lowercase();
    for family in [
        "flowchart", "sequencediagram", "classdiagram", "statediagram", "erdiagram", "mindmap",
        "pie ", "gantt", "quadrantchart", "journey", "radar-beta", "sankey-beta", "packet-beta",
        "architecture-beta", "kanban", "timeline", "gitgraph", "xychart-beta", "treemap-beta",
        "block-beta", "requirementdiagram", "c4context", "zenuml", "swimlane", "treeview", "usecase",
        "ishikawa", "venn", "wardley", "cynefin", "railroad", "agentflow", "eventmodeling",
        "json", "yaml",
    ] {
        assert!(lower.contains(family), "gallery lost an example for {family}");
    }
    for edge in ["activation", "quadrant long labels", "block groups", "architecture icons", "sankey flows", "swimlane handoffs", "treeview", "use case", "ishikawa", "venn", "wardley", "cynefin", "railroad", "agentflow", "event modeling", "json", "yaml"] {
        assert!(lower.contains(edge), "gallery lost the regression section {edge}");
    }
}

#[test]
fn next_data_card_headers_use_fill_ink() {
    use crate::ui::editor::markdown::ON_FILL;

    let _theme = crate::ui::theme::test_lock();
    let mut labels = Vec::new();
    let drawing = super::next::render("json\n{\n  \"service\": \"checkout\",\n  \"database\": {\"engine\": \"postgres\"}\n}", 700.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .expect("Next JSON draws");
    assert!(drawing.height > 0.0);
    for title in ["$", "database"] {
        assert!(
            labels.iter().any(|(text, brush)| text == title && *brush == ON_FILL),
            "data card header {title:?} must use fill ink on its saturated header: {labels:?}"
        );
    }
    assert!(labels.iter().any(|(text, brush)| text == "service" && *brush != ON_FILL));
}

#[test]
fn classic_keeps_fallback_cards_for_next_preview_families() {
    let _theme = crate::ui::theme::test_lock();
    let cases = [
        ("cynefin\n  complex\n  \"One\"", "Cynefin"),
        ("agentflow TB\n  A --> B", "Agentflow"),
        ("eventmodeling\n  tf 01 ui Cart", "Event Modeling"),
        ("json\n  {\"a\": 1}", "JSON / YAML"),
        ("yaml\n  a: 1", "JSON / YAML"),
    ];
    for (source, family) in cases {
        let drawing = draw(source, 700.0).unwrap_or_else(|| panic!("{family}: fallback card did not draw"));
        let texts = text_rects(&drawing);
        assert!(
            texts.iter().any(|(_, text)| text.contains(family)),
            "{family}: fallback card does not name the family: {texts:?}",
        );
        assert!(
            !texts.iter().any(|(_, text)| text.contains("{{") || text.contains("}}")),
            "{family}: fallback card contains raw template placeholders: {texts:?}",
        );
    }
    assert!(draw("this is not valid mermaid syntax", 700.0).is_none(), "unknown text must stay a plain code block");
}

#[test]
fn a_simple_state_start_marker_centers_over_its_target() {
    let laid = laid("stateDiagram-v2\n    [*] --> Idle\n    Idle --> Done").unwrap();
    let scene = laid.scene.as_ref().unwrap();
    let idle = scene.nodes["Idle"].rect.center().x;
    let start = scene.nodes["__start_root__"].rect.center().x;
    assert!((start - idle).abs() < 0.01, "start marker is off-center: {start} vs {idle}");
}

#[test]
fn every_diagram_family_can_show_a_frontmatter_or_top_level_title() {
    let cases = [
        ("---\ntitle: Shared\n---\nflowchart TD\n    A --> B", "Shared"),
        ("---\ntitle: Shared\n---\nsequenceDiagram\n    A->>B: hi", "Shared"),
        ("---\ntitle: Shared\n---\nclassDiagram\n    class A\n    A --> B", "Shared"),
        ("stateDiagram-v2\n    title Shared\n    [*] --> Idle", "Shared"),
        ("---\ntitle: Shared\n---\nerDiagram\n    A ||--o{ B : has", "Shared"),
        ("---\ntitle: Shared\n---\narchitecture-beta\n    service a(server)[A]", "Shared"),
        ("---\ntitle: Shared\n---\nblock-beta\n    columns 2\n    A[\"A\"] B[\"B\"]", "Shared"),
        ("---\ntitle: Shared\n---\nsankey-beta\nA,B,10", "Shared"),
        ("---\ntitle: Shared\n---\ngitGraph\n    commit", "Shared"),
        ("---\ntitle: Shared\n---\nkanban\n    todo[Todo]\n        a[Task]", "Shared"),
        ("---\ntitle: Shared\n---\nzenuml\n    A.call()", "Shared"),
    ];
    for (source, title) in cases {
        let drawing = draw(source, 700.0).unwrap_or_else(|| panic!("not drawn: {source}"));
        let at = drawing
            .items
            .iter()
            .find_map(|item| match item {
                Item::Text(at, _, text) if text == title => Some(*at),
                _ => None,
            })
            .unwrap_or_else(|| panic!("title missing for {source}"));
        assert!((at.x - 350.0).abs() < 1.0, "title not centered for {source}: {at:?}");
    }
}

#[test]
fn sequence_boxes_and_nested_activations_are_present() {
    let source = "sequenceDiagram\n    box Aqua Team\n        participant A\n        participant B\n    end\n    A->>+B: first\n    A->>+B: second\n    B-->>-A: reply\n    B-->>-A: done";
    let drawing = draw(source, 800.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    assert!(texts.iter().any(|text| text == "Team"), "sequence box label missing: {texts:?}");
    assert!(texts.iter().any(|text| text == "A") && texts.iter().any(|text| text == "B"));
    let plain = draw("sequenceDiagram\n    A->>+B: first\n    A->>+B: second\n    B-->>-A: reply\n    B-->>-A: done", 800.0).unwrap();
    assert!(
        drawing.items.iter().filter(|item| matches!(item, Item::Path(..))).count() > plain.items.iter().filter(|item| matches!(item, Item::Path(..))).count() + 1,
        "box frame adds visible chrome paths",
    );
}

#[test]
fn state_starts_inside_composite_frames_center_over_their_target() {
    let laid = laid("stateDiagram-v2\n    state Active {\n        [*] --> Loading\n        Loading --> Ready\n    }\n    [*] --> Active").unwrap();
    let scene = laid.scene.as_ref().unwrap();
    let loading = scene.nodes["Loading"].rect.center().x;
    let inner = scene.nodes["__start_Active__"].rect.center().x;
    assert!((inner - loading).abs() < 0.5, "inner start is off-center: {inner} vs {loading}");
    let active = scene.nodes["Active"].rect.center().x;
    let outer = scene.nodes["__start_root__"].rect.center().x;
    assert!((outer - active).abs() < 0.5, "outer start is off-center: {outer} vs {active}");
}

#[test]
fn er_attributes_render_as_type_and_attribute_columns() {
    let source = "erDiagram\n    USER ||--o{ NOTE : owns\n    USER {\n        string id PK\n        string email\n    }";
    let drawing = draw(source, 700.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    for expected in ["USER", "NOTE", "string", "id PK", "email"] {
        assert!(texts.iter().any(|text| text == expected), "ER column {expected:?} missing: {texts:?}");
    }
    assert!(!texts.iter().any(|text| text.contains("string id")), "raw ER attribute line leaked: {texts:?}");
}

#[test]
fn journey_truncates_long_tasks_and_caps_actor_dots_on_narrow_cards() {
    let source = "journey\n section Very long section title\n Очень длинное название задачи которое не помещается в узкую карточку: 4: A, B, C, D, E, F\n Short: 2: A";
    let drawing = draw(source, 420.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    assert!(texts.iter().any(|text| text.contains('…')), "long journey task is ellipsized: {texts:?}");
    assert!(texts.iter().any(|text| text == "Short"));
}

#[test]
fn sankey_handles_cycles_zero_values_and_long_labels() {
    let source = "sankey-beta\nОчень длинное имя источника,Длинное имя приёмника,50\nДлинное имя приёмника,Очень длинное имя источника,20\nПустой,Приёмник,0\nЕщё один,Приёмник,10";
    let drawing = draw(source, 700.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    assert!(texts.iter().any(|text| text.contains("Очень длинное имя источника")));
    assert!(drawing.height > 100.0);
}

#[test]
fn radar_curves_use_rounded_area_paths() {
    let source = "radar-beta\n axis a[\"A\"], b[\"B\"], c[\"C\"], d[\"D\"]\n curve x[\"X\"]{2, 5, 3, 4}\n max 5";
    let drawing = draw(source, 600.0).unwrap();
    let curved = drawing.items.iter().any(|item| match item {
        Item::Path(path, _, _) => path.elements().iter().any(|el| matches!(el, masonry::kurbo::PathEl::QuadTo(..))),
        _ => false,
    });
    assert!(curved, "radar data area should use rounded corners");
}

#[test]
fn real_font_labels_stay_inside_their_diagram_cards() {
    let mut make = crate::ui::editor::document::real_layout();
    let cases = [
        ("flowchart", "flowchart LR\n    Start[Начало работы] -->|подпись перехода| Finish[Готово]"),
        ("sequence", "sequenceDiagram\n    participant U as Пользователь\n    participant A as Редактор\n    U->>+A: Сохранить изменения\n    A-->>-U: Готово"),
        ("state", "stateDiagram-v2\n    [*] --> Idle\n    Idle --> Active: запуск\n    state Active {\n        [*] --> Loading\n        Loading --> Ready\n    }"),
        ("er", "erDiagram\n    USER ||--o{ NOTE : владеет\n    USER {\n        string id PK\n        string email\n    }"),
        ("journey", "journey\n    title Мой день\n    section Работа\n      Написать отчёт: 4: Я, Кот\n      Проверить почту: 2: Я"),
        ("quadrant", "quadrantChart\n    title Оценка\n    x-axis Низкое усилие --> Высокое усилие\n    y-axis Низкая сложность --> Высокая сложность\n    quadrant-1 Быстрые победы\n    Точка: [0.8, 0.7]"),
        ("radar", "radar-beta\n    title Навыки\n    axis a[\"Код\"], b[\"Дизайн\"], c[\"Тесты\"]\n    curve x[\"Команда\"]{4, 3, 5}\n    max 5"),
        ("sankey", "sankey-beta\nЗаметки,Редактор,80\nЗаметки,Поиск,40\nРедактор,Экспорт,30"),
        ("architecture", "architecture-beta\n    group computer[Компьютер]\n    service app(server)[Редактор] in computer\n    service cloud(cloud)[Облако]"),
        ("block", "block-beta\n    columns 3\n    block:g[\"Группа\"]:2\n        A[\"Альфа\"]\n        B[\"Бета\"]\n    end\n    C<[\"Стрелка\"]>(right)"),
    ];
    for (name, source) in cases {
        let drawing = mermaid(source, 700.0, false, &mut make).unwrap_or_else(|| panic!("{name} did not draw"));
        let mut text_labels = 0;
        for item in &drawing.items {
            let Item::Text(at, layout, text) = item else { continue };
            text_labels += 1;
            let (w, h) = (f64::from(layout.width()), f64::from(layout.height()));
            assert!(w > 0.0 && h > 0.0, "{name}: zero-sized label {text:?}");
            assert!(at.x >= -1.0 && at.x + w <= 701.0, "{name}: label {text:?} leaves card horizontally: x={}..{}", at.x, at.x + w);
            assert!(at.y >= -1.0 && at.y + h <= drawing.height + 1.0, "{name}: label {text:?} leaves card vertically: y={}..{} h={}", at.y, at.y + h, drawing.height);
        }
        assert!(text_labels > 0, "{name}: no real text labels");
    }
}

#[test]
fn every_gallery_diagram_with_real_fonts_stays_in_its_card() {
    let mut make = crate::ui::editor::document::real_layout();
    for source in gallery_blocks() {
        let head = source.lines().next().unwrap_or_default();
        let drawing = super::engine::render(super::engine::Engine::Next, source, 700.0, false, &mut make).unwrap_or_else(|| panic!("gallery diagram did not draw: {head}"));
        let limit = drawing.width.max(700.0);
        for item in &drawing.items {
            let Item::Text(at, layout, text) = item else { continue };
            let (w, h) = (f64::from(layout.width()), f64::from(layout.height()));
            assert!(at.x >= -1.0 && at.x + w <= limit + 1.0, "{head}: label {text:?} leaves card horizontally: x={}..{} width={limit}", at.x, at.x + w);
            assert!(at.y >= -1.0 && at.y + h <= drawing.height + 1.0, "{head}: label {text:?} leaves card vertically: y={}..{} h={}", at.y, at.y + h, drawing.height);
        }
    }
}

fn collect_text_items(items: &[Item], out: &mut Vec<(Rect, String)>) {
    for item in items {
        match item {
            Item::Text(at, layout, text) => out.push((Rect::from_origin_size(*at, (f64::from(layout.width()), f64::from(layout.height()))), text.clone())),
            Item::Masked(_, inner) => collect_text_items(inner, out),
            _ => {}
        }
    }
}

#[test]
fn gallery_text_labels_do_not_overlap_each_other() {
    let mut make = crate::ui::editor::document::real_layout();
    for source in gallery_blocks() {
        let head = source.lines().next().unwrap_or_default();
        let drawing = super::engine::render(super::engine::Engine::Next, source, 700.0, false, &mut make).unwrap_or_else(|| panic!("gallery diagram did not draw: {head}"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        for (i, (a, ta)) in texts.iter().enumerate() {
            for (b, tb) in texts.iter().skip(i + 1) {
                let overlap = a.intersect(*b).area();
                assert!(overlap <= 2.0, "{head}: labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
            }
        }
    }
}

const OFFICIAL: &str = include_str!("../../../../../testdata/mermaid-official.md");

fn official_blocks() -> Vec<(&'static str, Vec<&'static str>)> {
    OFFICIAL
        .split("```mermaid")
        .skip(1)
        .filter_map(|rest| {
            let end = rest.find("```")?;
            let block = rest[..end].trim();
            let expects = block
                .lines()
                .filter_map(|line| line.trim().strip_prefix("%% expect:"))
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .collect();
            Some((block, expects))
        })
        .collect()
}

fn count_paths(items: &[Item]) -> usize {
    items
        .iter()
        .map(|item| match item {
            Item::Path(..) => 1,
            Item::Masked(_, inner) => count_paths(inner),
            _ => 0,
        })
        .sum()
}

#[test]
fn official_mermaid_fixtures_render_expected_composition() {
    let blocks = official_blocks();
    assert!(blocks.len() >= 40, "official fixture inventory shrank: {}", blocks.len());
    let mut make = crate::ui::editor::document::real_layout();
    let mut families = std::collections::BTreeSet::new();
    for (block, expects) in blocks {
        let family = block
            .lines()
            .find_map(|line| line.trim().strip_prefix("%% family:"))
            .map(str::trim)
            .unwrap_or("unknown");
        families.insert(family.to_owned());
        assert!(!expects.is_empty(), "{family}: fixture has no %% expect: labels");
        let drawing = if matches!(family, "Swimlanes" | "TreeView" | "Use Case" | "Ishikawa" | "Venn" | "Wardley" | "Cynefin" | "Railroad" | "Agentflow" | "Event Modeling" | "JSON & YAML" | "Timeline" | "Packet" | "Quadrant" | "Radar" | "Treemap" | "User Journey" | "Requirement" | "Pie" | "Kanban" | "XY Chart" | "Gantt" | "Sankey" | "GitGraph" | "Block" | "Architecture" | "Mindmap" | "Class" | "State" | "Entity Relationship" | "Sequence" | "ZenUML") || family.starts_with("C4") {
            super::engine::render(super::engine::Engine::Next, block, 700.0, false, &mut make)
        } else {
            mermaid(block, 700.0, false, &mut make)
        }
        .unwrap_or_else(|| panic!("{family}: official fixture did not render"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        let joined = texts.iter().map(|(_, text)| text.as_str()).collect::<Vec<_>>().join("\n");
        for expected in expects {
            assert!(joined.contains(expected), "{family}: missing {expected:?} in {joined:?}");
        }
        assert!(count_paths(&drawing.items) >= 2, "{family}: rendered no shapes/paths");
    }
    for family in ["Flowchart", "Sequence", "Class", "State", "Entity Relationship", "Mindmap", "Pie", "Gantt", "User Journey", "Quadrant", "Radar", "Sankey", "Packet", "Treemap", "Requirement", "C4 Context", "C4 Container", "C4 Component", "C4 Dynamic", "C4 Deployment", "Architecture", "Block", "Kanban", "Timeline", "GitGraph", "XY Chart", "ZenUML", "Swimlanes", "TreeView", "Use Case", "Ishikawa", "Venn", "Wardley", "Cynefin", "Railroad", "Agentflow", "Event Modeling", "JSON & YAML"] {
        assert!(families.contains(family), "official fixtures lost family {family}");
    }
}

#[test]
fn next_engine_directly_handles_every_migrated_gallery_official_and_corpus_block() {
    let _theme = crate::ui::theme::test_lock();
    let cases = include_str!("../../../../../testdata/mermaid-cases.md");
    let figma = include_str!("../../../../../testdata/mermaid-figma.md");
    let mut make = crate::ui::editor::document::real_layout();
    let mut migrated = 0usize;
    let mut classic_only = 0usize;
    let sources = gallery_blocks()
        .into_iter()
        .chain(official_blocks().into_iter().map(|(block, _)| block))
        .chain(cases.split("```mermaid").skip(1).filter_map(|body| body.find("```").map(|end| body[..end].trim())))
        .chain(figma.split("```mermaid").skip(1).filter_map(|body| body.find("```").map(|end| body[..end].trim())));
    for source in sources {
        let head = source.lines().next().unwrap_or_default();
        let scene = milly_mermaid::parse(source);
        let drawing = super::next::render(source, 700.0, false, &mut make);
        match scene {
            Some(scene) => {
                migrated += 1;
                assert!(
                    drawing.is_some(),
                    "Next parsed {:?} ({head}) but the native adapter returned None and would silently fall back to Classic",
                    scene.family
                );
            }
            None => {
                classic_only += 1;
                assert!(
                    drawing.is_none(),
                    "Next claimed a Classic-only/unsupported block ({head})"
                );
            }
        }
    }
    assert!(migrated >= 50, "expected broad Next-migrated corpus coverage, got {migrated}");
    assert!(
        classic_only <= 20,
        "unexpected growth in Classic-only fallback corpus, got {classic_only}"
    );
}

#[test]
fn next_engine_renders_official_next_families_with_real_labels() {
    let mut make = crate::ui::editor::document::real_layout();
    for (block, expects) in official_blocks() {
        let family = block.lines().find_map(|line| line.trim().strip_prefix("%% family:")).map(str::trim).unwrap_or("unknown");
        if !(family.starts_with("Flowchart")
            || family.starts_with("Swimlanes")
            || family.starts_with("TreeView")
            || family.starts_with("Use Case")
            || family.starts_with("Ishikawa")
            || family.starts_with("Venn")
            || family.starts_with("Wardley")
            || family.starts_with("Cynefin")
            || family.starts_with("Railroad")
            || family.starts_with("Agentflow")
            || family.starts_with("Event Modeling")
            || family.starts_with("JSON")
            || family.starts_with("Timeline")
            || family.starts_with("Packet")
            || family.starts_with("Quadrant")
            || family.starts_with("Radar")
            || family.starts_with("Treemap")
            || family.starts_with("User Journey")
            || family.starts_with("Requirement")
            || family.starts_with("Pie")
            || family.starts_with("Kanban")
            || family.starts_with("XY Chart")
            || family.starts_with("Gantt")
            || family.starts_with("Sankey")
            || family.starts_with("GitGraph")
            || family.starts_with("Block")
            || family.starts_with("Architecture")
            || family.starts_with("C4")
            || family.starts_with("Mindmap")
            || family.starts_with("Class")
            || family.starts_with("State")
            || family.starts_with("Entity Relationship")
            || family.starts_with("Sequence")
            || family.starts_with("ZenUML"))
        {
            continue;
        }
        let drawing = super::engine::render(super::engine::Engine::Next, block, 700.0, false, &mut make).unwrap_or_else(|| panic!("Next failed {family}"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        let joined = texts.iter().map(|(_, text)| text.as_str()).collect::<Vec<_>>().join("\n");
        for expected in expects {
            assert!(joined.contains(expected), "Next {family}: missing {expected:?} in {joined:?}");
        }
        assert!(drawing.height > 0.0);
    }
}

#[test]
fn next_flowchart_skip_edges_do_not_put_labels_over_intermediate_nodes() {
    let source = "flowchart LR\n    Start([Старт]) --> Check{Готово?}\n    Check -.->|Позже| Wait([Ожидание])\n    Check ==>|Сейчас| Done((Готово))\n    Wait --> Done";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 700.0, false, &mut make).expect("Next flowchart");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Старт", "Готово?", "Позже", "Ожидание", "Сейчас", "Готово"] {
        assert!(labels.contains(&expected), "missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 701.0, "label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
}

#[test]
fn next_edges_use_hue_tokens_for_strokes_and_arrowheads() {
    use super::super::shade::Look;
    let drawing = next_draw("flowchart LR\n    A[Start] --> B[End]", 700.0).expect("Next flowchart");
    let mut line = 0;
    let mut tips = 0;
    for item in &drawing.items {
        if let Item::Path(_, paint, _) = item {
            assert!(!matches!(paint, Paint::Fixed(_)), "Next diagram must not use fixed colors");
            if let Paint::Shade(shade) = paint {
                if matches!(shade.look, Look::Line(Some(_))) {
                    line += 1;
                }
                if shade.look == Look::Tip {
                    tips += 1;
                }
            }
        }
    }
    assert!(line > 0, "edge stroke must use the hue gradient token");
    assert!(tips > 0, "arrowhead must use the hue tip token");
}

#[test]
fn next_engine_renders_treeview_icons_highlights_and_descriptions_with_real_fonts() {
    let source = "---\ntitle: Структура проекта\nconfig:\n  treeView:\n    showIcons: true\n---\ntreeView\n├── src/\n│   ├── main.rs :::highlight icon(logos:rust) ## точка входа\n│   └── view.rs ## отрисовка\n├── Cargo.toml\n└── README.md ## описание проекта\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 700.0, false, &mut make).expect("Next tree view");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Структура проекта", "src/", "main.rs", "точка входа", "view.rs", "отрисовка", "Cargo.toml", "README.md", "описание проекта"] {
        assert!(labels.contains(&expected), "tree view missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 701.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "tree label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "tree labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 8, "tree view draws connectors, icons and highlight");
}

#[test]
fn next_engine_renders_cynefin_framework_domains_items_and_transitions_with_real_fonts() {
    let source = "---\ntitle: Разбор инцидента\n---\ncynefin\ncomplex\n  \"Найти причину\"\n  \"Эксперимент\"\ncomplicated\n  \"Анализ данных\"\nclear\n  \"Перезапуск\"\nchaotic\n  \"Вызвать дежурного\"\nconfusion\n  \"Неизвестный сбой\"\ncomplex --> complicated : \"Паттерн\"\nclear --> chaotic : \"Самоуспокоенность\"\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 800.0, false, &mut make).expect("Next cynefin");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in [
        "Разбор инцидента",
        "Complex",
        "Complicated",
        "Clear",
        "Chaotic",
        "Confusion",
        "Probe · Sense · Respond",
        "Emergent practices",
        "Найти причину",
        "Эксперимент",
        "Анализ данных",
        "Перезапуск",
        "Вызвать дежурного",
        "Неизвестный сбой",
        "Паттерн",
        "Самоуспокоенность",
    ] {
        assert!(labels.contains(&expected), "cynefin missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 801.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "cynefin label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "cynefin labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 6, "cynefin draws quadrants, ellipse, boundaries and arrows");
}

#[test]
fn next_cynefin_uses_theme_tokens_for_boundaries_arrows_and_fills() {
    use super::super::panel::Tone as Hue;
    use super::super::shade::{Look, Shade};
    use super::super::tone::Tone;

    let source = "cynefin\ncomplex\n  \"One\"\ncomplicated\n  \"Two\"\nclear\n  \"Three\"\nchaotic\n  \"Four\"\ncomplex --> complicated : \"Shift\"\nclear --> chaotic : \"Cliff\"\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 800.0, false, &mut make).expect("Next cynefin");
    assert!(
        drawing.items.iter().all(|item| !matches!(item, Item::Path(_, Paint::Fixed(_), _))),
        "Next Cynefin must not hardcode paint colors"
    );
    let mut wave = false;
    let mut cliff = false;
    let mut transition = false;
    for item in &drawing.items {
        if let Item::Path(_, paint, Some(_)) = item {
            match paint {
                Paint::Tone(Tone::Edge) => wave = true,
                Paint::Shade(Shade { hue: Hue::Danger, look: Look::Line(None), .. }) => cliff = true,
                Paint::Shade(Shade { hue: Hue::Accent, look: Look::Line(None), .. }) => transition = true,
                _ => {}
            }
        }
    }
    assert!(wave, "ordered/unordered boundary should use the theme Edge token");
    assert!(cliff, "cliff should use the theme Danger token");
    assert!(transition, "transitions should use the uniform theme Accent token");
}

#[test]
fn next_engine_renders_railroad_grammars_with_real_fonts() {
    let cases = [
        (
            "railroad-ebnf\ntitle \"Arithmetic\"\nexpression = term ( ( \"+\" | \"-\" ) term )* ;\nterm = \"number\" ;\n",
            &["Arithmetic", "expression", "term", "number", "+", "-"][..],
        ),
        (
            "railroad-abnf\ntitle \"Phone Number\"\nphone = [ \"+\" country-code ] subscriber ;\ncountry-code = 1*DIGIT ;\nsubscriber = 1*( DIGIT / \"-\" / \" \" ) ;\n",
            &["Phone Number", "phone", "country-code", "subscriber", "DIGIT", "+", "-"][..],
        ),
        (
            "railroad-peg\ntitle \"Identifiers\"\nIdentifier <- !Keyword Letter Letter* ;\nKeyword <- \"if\" / \"else\" ;\nLetter <- \"a\" / \"b\" / \"_\" ;\n",
            &["Identifiers", "Identifier", "Keyword", "Letter", "if", "else", "_"][..],
        ),
        (
            "railroad\ntitle \"Expression Grammar\"\nexpression = sequence(nonterminal(\"term\"), zeroOrMore(terminal(\"+\"))) ;\nterm = \"number\" ;\n",
            &["Expression Grammar", "expression", "term", "number", "+"][..],
        ),
    ];
    let mut make = crate::ui::editor::document::real_layout();
    for (source, expected) in cases {
        let drawing = super::engine::render(super::engine::Engine::Next, source, 800.0, false, &mut make)
            .unwrap_or_else(|| panic!("Next railroad failed: {source}"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
        for label in expected {
            assert!(labels.contains(label), "railroad missing {label:?}: {labels:?}");
        }
        assert!(
            drawing.items.iter().all(|item| !matches!(item, Item::Path(_, Paint::Fixed(_), _))),
            "railroad must paint with theme tokens"
        );
        for (i, (a, ta)) in texts.iter().enumerate() {
            assert!(
                a.x0 >= -1.0 && a.x1 <= 801.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0,
                "railroad label {ta:?} leaves card: {a:?}"
            );
            for (b, tb) in texts.iter().skip(i + 1) {
                let overlap = a.intersect(*b).area();
                assert!(
                    overlap <= 2.0,
                    "railroad labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}"
                );
            }
        }
        assert!(count_paths(&drawing.items) >= 4, "railroad draws boxes, paths and rule dots");
    }
}

#[test]
fn next_engine_renders_agentflow_workflows_containers_and_semantic_edges_with_real_fonts() {
    use super::super::shade::{Look, Shade};
    let cases = [
        (
            "agentflow TB\nflow reviewer[\"Review Agent\"]\n  changes[\"Gather changes\"]@{ shape: input }\n  analyse[\"Analyse diff\"]@{ shape: task }\n  lint[\"run_linter\"]@{ shape: tool }\n  ok[\"Clean?\"]@{ shape: decision }\n  changes --> analyse --> lint --> ok\nend\ncheck[\"Tests pass?\"]@{ shape: decision }\nship[\"Ship it\"]@{ shape: action }\nfix[\"Fix the build\"]@{ shape: task }\nlogs[\"Build logs\"]@{ shape: refdoc }\ncheck -- yes --> ship\ncheck -- no --> fix\nfix --x check\nfix -.- logs\n",
            &["Review Agent", "Gather changes", "Analyse diff", "run_linter", "Clean?", "Tests pass?", "Ship it", "Fix the build", "Build logs", "yes", "no"][..],
        ),
        (
            "agentflow LR\nconnector github[\"GitHub API\"]\ngithub@{ protocol: \"http\", endpoint: \"https://api.github.com\" }\nglobal\ncorpus[\"Shared corpus\"]@{ shape: refdoc }\nend\nflow intake[\"Intake\"]\n  receive[\"Receive request\"]@{ shape: input }\nend\nflow processing[\"Processing\"]\n  validate[\"Validate\"]@{ shape: task }\n  enrich[\"Enrich\"]@{ shape: task }\n  validate --> enrich\nend\nprocessing@{ view: \"collapsed\" }\nflow output[\"Output\"]\n  publish[\"Publish\"]@{ shape: action }\nend\nreceive --> validate\nenrich --> publish\n",
            &["GitHub API", "Shared corpus", "Intake", "Receive request", "Processing", "Output", "Publish"][..],
        ),
        (
            "agentflow TB\nflow team[\"Content Team\"]\n  flow researcher[\"Researcher\"]\n    gather[\"Gather sources\"]@{ shape: task }\n  end\n  flow writer[\"Writer\"]\n    compose[\"Compose draft\"]@{ shape: task }\n  end\n  researcher --> writer\nend\n",
            &["Content Team", "Researcher", "Writer", "Gather sources", "Compose draft"][..],
        ),
    ];
    let mut make = crate::ui::editor::document::real_layout();
    for (source, expected) in cases {
        let drawing = super::engine::render(super::engine::Engine::Next, source, 800.0, false, &mut make)
            .unwrap_or_else(|| panic!("Next agentflow failed: {source}"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
        for label in expected {
            assert!(labels.contains(label), "agentflow missing {label:?}: {labels:?}");
        }
        assert!(
            drawing.items.iter().all(|item| !matches!(item, Item::Path(_, Paint::Fixed(_), _))),
            "agentflow must paint with theme tokens"
        );
        assert!(
            drawing.items.iter().any(|item| matches!(
                item,
                Item::Path(_, Paint::Shade(Shade { look: Look::Line(Some(_)), .. }), _)
            )),
            "agentflow edges should use tokenized hue gradients"
        );
        for (i, (a, ta)) in texts.iter().enumerate() {
            assert!(
                a.x0 >= -1.0 && a.x1 <= 801.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0,
                "agentflow label {ta:?} leaves card: {a:?}"
            );
            for (b, tb) in texts.iter().skip(i + 1) {
                let overlap = a.intersect(*b).area();
                assert!(
                    overlap <= 2.0,
                    "agentflow labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}"
                );
            }
        }
        assert!(count_paths(&drawing.items) >= 6, "agentflow draws containers, nodes and edges");
    }
}

#[test]
fn next_engine_renders_event_modeling_json_and_yaml_with_real_fonts() {
    let cases = [
        (
            "eventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem { description: string }\ntf 03 evt ItemAdded { description: string }\nrf 04 evt External.InventoryChanged\ntf 05 pcr InventoryProcessor\n",
            &["CartUI", "AddItem", "ItemAdded", "External.InventoryChanged", "InventoryProcessor", "description: string", "UI / Automation", "Command / Read Model", "Events"][..],
        ),
        (
            "---\ntitle: Service Manifest\n---\njson\ndirection LR\n{\n  \"service\": \"checkout\",\n  \"version\": 3,\n  \"regions\": [\"us-east\", \"eu-west\"],\n  \"retry\": { \"attempts\": 3, \"backoff\": \"250ms\" },\n  \"database\": { \"engine\": \"postgres\", \"poolSize\": 20 }\n}\n",
            &["Service Manifest", "service", "checkout", "version", "regions", "retry", "attempts", "database", "postgres"][..],
        ),
        (
            "yaml\ndirection LR\nname: deploy-docs\non:\n  push:\n    branches:\n      - develop\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: pnpm build\n",
            &["deploy-docs", "on", "push", "branches", "develop", "jobs", "build", "runs-on", "ubuntu-latest", "actions/checkout@v4", "pnpm build"][..],
        ),
    ];
    let mut make = crate::ui::editor::document::real_layout();
    for (source, expected) in cases {
        let drawing = super::engine::render(super::engine::Engine::Next, source, 900.0, false, &mut make)
            .unwrap_or_else(|| panic!("Next data/event diagram failed: {source}"));
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
        for label in expected {
            assert!(labels.contains(label), "diagram missing {label:?}: {labels:?}");
        }
        assert!(
            drawing.items.iter().all(|item| !matches!(item, Item::Path(_, Paint::Fixed(_), _))),
            "data/event diagrams must paint with theme tokens"
        );
        for (i, (a, ta)) in texts.iter().enumerate() {
            assert!(
                a.x0 >= -1.0 && a.x1 <= 901.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0,
                "label {ta:?} leaves card: {a:?} (height {})",
                drawing.height
            );
            for (b, tb) in texts.iter().skip(i + 1) {
                let overlap = a.intersect(*b).area();
                assert!(
                    overlap <= 2.0,
                    "labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}"
                );
            }
        }
        assert!(count_paths(&drawing.items) >= 3, "data/event diagram draws cards and links");
    }
}

#[test]
fn next_engine_renders_wardley_map_grid_nodes_links_and_notes_with_real_fonts() {
    let source = "---\ntitle: Стратегия чайной\n---\nwardley\nsize [1100, 700]\nevolution Genesis / Concept -> Custom / Emerging -> Product / Converging -> Commodity / Accepted\nanchor Business [0.92, 0.78]\ncomponent \"Чай\" [0.78, 0.62] (buy)\ncomponent \"Кипяток\" [0.62, 0.48]\npipeline \"Кипяток\" {\n  component \"Газовая плита\" [0.25]\n  component \"Электрочайник\" [0.70]\n}\ncomponent \"Электричество\" [0.35, 0.82] (market)\nBusiness -> \"Чай\"\n\"Чай\" -> \"Кипяток\"\n\"Кипяток\" -> \"Электричество\"\nevolve \"Кипяток\" 0.68\nnote \"Стандартизация ускоряет эволюцию\" [0.18, 0.30]\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 900.0, false, &mut make).expect("Next wardley");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Стратегия чайной", "Business", "Чай", "Кипяток", "Электричество", "Газовая плита", "Электрочайник", "Стандартизация ускоряет эволюцию", "Genesis", "Commodity"] {
        assert!(labels.contains(&expected), "wardley missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 901.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "wardley label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "wardley labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 6, "wardley draws map, nodes, links and note");
}

#[test]
fn next_engine_renders_venn_circles_overlaps_and_texts_with_real_fonts() {
    let source = "---\ntitle: Пересечение команд\n---\nvenn\n  set Frontend[\"Frontend\"]:20\n    text F1[\"React\"]\n  set Backend[\"Backend\"]:12\n    text B1[\"API\"]\n  set Design[\"Дизайн\"]\n    text D1[\"Макеты\"]\n  union Frontend,Backend[\"Общее API\"]\n  union Frontend,Backend,Design[\"Продукт\"]\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 800.0, false, &mut make).expect("Next venn");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Пересечение команд", "Frontend", "React", "Backend", "API", "Дизайн", "Макеты", "Общее API", "Продукт"] {
        assert!(labels.contains(&expected), "venn missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 801.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "venn label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "venn labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 3, "venn draws circles");
}

#[test]
fn next_engine_renders_ishikawa_fishbone_with_real_fonts() {
    let source = "---\ntitle: Причины размытого фото\n---\nishikawa\n    Размытое фото\n    Процесс\n        Не в фокусе\n        Выдержка\n    Пользователь\n        Дрожат руки\n    Техника\n        Грязный объектив\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 1000.0, false, &mut make).expect("Next ishikawa");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Причины размытого фото", "Размытое фото", "Процесс", "Не в фокусе", "Выдержка", "Пользователь", "Дрожат руки", "Техника", "Грязный объектив"] {
        assert!(labels.contains(&expected), "ishikawa missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 1001.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "ishikawa label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "ishikawa labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 5, "ishikawa draws spine, bones and event head");
}

#[test]
fn next_engine_renders_usecase_actors_boundaries_json_and_notes_with_real_fonts() {
    let source = "---\ntitle: Оформление заказа\n---\nusecase\ndirection LR\nactor Customer(\"Покупатель\")\nactor Staff(\"Сотрудник\")@{ type: hollow, business: true } <<Employee>>\nsystemBoundary ordering[\"Оформление заказа\"]@{ type: package }\n  Browse(\"Каталог\")\n  Checkout(\"Оформление\") <<Core>>\n  Payment(\"Оплата\")\nend\njson OrderData@{\n  \"status\": \"pending\",\n  \"total\": 29.95\n}:::data\nnote for Checkout \"Проверка корзины\"\nCustomer --> Checkout\nCustomer --> Browse\nCheckout ..> : include Payment\nStaff --> Checkout\nReview --> OrderData\nAdmin --|> Customer\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 1200.0, false, &mut make).expect("Next usecase");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in [
        "Оформление заказа",
        "Покупатель",
        "Сотрудник",
        "<<Employee>>",
        "Каталог",
        "Оформление",
        "<<Core>>",
        "Оплата",
        "status",
        "pending",
        "total",
        "29.95",
        "Проверка корзины",
        "«include»",
    ] {
        assert!(labels.contains(&expected), "usecase missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 1201.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "usecase label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "usecase labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 12, "usecase draws actors, boundary, note, JSON table and relations");
}

#[test]
fn next_engine_renders_swimlane_lanes_and_handoffs_with_real_fonts() {
    let source = "---\ntitle: \"Support flow\"\n---\nswimlane LR\n  accTitle: Escalation\n  subgraph Customer\n    request[Request service]\n    receive[Receive update]\n  end\n  subgraph Support\n    triage[Triage request]\n    answer[Send answer]\n  end\n  subgraph Engineering\n    investigate[Investigate issue]\n    fix[Prepare fix]\n  end\n  request --> triage\n  triage -->|Known issue| answer\n  triage -->|Needs code change| investigate\n  investigate --> fix --> answer\n  answer --> receive\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::engine::render(super::engine::Engine::Next, source, 1200.0, false, &mut make).expect("Next swimlane");
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    for expected in ["Support flow", "Customer", "Support", "Engineering", "Request service", "Triage request", "Prepare fix", "Known issue", "Needs code change"] {
        assert!(labels.contains(&expected), "swimlane missing {expected:?}: {labels:?}");
    }
    for (i, (a, ta)) in texts.iter().enumerate() {
        assert!(a.x0 >= -1.0 && a.x1 <= 1201.0 && a.y0 >= -1.0 && a.y1 <= drawing.height + 1.0, "label {ta:?} leaves card: {a:?}");
        for (b, tb) in texts.iter().skip(i + 1) {
            let overlap = a.intersect(*b).area();
            assert!(overlap <= 2.0, "labels {ta:?} {a:?} and {tb:?} {b:?} overlap by {overlap}");
        }
    }
    assert!(count_paths(&drawing.items) >= 6, "swimlane draws lanes, nodes and edges");
}

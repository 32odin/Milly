use masonry::kurbo::{Rect, Shape};
use masonry::parley::Layout;

use super::super::drawing::{Item, SourceKind, SourceShape};
use super::super::tone::Paint;
use super::super::panel::PAD;
use super::mermaid;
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
    draw(source, available)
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
fn flowchart_source_regions_map_both_ways() {
    let source = "flowchart TD\n    A[One] --> B[Two]\n    B --> C[Three]\n";
    let drawing = draw(source, 700.0).unwrap();
    assert!(!drawing.source.is_empty());
    assert_eq!(drawing.source_lines[1], "A[One] --> B[Two]");
    let node = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("node declaration on line 1");
    let hit = drawing.source_at(node.bounds.center()).expect("hit test");
    assert_eq!(hit.line, 1);
    assert_eq!(hit.text, "A[One] --> B[Two]");
    assert!(
        drawing
            .source
            .iter()
            .any(|region| region.line == 1 && matches!(region.kind, SourceKind::Edge)),
        "the line's edge is addressable"
    );
    let edge = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && matches!(region.kind, SourceKind::Edge))
        .expect("edge on line 2");
    let SourceShape::Line(points) = &edge.shape else { panic!("edge region is a polyline") };
    let middle = points[points.len() / 2];
    assert!(drawing.source_at(middle).is_some(), "edge hover hits a source line");
}

#[test]
fn sequence_kanban_and_mindmap_source_regions_map_both_ways() {
    let sequence = "sequenceDiagram\n    participant A as Alice\n    A->>B: hi\n    Note over A,B: note\n";
    let drawing = draw(sequence, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Edge)));
    assert!(drawing.source.iter().any(|region| region.line == 3 && matches!(region.kind, SourceKind::Node)));
    let participant = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.shape, SourceShape::Box(_)))
        .expect("participant header region");
    assert_eq!(drawing.source_at(participant.bounds.center()).unwrap().line, 1);

    let decorated = draw(
        "sequenceDiagram\n    box Aqua Team\n        participant A\n        participant B\n    end\n    activate A\n    loop retry\n        A->>+B: first\n        alt ok\n            B-->>-B: reply\n        else fail\n            A->>B: retry\n        end\n    end\n    deactivate A\n",
        800.0,
    )
    .unwrap();
    let box_region = decorated
        .source
        .iter()
        .find(|region| region.line == 1 && region.kind == SourceKind::Group)
        .expect("sequence box region");
    assert_eq!(
        decorated
            .source_at(masonry::kurbo::Point::new(
                box_region.bounds.x0 + 4.0,
                box_region.bounds.y0 + 4.0
            ))
            .unwrap()
            .line,
        1
    );
    let frame_region = decorated
        .source
        .iter()
        .find(|region| region.line == 6 && region.kind == SourceKind::Group)
        .expect("loop frame region");
    assert_eq!(
        decorated
            .source_at(masonry::kurbo::Point::new(
                frame_region.bounds.x0 + 4.0,
                frame_region.bounds.y0 + 4.0
            ))
            .unwrap()
            .line,
        6
    );
    let divider = decorated
        .source
        .iter()
        .find(|region| region.line == 10 && region.kind == SourceKind::Group)
        .expect("alt divider region");
    assert_eq!(
        decorated.source_at(divider.bounds.center()).unwrap().line,
        10
    );
    let activation = decorated
        .source
        .iter()
        .find(|region| region.line == 5 && region.kind == SourceKind::Node)
        .expect("activation start region");
    assert_eq!(
        decorated.source_at(activation.bounds.center()).unwrap().line,
        5
    );
    assert!(
        decorated
            .source
            .iter()
            .any(|region| region.line == 14 && region.kind == SourceKind::Node),
        "activation end line maps to the same bar"
    );

    let kanban = "kanban\n    todo[To do]\n        [Card one]\n    done[Done]\n        [Card two]\n";
    let drawing = draw(kanban, 700.0).unwrap();
    let card = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && matches!(region.kind, SourceKind::Node))
        .expect("card region");
    assert_eq!(drawing.source_at(card.bounds.center()).unwrap().line, 2);

    let mindmap = "mindmap\n  root((Root))\n    Branch\n      Leaf\n";
    let drawing = draw(mindmap, 700.0).unwrap();
    let root = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("mindmap root region");
    assert_eq!(drawing.source_at(root.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Edge)));
}

#[test]
fn class_state_and_er_source_regions_map_both_ways() {
    let class = "classDiagram\n    class Animal {\n        +eat()\n    }\n    Animal <|-- Dog\n";
    let drawing = draw(class, 700.0).unwrap();
    let animal = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("class region");
    assert_eq!(drawing.source_at(animal.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 4 && matches!(region.kind, SourceKind::Edge)));

    let state = "stateDiagram-v2\n    state Active {\n        Idle --> Busy\n    }\n    [*] --> Active\n";
    let drawing = draw(state, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Node)));
    assert!(drawing.source.iter().any(|region| region.kind == SourceKind::Group));
    assert!(drawing.source.iter().any(|region| region.line == 4 && matches!(region.kind, SourceKind::Edge)));

    let er = "erDiagram\n    CUSTOMER {\n        string id\n    }\n    CUSTOMER ||--o{ ORDER : places\n";
    let drawing = draw(er, 700.0).unwrap();
    let customer = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("entity region");
    assert_eq!(drawing.source_at(customer.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 4 && matches!(region.kind, SourceKind::Edge)));
}

#[test]
fn requirement_c4_and_usecase_source_regions_map_both_ways() {
    let requirement = "requirementDiagram\n    requirement login {\n        id: 1\n    }\n    element app {\n        type: app\n    }\n    login - satisfies -> app\n";
    let drawing = draw(requirement, 700.0).unwrap();
    let login = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("requirement region");
    assert_eq!(drawing.source_at(login.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 7 && matches!(region.kind, SourceKind::Edge)));

    let c4 = "C4Context\n    Person(user, \"User\")\n    System_Boundary(b, \"Bank\") {\n        System(api, \"API\")\n    }\n    Rel(user, api, \"Calls\")\n";
    let drawing = draw(c4, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 1 && matches!(region.kind, SourceKind::Node)));
    assert!(drawing.source.iter().any(|region| region.kind == SourceKind::Group));
    assert!(drawing.source.iter().any(|region| region.line == 5 && matches!(region.kind, SourceKind::Edge)));

    let usecase = "usecase\n    actor User\n    systemBoundary Shop\n        Buy(Order)\n    end\n    User --> Buy\n";
    let drawing = draw(usecase, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 1 && matches!(region.kind, SourceKind::Node)));
    assert!(drawing.source.iter().any(|region| region.line == 3 && matches!(region.kind, SourceKind::Node)));
    assert!(drawing.source.iter().any(|region| region.line == 5 && matches!(region.kind, SourceKind::Edge)));
}

#[test]
fn chart_model_source_regions_map_both_ways() {
    let packet = "packet-beta\n    title Demo\n    0-7: \"Version\"\n    8-15: \"Length\"\n";
    let drawing = draw(packet, 700.0).unwrap();
    let cell = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && matches!(region.kind, SourceKind::Node))
        .expect("packet field region");
    assert_eq!(drawing.source_at(cell.bounds.center()).unwrap().line, 2);

    let quadrant = "quadrantChart\n    title Demo\n    x-axis Low --> High\n    Point A: [0.2, 0.8]\n    Point B: [0.7, 0.3]\n";
    let drawing = draw(quadrant, 700.0).unwrap();
    let point = drawing
        .source
        .iter()
        .find(|region| region.line == 3 && matches!(region.kind, SourceKind::Node))
        .expect("quadrant point region");
    assert_eq!(drawing.source_at(point.bounds.center()).unwrap().line, 3);

    let radar = "radar-beta\n    axis a[\"A\"], b[\"B\"], c[\"C\"]\n    curve c1[\"One\"]{a: 1, b: 2, c: 3}\n";
    let drawing = draw(radar, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Edge)));

    let timeline = "timeline\n    title Demo\n    section 2024\n        Q1 : Launch\n        Q2 : Growth\n";
    let drawing = draw(timeline, 700.0).unwrap();
    let card = drawing
        .source
        .iter()
        .find(|region| region.line == 3 && matches!(region.kind, SourceKind::Node))
        .expect("timeline card region");
    assert_eq!(drawing.source_at(card.bounds.center()).unwrap().line, 3);
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Group)));

    let journey = "journey\n    title Demo\n    section First\n        Open : 5: User\n        Browse : 3: User\n";
    let drawing = draw(journey, 700.0).unwrap();
    let card = drawing
        .source
        .iter()
        .find(|region| region.line == 3 && matches!(region.kind, SourceKind::Node))
        .expect("journey card region");
    assert_eq!(drawing.source_at(card.bounds.center()).unwrap().line, 3);
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Group)));

    let treemap = "treemap-beta\n    \"Root\": 10\n        \"Leaf\": 4\n";
    let drawing = draw(treemap, 700.0).unwrap();
    let leaf = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && matches!(region.kind, SourceKind::Node))
        .expect("treemap leaf region");
    assert_eq!(drawing.source_at(leaf.bounds.center()).unwrap().line, 2);
}

#[test]
fn architecture_gitgraph_gantt_event_source_regions_map_both_ways() {
    let architecture = "architecture-beta\n    group api(cloud)[API]\n    service db(database)[Database] in api\n    service server(server)[Server] in api\n    db:L -- R:server\n";
    let drawing = draw(architecture, 700.0).unwrap();
    let node = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && matches!(region.kind, SourceKind::Node))
        .expect("architecture node region");
    assert_eq!(drawing.source_at(node.bounds.center()).unwrap().line, 2);
    assert!(drawing.source.iter().any(|region| region.line == 4 && matches!(region.kind, SourceKind::Edge)));
    assert!(drawing.source.iter().any(|region| region.line == 1 && matches!(region.kind, SourceKind::Group)));

    let git = "gitGraph\n    commit id: \"init\"\n    branch develop\n    commit id: \"feature\"\n    checkout main\n    merge develop\n";
    let drawing = draw(git, 700.0).unwrap();
    let commit = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("git commit region");
    assert_eq!(drawing.source_at(commit.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Group)));

    let gantt = "gantt\n    title Demo\n    dateFormat YYYY-MM-DD\n    section Build\n    Task one :a1, 2026-01-01, 2d\n    Task two :a2, after a1, 2d\n";
    let drawing = draw(gantt, 700.0).unwrap();
    let task = drawing
        .source
        .iter()
        .find(|region| region.line == 4 && matches!(region.kind, SourceKind::Node))
        .expect("gantt task region");
    assert_eq!(drawing.source_at(task.bounds.center()).unwrap().line, 4);
    assert!(drawing.source.iter().any(|region| region.line == 3 && matches!(region.kind, SourceKind::Group)));

    let venn = "venn-beta\n    set A[\"Alpha\"]\n    text a1[\"Item\"]\n    set B[\"Beta\"]\n    union A,B[\"Both\"]\n    text ab[\"Shared\"]\n";
    let drawing = draw(venn, 700.0).unwrap();
    let circle = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("venn set region");
    assert_eq!(drawing.source_at(circle.bounds.center()).unwrap().line, 1);

    let fishbone = "ishikawa-beta\n    Event\n        Category\n            Cause\n";
    let drawing = draw(fishbone, 700.0).unwrap();
    let event = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("fishbone event region");
    assert_eq!(drawing.source_at(event.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 2));
    assert!(drawing.source.iter().any(|region| region.line == 3));

    let sankey = "sankey-beta\nA,B,10\nB,A,5\n";
    let drawing = draw(sankey, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 1 && matches!(region.kind, SourceKind::Node)));
    assert!(drawing.source.iter().any(|region| region.line == 1 && matches!(region.kind, SourceKind::Edge)));
    assert!(drawing.source.iter().any(|region| region.line == 2 && matches!(region.kind, SourceKind::Edge)));

    let event = "eventmodeling\n    tf 1 ui Cart { items }\n    tf 2 cmd Checkout { total }\n";
    let drawing = draw(event, 700.0).unwrap();
    let card = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && matches!(region.kind, SourceKind::Node))
        .expect("event frame region");
    assert_eq!(drawing.source_at(card.bounds.center()).unwrap().line, 1);
}

#[test]
fn data_agentflow_and_zenuml_source_regions_map_both_ways() {
    let yaml = "yaml\nservice:\n  name: api\n  ports:\n    - 80\n    - 443\n";
    let drawing = draw(yaml, 700.0).unwrap();
    for line in [2usize, 4, 5] {
        let row = drawing
            .source
            .iter()
            .find(|region| region.line == line && region.kind == SourceKind::Node)
            .unwrap_or_else(|| panic!("missing data row region on line {line}"));
        assert_eq!(drawing.source_at(row.bounds.center()).unwrap().line, line);
    }

    let agentflow = "agentflow TB\nflow reviewer[\"Review\"]\nchanges[\"Gather\"]@{ shape: input }\nchanges --> reviewer\nend\n";
    let drawing = draw(agentflow, 700.0).unwrap();
    assert!(drawing.source.iter().any(|region| region.line == 1 && region.kind == SourceKind::Group));
    let node = drawing
        .source
        .iter()
        .find(|region| region.line == 2 && region.kind == SourceKind::Node)
        .expect("agentflow node region");
    assert_eq!(drawing.source_at(node.bounds.center()).unwrap().line, 2);
    assert!(drawing.source.iter().any(|region| region.line == 3 && region.kind == SourceKind::Edge));

    let zenuml = "zenuml\n    @Actor Client\n    @Starter(Client)\n    Editor.save(note) {\n        result = Disk.write(note)\n        if(result.ok) {\n            Index.update(note)\n        } else {\n            return error\n        }\n    }\n";
    let drawing = draw(zenuml, 700.0).unwrap();
    let client = drawing
        .source
        .iter()
        .find(|region| region.line == 1 && region.kind == SourceKind::Node)
        .expect("zenuml participant region");
    assert_eq!(drawing.source_at(client.bounds.center()).unwrap().line, 1);
    assert!(drawing.source.iter().any(|region| region.line == 3 && region.kind == SourceKind::Edge));
    assert!(drawing.source.iter().any(|region| region.line == 5 && region.kind == SourceKind::Group));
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
    let bodies: Vec<String> = crate::ui::editor::slash::ALL
        .iter()
        .filter_map(|slash| slash.text().0.strip_prefix("```mermaid\n")?.strip_suffix("\n```").map(str::to_owned))
        .collect();
    assert_eq!(bodies.len(), 4, "{bodies:?}");
    for body in &bodies {
        let scene = milly_mermaid::parse(body).unwrap_or_else(|| panic!("not parsed: {body}"));
        assert!(!scene.family.is_empty());
        assert!(draw(body, 600.0).is_some(), "not drawn: {body}");
    }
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
        labels.iter().any(|(text, brush)| text == "0-15" && *brush == ON_FILL),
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

fn rotated_text_rect(anchor: masonry::kurbo::Point, offset: masonry::kurbo::Vec2, layout: &Layout<masonry::core::BrushIndex>, angle: f64) -> Rect {
    let (w, h) = (f64::from(layout.width()), f64::from(layout.height()));
    let (sin, cos) = angle.sin_cos();
    let corners = [
        masonry::kurbo::Point::new(offset.x, offset.y),
        masonry::kurbo::Point::new(offset.x + w, offset.y),
        masonry::kurbo::Point::new(offset.x + w, offset.y + h),
        masonry::kurbo::Point::new(offset.x, offset.y + h),
    ];
    let mut bounds: Option<Rect> = None;
    for corner in corners {
        let point = masonry::kurbo::Point::new(
            anchor.x + corner.x * cos - corner.y * sin,
            anchor.y + corner.x * sin + corner.y * cos,
        );
        bounds = Some(match bounds {
            Some(existing) => existing.union(Rect::new(point.x, point.y, point.x, point.y)),
            None => Rect::new(point.x, point.y, point.x, point.y),
        });
    }
    bounds.unwrap_or(Rect::ZERO)
}

fn text_rects(drawing: &Drawing) -> Vec<(Rect, String)> {
    drawing
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Text(at, layout, text) => Some((Rect::from_origin_size(*at, (f64::from(layout.width()), f64::from(layout.height()))), text.clone())),
            Item::RotatedText(anchor, offset, layout, text, angle) => Some((rotated_text_rect(*anchor, *offset, layout, *angle), text.clone())),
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
fn gitgraph_commit_labels_rotate_unless_disabled() {
    let source = "gitGraph LR:\n    commit id: \"feat(api): rotate label\"\n";
    let rotated = draw(source, 700.0).unwrap();
    assert!(
        rotated.items.iter().any(|item| matches!(
            item,
            Item::RotatedText(_, _, _, _, angle)
                if (*angle + std::f64::consts::FRAC_PI_4).abs() < 1e-6
        )),
        "default rotateCommitLabel paints rotated commit text"
    );
    let flat = draw(
        "---\nconfig:\n  gitGraph:\n    rotateCommitLabel: false\n---\ngitGraph LR:\n    commit id: \"flat\"\n",
        700.0,
    )
    .unwrap();
    assert!(
        !flat
            .items
            .iter()
            .any(|item| matches!(item, Item::RotatedText(..))),
        "rotateCommitLabel false keeps labels horizontal"
    );
    assert!(
        flat.items
            .iter()
            .any(|item| matches!(item, Item::Text(_, _, text) if text == "flat"))
    );
}

#[test]
fn wardley_trend_indicator_paints_dashed_success_arrow() {
    let drawing = draw(
        "wardley-beta\ncomponent API [0.55, 0.60]\nAPI -.- (0.80, 0.70)\n",
        700.0,
    )
    .unwrap();
    use crate::ui::editor::embed::panel::Tone as Hue;
    use crate::ui::editor::embed::shade::{Look, Shade};
    assert!(
        drawing.items.iter().any(|item| matches!(
            item,
            Item::Path(_, Paint::Shade(Shade { hue: Hue::Success, look: Look::Line(None), .. }), Some(_))
        )),
        "trend indicator should draw with the shared success hue"
    );
}

#[test]
fn class_composition_uses_filled_diamond_marker() {
    let drawing = draw(
        "classDiagram\n    class Service\n    class Repo\n    Service *-- Repo : owns\n",
        700.0,
    )
    .unwrap();
    use super::super::shade::Look;
    assert!(
        drawing.items.iter().any(|item| match item {
            Item::Path(path, Paint::Shade(shade), None) if shade.look == Look::Tip => path
                .elements()
                .iter()
                .filter(|element| matches!(element, masonry::kurbo::PathEl::LineTo(_)))
                .count()
                >= 3,
            _ => false,
        }),
        "class composition should paint a filled diamond marker"
    );
}

#[test]
fn c4_relation_style_overrides_reach_native_stroke_and_label_ink() {
    let source = "C4Context\n    Person(user, \"User\", \"Writes\")\n    System(app, \"App\", \"Runs\")\n    Rel(user, app, \"Uses\")\n    UpdateRelStyle(user, app, $textColor=\"#00aa00\", $lineColor=\"#ff0000\", $offsetX=\"10\", $offsetY=\"-5\")\n";
    let mut labels = Vec::new();
    let drawing = mermaid(source, 800.0, false, &mut |spec| {
        labels.push((spec.text.to_owned(), spec.brush.clone()));
        Layout::default()
    })
    .unwrap();
    use crate::ui::editor::embed::panel::Tone as Hue;
    use crate::ui::editor::embed::shade::Look;
    assert!(
        drawing.items.iter().any(|item| matches!(
            item,
            Item::Path(_, Paint::Shade(shade), Some(_))
                if shade.hue == Hue::Danger && matches!(shade.look, Look::Line(None))
        )),
        "UpdateRelStyle lineColor selects the semantic hue for the relation stroke"
    );
    assert!(
        labels
            .iter()
            .any(|(text, brush)| text == "Uses" && *brush == super::super::tone::ink(Hue::Success)),
        "UpdateRelStyle textColor selects the semantic ink for the relation label: {labels:?}"
    );
}

#[test]
fn gantt_today_marker_is_painted_unless_disabled() {
    let source = "gantt\n    dateFormat YYYY-MM-DD\n    Today window :a1, 2020-01-01, 2099-01-01\n";
    let disabled = "gantt\n    dateFormat YYYY-MM-DD\n    todayMarker off\n    Today window :a1, 2020-01-01, 2099-01-01\n";
    let paths = |drawing: &Drawing| {
        drawing
            .items
            .iter()
            .filter(|item| matches!(item, Item::Path(..)))
            .count()
    };
    let with_today = draw(source, 800.0).unwrap();
    let without_today = draw(disabled, 800.0).unwrap();
    assert!(
        paths(&with_today) > paths(&without_today),
        "today marker should add a line path: {} vs {}",
        paths(&with_today),
        paths(&without_today)
    );
}

#[test]
fn xychart_label_rotation_reaches_rotated_native_text() {
    let source = "---\nconfig:\n  xyChart:\n    xAxis:\n      labelRotation: -45\n---\nxychart-beta\n    title \"Sales\"\n    x-axis [January, February]\n    y-axis 0 --> 10\n    bar [3, 7]";
    let drawing = draw(source, 700.0).unwrap();
    assert!(
        drawing.items.iter().any(|item| matches!(
            item,
            Item::RotatedText(_, _, _, _, angle)
                if (*angle + std::f64::consts::FRAC_PI_4).abs() < 1e-6
        )),
        "rotated x-axis labels must paint as rotated text"
    );
    assert!(
        drawing
            .items
            .iter()
            .any(|item| matches!(item, Item::Text(_, _, text) if text == "Sales")),
        "chart title stays horizontal"
    );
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
fn journey_wraps_long_tasks_and_keeps_actor_labels() {
    let source = "journey\n section ????? ??????? ???????? ??????\n ????? ??????? ???????? ?????? ??????? ?? ?????????? ? ????? ????????: 4: A, B, C, D, E, F\n Short: 2: A";
    let drawing = draw(source, 420.0).unwrap();
    let texts: Vec<String> = text_rects(&drawing).into_iter().map(|(_, text)| text).collect();
    assert!(
        texts.iter().any(|text| text.contains("????? ??????? ????????")),
        "long journey task is rendered: {texts:?}"
    );
    assert!(texts.iter().any(|text| text == "Short"));
    assert!(texts.iter().any(|text| text == "A"), "actor legend keeps actors: {texts:?}");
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
        let drawing = super::mermaid(source, 700.0, false, &mut make).unwrap_or_else(|| panic!("gallery diagram did not draw: {head}"));
        let limit = drawing.width.max(700.0);
        for item in &drawing.items {
            let (rect, text) = match item {
                Item::Text(at, layout, text) => (
                    Rect::from_origin_size(*at, (f64::from(layout.width()), f64::from(layout.height()))),
                    text,
                ),
                Item::RotatedText(anchor, offset, layout, text, angle) => {
                    (rotated_text_rect(*anchor, *offset, layout, *angle), text)
                }
                _ => continue,
            };
            assert!(rect.x0 >= -1.0 && rect.x1 <= limit + 1.0, "{head}: label {text:?} leaves card horizontally: {rect:?} width={limit}");
            assert!(rect.y0 >= -1.0 && rect.y1 <= drawing.height + 1.0, "{head}: label {text:?} leaves card vertically: {rect:?} height={}", drawing.height);
        }
    }
}

fn collect_text_items(items: &[Item], out: &mut Vec<(Rect, String)>) {
    for item in items {
        match item {
            Item::Text(at, layout, text) => out.push((Rect::from_origin_size(*at, (f64::from(layout.width()), f64::from(layout.height()))), text.clone())),
            Item::RotatedText(anchor, offset, layout, text, angle) => out.push((rotated_text_rect(*anchor, *offset, layout, *angle), text.clone())),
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
        let drawing = super::mermaid(source, 700.0, false, &mut make).unwrap_or_else(|| panic!("gallery diagram did not draw: {head}"));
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
        let drawing = super::mermaid(block, 700.0, false, &mut make)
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
fn next_engine_directly_handles_every_parsed_gallery_official_and_corpus_block() {
    let _theme = crate::ui::theme::test_lock();
    let cases = include_str!("../../../../../testdata/mermaid-cases.md");
    let figma = include_str!("../../../../../testdata/mermaid-figma.md");
    let mut make = crate::ui::editor::document::real_layout();
    let mut parsed = 0usize;
    let mut unparsed = 0usize;
    let sources = gallery_blocks()
        .into_iter()
        .chain(official_blocks().into_iter().map(|(block, _)| block))
        .chain(cases.split("```mermaid").skip(1).filter_map(|body| body.find("```").map(|end| body[..end].trim())))
        .chain(figma.split("```mermaid").skip(1).filter_map(|body| body.find("```").map(|end| body[..end].trim())));
    for source in sources {
        let head = source.lines().next().unwrap_or_default();
        let scene = milly_mermaid::parse(source);
        let drawing = super::mermaid(source, 700.0, false, &mut make);
        match scene {
            Some(scene) => {
                parsed += 1;
                assert!(
                    drawing.is_some(),
                    "Mermaid parsed {:?} ({head}) but the native adapter returned None",
                    scene.family
                );
            }
            None => {
                unparsed += 1;
                assert!(
                    drawing.is_none(),
                    "the renderer claimed an unsupported/invalid block ({head})"
                );
            }
        }
    }
    assert!(parsed >= 50, "expected broad Mermaid corpus coverage, got {parsed}");
    assert!(
        unparsed <= 20,
        "unexpected growth in unsupported/invalid corpus blocks, got {unparsed}"
    );
}

#[test]
fn next_engine_renders_every_official_family_with_real_labels() {
    let mut make = crate::ui::editor::document::real_layout();
    for (block, expects) in official_blocks() {
        let family = block.lines().find_map(|line| line.trim().strip_prefix("%% family:")).map(str::trim).unwrap_or("unknown");
        let drawing = super::mermaid(block, 700.0, false, &mut make).unwrap_or_else(|| panic!("Next failed {family}"));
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
    let drawing = super::mermaid(source, 700.0, false, &mut make).expect("Next flowchart");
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
    let drawing = super::mermaid(source, 700.0, false, &mut make).expect("Next tree view");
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
fn flowchart_named_text_and_triangle_shapes_paint_in_native() {
    let drawing = draw(
        "flowchart LR\n    T@{ shape: text, label: \"Plain\" }\n    X@{ shape: tri, label: \"Tri\" }\n    T --> X\n",
        700.0,
    )
    .unwrap();
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let labels: Vec<&str> = texts.iter().map(|(_, text)| text.as_str()).collect();
    assert!(labels.contains(&"Plain"), "{labels:?}");
    assert!(labels.contains(&"Tri"), "{labels:?}");
    assert!(count_paths(&drawing.items) >= 4, "text block, triangle and edge paint");
}

#[test]
fn flowchart_style_and_link_style_paint_use_resolved_hues() {
    let drawing = draw(
        "flowchart LR\n    A[One] --> B[Two] --> C[Three]\n    classDef hot fill:#f80,stroke:#c33\n    class A hot\n    style B stroke:#16a34a\n    linkStyle 0 stroke:#f80\n",
        900.0,
    )
    .unwrap();
    use crate::ui::editor::embed::panel::Tone as Hue;
    use crate::ui::editor::embed::shade::{Look, Shade};
    let has_stroke = |hue: Hue| {
        drawing.items.iter().any(|item| {
            matches!(
                item,
                Item::Path(_, Paint::Shade(Shade { hue: found, look: Look::Line(None), .. }), _)
                    if *found == hue
            ) || matches!(
                item,
                Item::Path(_, Paint::Shade(Shade { hue: found, rim: true, .. }), Some(_))
                    if *found == hue
            )
        })
    };
    assert!(has_stroke(Hue::Danger), "class stroke should use danger hue");
    assert!(has_stroke(Hue::Success), "direct style stroke should use success hue");
    assert!(has_stroke(Hue::Warning), "linkStyle stroke should use warning hue");
}

#[test]
fn flowchart_subgraph_direction_reaches_native_layout() {
    let drawing = draw(
        "flowchart LR\n    subgraph vertical\n        direction TB\n        Top[Top] --> Bottom[Bottom]\n    end\n",
        700.0,
    )
    .unwrap();
    let mut texts = Vec::new();
    collect_text_items(&drawing.items, &mut texts);
    let center_y = |label: &str| {
        texts
            .iter()
            .find(|(_, text)| text == label)
            .map(|(rect, _)| (rect.y0 + rect.y1) / 2.0)
            .unwrap_or_else(|| panic!("missing label {label}"))
    };
    assert!(
        center_y("Bottom") > center_y("Top") + 8.0,
        "TB subgraph should place Bottom under Top in native paint"
    );
}

#[test]
fn flowchart_min_length_links_reserve_extra_rank_in_native_layout() {
    let short = draw(
        "flowchart TD\n    A[One] --> B[Two]\n    B --> C[Three]\n    A --> C\n",
        700.0,
    )
    .unwrap();
    let long = draw(
        "flowchart TD\n    A[One] --> B[Two]\n    B --> C[Three]\n    A ----> C\n",
        700.0,
    )
    .unwrap();
    assert!(
        long.height > short.height,
        "extra-dash link should make the native flowchart taller: short={} long={}",
        short.height,
        long.height
    );
}

#[test]
fn treeview_row_indent_and_line_thickness_reach_native_paint() {
    let base = draw("treeView\n    root/\n        child.rs\n", 700.0).unwrap();
    let configured = draw(
        "---\nconfig:\n  treeView:\n    rowIndent: 80\n    lineThickness: 3\n---\ntreeView\n    root/\n        child.rs\n",
        700.0,
    )
    .unwrap();
    let label_x = |drawing: &Drawing| {
        let mut texts = Vec::new();
        collect_text_items(&drawing.items, &mut texts);
        texts
            .iter()
            .find(|(_, text)| text == "child.rs")
            .map(|(rect, _)| rect.x0)
            .expect("child label")
    };
    assert!(
        label_x(&configured) > label_x(&base) + 20.0,
        "rowIndent should push nested native tree rows right"
    );
    assert!(
        configured.items.iter().any(|item| matches!(
            item,
            Item::Path(_, _, Some(stroke)) if stroke.width >= 3.0
        )),
        "lineThickness should thicken native tree connector strokes"
    );
}

#[test]
fn next_engine_renders_cynefin_framework_domains_items_and_transitions_with_real_fonts() {
    let source = "---\ntitle: Разбор инцидента\n---\ncynefin\ncomplex\n  \"Найти причину\"\n  \"Эксперимент\"\ncomplicated\n  \"Анализ данных\"\nclear\n  \"Перезапуск\"\nchaotic\n  \"Вызвать дежурного\"\nconfusion\n  \"Неизвестный сбой\"\ncomplex --> complicated : \"Паттерн\"\nclear --> chaotic : \"Самоуспокоенность\"\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::mermaid(source, 800.0, false, &mut make).expect("Next cynefin");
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
    let drawing = super::mermaid(source, 800.0, false, &mut make).expect("Next cynefin");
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
        let drawing = super::mermaid(source, 800.0, false, &mut make)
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
        let drawing = super::mermaid(source, 800.0, false, &mut make)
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
fn usecase_style_and_class_paint_use_resolved_token_hues() {
    let drawing = draw(
        "usecase\nactor Star(\"Star\")\nCheckout(\"Checkout\")\nsystemBoundary Sys\n  Inside(\"Inside\")\nend\njson Data@{ \"a\": 1 }:::data\nclassDef critical stroke:#c33\nclassDef data fill:#f80,stroke:#c33\nclass Checkout critical\nstyle Star fill:#f80,stroke:#16a34a\nstyle Sys fill:#00f,stroke:#f80\n",
        900.0,
    )
    .unwrap();
    use crate::ui::editor::embed::panel::Tone as Hue;
    use crate::ui::editor::embed::shade::{Look, Shade};
    let has_stroke = |hue: Hue| {
        drawing.items.iter().any(|item| {
            matches!(
                item,
                Item::Path(_, Paint::Shade(Shade { hue: found, look: Look::Line(None), .. }), _)
                    if *found == hue
            )
        })
    };
    assert!(has_stroke(Hue::Success), "actor style stroke should use success hue");
    assert!(has_stroke(Hue::Danger), "class stroke should use danger hue");
    assert!(has_stroke(Hue::Warning), "boundary style stroke should use warning hue");
}

#[test]
fn event_modeling_swimlane_layout_rotates_lane_headers() {
    let drawing = draw(
        "---\nconfig:\n  layout: swimlane\n---\neventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem\ntf 03 evt ItemAdded\n",
        700.0,
    )
    .unwrap();
    assert!(
        drawing.items.iter().any(|item| matches!(
            item,
            Item::RotatedText(_, _, _, text, angle)
                if text == "UI / Automation"
                    && (*angle + std::f64::consts::FRAC_PI_2).abs() < 1e-6
        )),
        "swimlane layout should rotate lane headers vertically"
    );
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
        let drawing = super::mermaid(source, 900.0, false, &mut make)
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
    let drawing = super::mermaid(source, 900.0, false, &mut make).expect("Next wardley");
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
    let drawing = super::mermaid(source, 800.0, false, &mut make).expect("Next venn");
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
    let drawing = super::mermaid(source, 1000.0, false, &mut make).expect("Next ishikawa");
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
    let drawing = super::mermaid(source, 1200.0, false, &mut make).expect("Next usecase");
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
fn next_engine_paints_usecase_icon_actor_builtin_glyph() {
    let mut make = crate::ui::editor::document::real_layout();
    let builtin = super::mermaid(
        "usecase\nactor Icon(\"Icon\")@{ icon: \"fa:user\" }\n",
        400.0,
        false,
        &mut make,
    )
    .expect("Next usecase icon actor");
    let fallback = super::mermaid(
        "usecase\nactor Icon(\"Icon\")@{ icon: \"custom:thing\" }\n",
        400.0,
        false,
        &mut make,
    )
    .expect("Next usecase external icon actor");
    assert!(
        count_paths(&builtin.items) > count_paths(&fallback.items),
        "built-in icon actor paints its glyph inside the frame"
    );
}

#[test]
fn next_engine_renders_swimlane_lanes_and_handoffs_with_real_fonts() {
    let source = "---\ntitle: \"Support flow\"\n---\nswimlane LR\n  accTitle: Escalation\n  subgraph Customer\n    request[Request service]\n    receive[Receive update]\n  end\n  subgraph Support\n    triage[Triage request]\n    answer[Send answer]\n  end\n  subgraph Engineering\n    investigate[Investigate issue]\n    fix[Prepare fix]\n  end\n  request --> triage\n  triage -->|Known issue| answer\n  triage -->|Needs code change| investigate\n  investigate --> fix --> answer\n  answer --> receive\n";
    let mut make = crate::ui::editor::document::real_layout();
    let drawing = super::mermaid(source, 1200.0, false, &mut make).expect("Next swimlane");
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

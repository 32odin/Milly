use super::*;

type Sink<'a> = &'a dyn Fn(&str, &[u8]);

fn bench_theme() -> String {
    std::env::var("AQUILUM_BENCH_THEME").unwrap_or_else(|_| "dark".into())
}

fn emit(h: &mut Harness, width: u16, height: u16, scale: f64, name: &str, sink: Sink<'_>) {
    let (layers, _) = h.root.redraw();
    let mut renderer = crate::render::Renderer::new(2);
    renderer.render(&layers, width, height, scale, theme::background()).unwrap();
    sink(name, &renderer.png());
}

fn render_chrome(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let note = h.vault_root().join("Заметка.md");
    std::fs::write(&note, "# Текст заметки\n\n## Второй абзац\n\nОбычный текст.").unwrap();
    h.open(note);
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    h.root.handle_text_event(masonry::core::TextEvent::WindowFocusChange(true));
    h.root.focus_on(h.app.editor_id());
    h.key(Key::Named(NamedKey::End), Modifiers::empty());
    let focus_end = |h: &mut Harness| {
        h.root.handle_text_event(masonry::core::TextEvent::WindowFocusChange(true));
        h.root.focus_on(h.app.editor_id());
        h.key(Key::Named(NamedKey::End), Modifiers::empty());
    };
    emit(&mut h, w, hh, scale, "normal.png", sink);
    h.app.toggle_focus_mode(&mut h.root);
    h.settle();
    focus_end(&mut h);
    emit(&mut h, w, hh, scale, "focus.png", sink);
    h.app.toggle_focus_mode(&mut h.root);
    h.settle();
    focus_end(&mut h);
    emit(&mut h, w, hh, scale, "after.png", sink);
}

fn render_tree_toolbar(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let root = h.vault_root();
    let folder = root.join("Проекты");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("План.md"), "").unwrap();
    std::fs::write(root.join("Идеи.md"), "").unwrap();
    h.app.tree.paths_changed(&mut h.root, &[folder.clone(), root.join("Идеи.md")]);
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    emit(&mut h, w, hh, scale, "tree-toolbar.png", sink);
    let [_, _, sort, _] = h.app.tree.toolbar_ids().unwrap();
    h.app.open_sort_menu(&mut h.root, sort);
    emit(&mut h, w, hh, scale, "tree-sort-menu.png", sink);
}

fn render_settings_shortcuts(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    h.app.interface.set_settings_section("shortcuts");
    h.app.open_settings(&mut h.root);
    for _ in 0..30 {
        h.root.handle_window_event(masonry::core::WindowEvent::AnimFrame(std::time::Duration::from_millis(16)));
        h.deliver();
    }
    emit(&mut h, w, hh, scale, "settings-shortcuts.png", sink);
}

fn render_search_footer(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    h.app.open_search(&mut h.root);
    emit(&mut h, w, hh, scale, "search-footer.png", sink);
}

fn render_whats_new(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    h.app.open_whats_new(&mut h.root);
    h.settle();
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    emit(&mut h, w, hh, scale, "whats-new.png", sink);
}

fn render_phone_capsule(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let (w, hh) = ((360.0 * scale) as u16, (640.0 * scale) as u16);
    h.root.handle_window_event(masonry::core::WindowEvent::Resize(PhysicalSize::new(u32::from(w), u32::from(hh))));
    h.app.window_resized(&mut h.root, Size::new(360.0, 640.0));
    h.settle();
    let note = h.vault_root().join("Пример.md");
    std::fs::write(&note, "# Пример\n\nТекст заметки\n").unwrap();
    h.open(note);
    h.settle();
    h.root.handle_text_event(masonry::core::TextEvent::WindowFocusChange(true));
    h.root.focus_on(h.app.editor_id());
    emit(&mut h, w, hh, scale, "phone-capsule.png", sink);
}

fn render_markdown(mode: &str, sink: Sink<'_>) {
    let scale = 1.75;
    let mut h = Harness::with_snapshot_theme(mode, scale);
    let note = h.vault_root().join("Разметка.md");
    let body = "# Заголовок первого уровня
## Второй уровень
### Третий
Обычный текст с *курсивом*, **жирным**, ~~зачёркнутым~~ и `кодом в строке`, а ещё [ссылка](https://example.com) и [[a|алиас]].

- Пункт списка, достаточно длинный, чтобы перенестись на вторую строку и показать висячий отступ под текстом пункта
	- Вложенный пункт
- [ ] Задача
- [x] Готовая задача
1. Первый
2. Второй

> Цитата в две строки, длинная настолько, чтобы перенестись и показать отступ после полосы
> Вторая строка цитаты

---

```rust
fn main() {
    println!(\"привет\");
}
```
Конец";
    std::fs::write(&note, body).unwrap();
    h.open(note);
    let (w, hh) = ((f64::from(W) * scale) as u16, (f64::from(H) * scale) as u16);
    emit(&mut h, w, hh, scale, "markdown.png", sink);
    h.root.handle_text_event(masonry::core::TextEvent::WindowFocusChange(true));
    h.root.focus_on(h.app.editor_id());
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.key(Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.key(Key::Named(NamedKey::End), Modifiers::empty());
    emit(&mut h, w, hh, scale, "markdown-caret.png", sink);
    h.key(Key::Named(NamedKey::End), crate::test_dir::command());
    emit(&mut h, w, hh, scale, "markdown-end.png", sink);
}

#[test]
#[ignore]
fn chrome_snapshots() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    render_chrome(&bench_theme(), &|name, png| std::fs::write(out.join(name), png).unwrap());
}

#[test]
#[ignore]
fn tree_toolbar_snapshot() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    render_tree_toolbar(&bench_theme(), &|name, png| std::fs::write(out.join(name), png).unwrap());
}

#[test]
#[ignore]
fn hotkeys_snapshot() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    let mode = bench_theme();
    render_settings_shortcuts(&mode, &|name, png| std::fs::write(out.join(name), png).unwrap());
    render_search_footer(&mode, &|name, png| std::fs::write(out.join(name), png).unwrap());
}

#[test]
#[ignore]
fn markdown_snapshot() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    render_markdown(&bench_theme(), &|name, png| std::fs::write(out.join(name), png).unwrap());
}

#[test]
#[ignore = "visual regression; run in CI or with AQUILUM_VISUAL_UPDATE=1"]
fn visual_regression() {
    use std::cell::RefCell;
    let run = RefCell::new(crate::ui::snapshot::VisualRegression::start());
    {
        let sink = |name: &str, png: &[u8]| run.borrow_mut().record(name, png);
        crate::ui::snapshot::render_gallery(&sink);
        for mode in ["dark", "light"] {
            let named = |name: &str, png: &[u8]| run.borrow_mut().record(&format!("screen-{mode}-{name}"), png);
            render_chrome(mode, &named);
            render_tree_toolbar(mode, &named);
            render_settings_shortcuts(mode, &named);
            render_search_footer(mode, &named);
            render_markdown(mode, &named);
            render_whats_new(mode, &named);
            render_phone_capsule(mode, &named);
        }
    }
    run.into_inner().finish();
}

#[test]
#[ignore]
fn note_snapshot() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    let note = std::path::PathBuf::from(std::env::var("AQ_NOTE").unwrap());
    let vault = std::path::PathBuf::from(std::env::var("AQ_VAULT").unwrap());
    let scale = 1.75;
    let mut h = Harness::with(Some(&vault), scale);
    h.open(note);
    let _ = h.root.redraw();
    for _ in 0..200 {
        std::thread::sleep(std::time::Duration::from_millis(50));
        h.app.on_core_events(&mut h.root);
        let _ = h.root.redraw();
    }
    let size = h.root.size();
    let (w, hh) = (size.width as u16, size.height as u16);
    let editor = h.app.editor_id().unwrap();
    let carets = std::env::var("AQ_CARET").unwrap_or_default();
    for (i, needle) in std::iter::once("").chain(carets.split('|').filter(|s| !s.is_empty())).enumerate() {
        if !needle.is_empty() {
            let text = h.root.get_widget(editor).and_then(|w| w.downcast::<crate::ui::editor::TextEditor>()).unwrap().inner().text();
            let at = text.find(needle).unwrap_or(0);
            h.root.handle_text_event(masonry::core::TextEvent::WindowFocusChange(true));
            h.root.focus_on(Some(editor));
            h.root.edit_widget(editor, |mut w| crate::ui::editor::TextEditor::select_byte_range(&mut w.downcast(), at, at));
        }
        if let Some(dy) = std::env::var("AQ_SCROLL").ok().and_then(|v| v.parse::<f64>().ok()).filter(|_| i > 0) {
            use masonry::core::{PointerScrollEvent, ScrollDelta};
            let state = pointer_at(f64::from(w) / 2.0, f64::from(hh) / 2.0, scale);
            h.root.handle_pointer_event(PointerEvent::Scroll(PointerScrollEvent { pointer: MOUSE, delta: ScrollDelta::PixelDelta(PhysicalPosition::new(0.0, -dy)), state }));
            h.deliver();
        }
        if let Some((x, y)) = std::env::var("AQ_HOVER").ok().and_then(|v| v.split_once(',').map(|(x, y)| (x.parse::<f64>().unwrap(), y.parse::<f64>().unwrap()))) {
            let state = pointer_at(x, y, scale);
            h.root.handle_pointer_event(moved(MOUSE, state));
        }
        let (layers, _) = h.root.redraw();
        let mut r = crate::render::Renderer::new(2);
        r.render(&layers, w, hh, scale, theme::background()).unwrap();
        std::fs::write(out.join(format!("note-{i}.png")), r.png()).unwrap();
    }
}

fn comparison_crop(png: &[u8], width: u32, height: u32) -> image::RgbaImage {
    let shot = image::load_from_memory(png).expect("frame png");
    let left = if width < 600 { 0 } else { 680 };
    let top = 480;
    let crop_w = (width * 2 - left).min(1320);
    let crop_h = (height * 2).saturating_sub(top).max(1);
    let cropped = shot.crop_imm(left, top, crop_w, crop_h).to_rgba8();
    // Trim the empty page below the diagram card, ignoring the bottom word counter.
    let bg = *cropped.get_pixel(0, 0);
    let limit = cropped.height().saturating_sub(110);
    let mut last = 0;
    for y in 0..limit {
        let hit = (0..cropped.width()).step_by(4).any(|x| {
            let p = cropped.get_pixel(x, y);
            u32::from(p[0].abs_diff(bg[0])) + u32::from(p[1].abs_diff(bg[1])) + u32::from(p[2].abs_diff(bg[2])) > 6
        });
        if hit {
            last = y;
        }
    }
    let trimmed_h = (last + 28).clamp(240, cropped.height());
    image::imageops::crop_imm(&cropped, 0, 0, cropped.width(), trimmed_h).to_image()
}

#[test]
#[ignore]
fn mermaid_engine_compare() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").expect("AQ_OUT is the comparison output folder"));
    std::fs::create_dir_all(&out).unwrap();
    let cases = [
        (
            "flowchart-decision",
            "Flowchart TD — выбор и ветви",
            "flowchart TD\n    A[Начало] --> B{Выбор?}\n    B -->|Да| C[Первый путь]\n    B -->|Нет| D[Второй путь]\n    C --> E[Конец]\n    D --> E",
            "https://mermaid.ai/open-source/syntax/flowchart.html",
        ),
        (
            "flowchart-subgraph",
            "Flowchart LR — subgraph",
            "flowchart LR\n    subgraph Group\n        One[\"Первый\"] --> Two[\"Второй\"]\n    end\n    Two --> Three[\"Результат\"]",
            "https://mermaid.ai/open-source/syntax/flowchart.html",
        ),
        (
            "flowchart-shapes",
            "Flowchart — формы и рёбра",
            "flowchart LR\n    Start([Старт]) --> Check{Готово?}\n    Check -.->|Позже| Wait([Ожидание])\n    Check ==>|Сейчас| Done((Готово))\n    Wait --> Done",
            "https://mermaid.ai/open-source/syntax/flowchart.html",
        ),
        (
            "swimlane-handoffs",
            "Swimlanes TB — дорожки и передачи",
            "swimlane TB\n  subgraph Customer\n    request[Открыть запрос]\n    receive[Получить ответ]\n  end\n  subgraph Support\n    triage[Разобрать запрос]\n    answer[Ответить]\n  end\n  subgraph Engineering\n    investigate[Найти причину]\n    fix[Подготовить исправление]\n  end\n  request --> triage\n  triage -->|Известно| answer\n  triage -->|Нужен код| investigate\n  investigate --> fix\n  fix --> answer\n  answer --> receive",
            "https://mermaid.ai/open-source/syntax/swimlanes.html",
        ),
        (
            "treeview-project",
            "TreeView — папки, файлы и аннотации",
            "---\ntitle: Структура проекта\nconfig:\n  treeView:\n    showIcons: true\n---\ntreeView\n├── src/\n│   ├── main.rs :::highlight icon(logos:rust) ## точка входа\n│   └── view.rs ## отрисовка\n├── Cargo.toml\n└── README.md ## описание проекта",
            "https://mermaid.ai/open-source/syntax/treeView.html",
        ),
        (
            "usecase-ordering",
            "Use Case — актор, граница и include",
            "---\ntitle: Оформление заказа\n---\nusecase\ndirection LR\nactor Customer(\"Покупатель\")\nsystemBoundary ordering[\"Оформление заказа\"]@{ type: package }\n  Checkout(\"Оформить\")\n  Payment(\"Оплатить\")\nend\nnote for Checkout \"Проверка корзины\"\nCustomer --> Checkout\nCheckout ..> : include Payment",
            "https://mermaid.ai/open-source/syntax/usecase.html",
        ),
        (
            "ishikawa-photo",
            "Ishikawa — причины размытого фото",
            "---\ntitle: Причины размытого фото\n---\nishikawa\n    Размытое фото\n    Процесс\n        Фокус\n        Выдержка\n    Пользователь\n        Дрожь\n    Техника\n        Объектив",
            "https://mermaid.ai/open-source/syntax/ishikawa.html",
        ),
        (
            "venn-teams",
            "Venn — пересечение команд",
            "---\ntitle: Пересечение команд\n---\nvenn\n  set Frontend[\"Frontend\"]\n    text F1[\"React\"]\n  set Backend[\"Backend\"]\n    text B1[\"API\"]\n  union Frontend,Backend[\"Общее API\"]",
            "https://mermaid.ai/open-source/syntax/venn.html",
        ),
        (
            "wardley-tea",
            "Wardley — цепочка ценности",
            "---\ntitle: Стратегия чайной\n---\nwardley\nsize [1100, 700]\nanchor Business [0.92, 0.78]\ncomponent \"Чай\" [0.78, 0.62] (buy)\ncomponent \"Кипяток\" [0.62, 0.48]\ncomponent \"Электричество\" [0.35, 0.82] (market)\nBusiness -> \"Чай\"\n\"Чай\" -> \"Кипяток\"\n\"Кипяток\" -> \"Электричество\"\nevolve \"Кипяток\" 0.68\nnote \"Стандартизация ускоряет эволюцию\" [0.18, 0.30]",
            "https://mermaid.ai/open-source/syntax/wardley.html",
        ),
        (
            "cynefin-incident",
            "Cynefin — разбор инцидента",
            "---\ntitle: Разбор инцидента\n---\ncynefin\ncomplex\n  \"Найти причину\"\n  \"Эксперимент\"\ncomplicated\n  \"Анализ данных\"\nclear\n  \"Перезапуск\"\nchaotic\n  \"Вызвать дежурного\"\nconfusion\n  \"Неизвестный сбой\"\ncomplex --> complicated : \"Паттерн\"\nclear --> chaotic : \"Самоуспокоенность\"",
            "https://mermaid.ai/open-source/syntax/cynefin.html",
        ),
        (
            "railroad-ebnf",
            "Railroad EBNF — необязательный знак",
            "railroad-ebnf\ntitle \"Optional Sign\"\nsign = \"+\" | \"-\" ;\nnumber = sign? digit+ ;\ndigit = \"0\" | \"1\" ;",
            "https://mermaid.ai/open-source/syntax/railroad.html",
        ),
        (
            "agentflow-review",
            "Agentflow — проверка изменений",
            "agentflow TB\n  check[\"Tests pass?\"]@{ shape: decision }\n  ship[\"Ship it\"]@{ shape: action }\n  fix[\"Fix the build\"]@{ shape: task }\n  logs[\"Build logs\"]@{ shape: refdoc }\n  check -- yes --> ship\n  check -- no --> fix\n  fix --x check\n  fix -.- logs",
            "https://mermaid.ai/open-source/syntax/agentflow.html",
        ),
        (
            "agentflow-coffee",
            "Agentflow — Coffee Team",
            "agentflow TB\n  connector llm[\"LLM API\"]\n  llm@{ protocol: \"http\", endpoint: \"https://api.example.com/chat\" }\n  flow coffee_team[\"Coffee Team\"]\n    city[\"city\"]@{ shape: input, value: \"Stockholm\" }\n    flow researcher[\"Researcher\"]\n      research[\"research_location\"]@{ shape: tool, params: \"city :: String\", returns: \"Report\" }\n      write[\"write_copy\"]@{ shape: tool, connectorRef: \"llm.chat\", returns: \"CoffeeCopy\" }\n      city --> research --> write\n    end\n    researcher@{ instruction: \"Research the city and draft English coffee copy citing sources.\" }\n    flow designer[\"Designer\"]\n      render[\"generate_html\"]@{ shape: tool, connectorRef: \"llm.chat\", returns: \"String\" }\n      brand[\"Nordic Brand Guide\"]@{ shape: refdoc }\n      render -.- brand\n    end\n    researcher --> designer\n  end",
            "https://mermaid.ai/open-source/syntax/agentflow.html",
        ),
        (
            "event-modeling-flow",
            "Event Modeling — поток заказа",
            "eventmodeling\ntf 01 ui CartUI\ntf 02 cmd AddItem { description: string }\ntf 03 evt ItemAdded\nrf 04 evt External.InventoryChanged",
            "https://mermaid.ai/open-source/syntax/eventmodeling.html",
        ),
        (
            "json-manifest",
            "JSON — Service Manifest",
            "---\ntitle: Service Manifest\n---\njson\ndirection LR\n{\n  \"service\": \"checkout\",\n  \"version\": 3,\n  \"regions\": [\"us-east\", \"eu-west\"],\n  \"retry\": { \"attempts\": 3, \"backoff\": \"250ms\" },\n  \"database\": { \"engine\": \"postgres\", \"poolSize\": 20 }\n}",
            "https://mermaid.ai/open-source/syntax/json.html",
        ),
        (
            "yaml-deploy",
            "YAML - deploy-docs",
            "yaml\ndirection LR\nname: deploy-docs\non:\n  push:\n    branches:\n      - develop\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n      - run: pnpm build",
            "https://mermaid.ai/open-source/syntax/json.html",
        ),
        (
            "timeline-history",
            "Timeline — история соцсетей",
            "timeline\n    title History of Social Media\n    section 2000s\n        2002 : LinkedIn\n        2004 : Facebook : Google\n            : Instagram\n    section 2010s\n        2010 : Pinterest\n        2012 : Snapchat",
            "https://mermaid.ai/open-source/syntax/timeline.html",
        ),
        (
            "packet-bits",
            "Packet — биты и порядок строк",
            "---\nconfig:\n  packet:\n    bitsPerRow: 16\n    bitOrder: descending\n---\npacket\ntitle TCP Header Bits\n0-7: \"DATA\"\n8-11: \"TYPE\"\n12: \"EN\"\n13-15: \"RESERVED\"\n16-31: \"SEQUENCE\"\n32-47: \"ACK\"",
            "https://mermaid.ai/open-source/syntax/packet.html",
        ),
        (
            "quadrant-campaigns",
            "Quadrant — кампании",
            "quadrantChart\n    title Reach and engagement of campaigns\n    x-axis Low Reach --> High Reach\n    y-axis Low Engagement --> High Engagement\n    quadrant-1 We should expand\n    quadrant-2 Need to promote\n    quadrant-3 Re-evaluate\n    quadrant-4 May be improved\n    Campaign A: [0.3, 0.6]\n    Campaign B: [0.45, 0.23]\n    Campaign C: [0.57, 0.69]\n    Campaign D: [0.78, 0.34]\n    Campaign E: [0.40, 0.34]\n    Campaign F: [0.35, 0.78]",
            "https://mermaid.ai/open-source/syntax/quadrantChart.html",
        ),
        (
            "radar-restaurant",
            "Radar — сравнение ресторанов",
            "radar\n  title Restaurant Comparison\n  axis food[\"Food Quality\"], service[\"Service\"], price[\"Price\"]\n  axis ambiance[\"Ambiance\"]\n  curve a[\"Restaurant A\"]{4, 3, 2, 4}\n  curve b[\"Restaurant B\"]{3, 4, 3, 3}\n  curve c[\"Restaurant C\"]{2, 3, 4, 2}\n  curve d[\"Restaurant D\"]{2, 2, 4, 3}\n  graticule polygon\n  max 5",
            "https://mermaid.ai/open-source/syntax/radar.html",
        ),
        (
            "treemap-products",
            "Treemap — продукты и отделы",
            "treemap\n\"Products\"\n    \"Electronics\"\n        \"Phones\": 50\n        \"Computers\": 30\n        \"Accessories\": 20\n    \"Clothing\"\n        \"Men's\": 40\n        \"Women's\": 40\nclassDef warm fill:#f96",
            "https://mermaid.ai/open-source/syntax/treemap.html",
        ),
        (
            "journey-working-day",
            "User Journey — рабочий день",
            "journey\n    title My working day\n    section Go to work\n      Make tea: 5: Me\n      Go upstairs: 3: Me\n      Do work: 1: Me, Cat\n    section Go home\n      Go downstairs: 5: Me\n      Sit down: 5: Me",
            "https://mermaid.ai/open-source/syntax/userJourney.html",
        ),
        (
            "requirement-sync",
            "Requirement — синхронизация заметок",
            "requirementDiagram\ndirection LR\nrequirement sync {\n    id: 1\n    text: Notes sync with cloud\n    risk: high\n    verifymethod: test\n}\nfunctionalRequirement offline {\n    id: 2\n    text: Work offline\n    risk: medium\n    verifymethod: inspection\n}\nelement dropbox {\n    type: service\n    docRef: docs/dropbox\n}\ndropbox - satisfies -> sync\ndropbox - satisfies -> offline\nsync <- traces - offline",
            "https://mermaid.ai/open-source/syntax/requirementDiagram.html",
        ),
        (
            "pie-work-split",
            "Pie — распределение работы",
            "pie showData title Work split\n    \"Bugs\" : 42.5\n    \"Docs\" : 30\n    \"Tests\" : 20\n    \"Other\" : 7.5",
            "https://mermaid.ai/open-source/syntax/pie.html",
        ),
        (
            "kanban-board",
            "Kanban — доска задач",
            "---\nconfig:\n  kanban:\n    ticketBaseUrl: 'https://tracker/#TICKET#'\n---\nkanban\n  todo[Todo]\n    a[Create docs]@{ ticket: DOC-1, priority: 'High' }\n    b[Fix diagram]@{ assigned: 'Ann' }\n  doing[In progress]\n    c[Render cards]@{ ticket: UI-2, assigned: 'Bob', priority: 'Very High' }\n  done[Done]\n    d[Release]@{ priority: 'Very Low' }",
            "https://mermaid.ai/open-source/syntax/kanban.html",
        ),
        (
            "xychart-sales",
            "XY Chart — продажи",
            "xychart-beta\n    title \"Sales Revenue\"\n    x-axis [jan, feb, mar]\n    y-axis \"Revenue (in $)\" 4000 --> 11000\n    bar [5000, 6000, 7500]\n    line [4200, 6500, 8000]",
            "https://mermaid.ai/open-source/syntax/xyChart.html",
        ),
        (
            "gantt-release",
            "Gantt — выпуск Milly",
            "gantt\n    title Release plan\n    dateFormat YYYY-MM-DD\n    axisFormat %d.%m\n    excludes weekends\n    section Diagrams\n      Layout :done, a1, 2027-01-10, 3d\n      Rendering :active, a2, after a1, 5d\n    section Check\n      Mobile :a3, after a2, 2d\n      Release :milestone, m1, after a3, 0d\n      Mark :vert, v1, 2027-01-20, 0d",
            "https://mermaid.ai/open-source/syntax/gantt.html",
        ),
        (
            "sankey-notes",
            "Sankey — поток заметок",
            "---\ntitle: Knowledge flow\nconfig:\n  sankey:\n    showValues: true\n    linkColor: gradient\n---\nsankey-beta\nNotes,Work,120\nNotes,Books,64\nWork,Projects,80\nWork,Meetings,40\nBooks,Quotes,50",
            "https://mermaid.ai/open-source/syntax/sankey.html",
        ),
        (
            "gitgraph-flow",
            "GitGraph — release flow",
            "---\ntitle: Release flow\n---\ngitGraph LR:\n    commit id: \"init\"\n    branch feature\n    commit id: \"feat\" tag: \"v1.0\"\n    checkout main\n    commit id: \"hotfix\" type: REVERSE\n    merge feature id: \"merge\" tag: \"v2.0\"\n    commit id: \"release\" type: HIGHLIGHT",
            "https://mermaid.ai/open-source/syntax/gitgraph.html",
        ),
        (
            "block-pipeline",
            "Block — конвейер",
            "block-beta\n    columns 3\n    a[\"Input\"] b[\"Process\"] c[\"Output\"]\n    d[\"Canvas\"]:2 e((\"Screen\"))\n    block:front[\"Interface\"]:2\n        editor[\"Editor\"]\n        space:1\n    end\n    B<[\"Down\"]>(down)\n    a --> b\n    b --> c\n    c --> d\n    d -->|width| e",
            "https://mermaid.ai/open-source/syntax/block.html",
        ),
        (
            "architecture-cloud",
            "Architecture — заметки в облаке",
            "architecture\n    group local(cloud)[Computer]\n    service editor(server)[Editor] in local\n    service index(database)[Index] in local\n    service files(disk)[Files] in local\n    service sync(internet)[Cloud]\n    editor:R --> L:index\n    editor:B --> T:files\n    files:R --> L:sync",
            "https://mermaid.ai/open-source/syntax/architecture.html",
        ),
        (
            "c4-banking",
            "C4 — контекст Milly",
            "C4Context\n    title Milly\n    Person(user, \"User\", \"Writes notes\")\n    System_Boundary(app, \"App\") {\n        System(editor, \"Editor\", \"Live preview\")\n        SystemDb(index, \"Index\", \"Search\")\n    }\n    System_Ext(cloud, \"Dropbox\", \"Cloud\")\n    Rel(user, editor, \"Writes\")\n    Rel(editor, index, \"Updates\")\n    Rel(editor, cloud, \"Syncs\", \"HTTPS\")",
            "https://mermaid.ai/open-source/syntax/c4.html",
        ),
        (
            "mindmap-milly",
            "Mindmap — Milly",
            "---\ntitle: Milly mindmap\n---\nmindmap\n  root((Milly))\n    Editor\n      Live preview\n      Tables\n    Search\n      Typos\n      BM25\n    Graph",
            "https://mermaid.ai/open-source/syntax/mindmap.html",
        ),
        (
            "class-shapes",
            "Class — животные и репозитории",
            "classDiagram\n    direction LR\n    class Animal {\n        +String name\n        +eat() void\n    }\n    class Dog {\n        +bark() void\n    }\n    class Owner {\n        +String name\n    }\n    Animal <|-- Dog\n    Owner \"1\" --> \"*\" Animal : владеет\n    Dog ..> Owner : слушается",
            "https://mermaid.ai/open-source/syntax/classDiagram.html",
        ),
        (
            "state-lifecycle",
            "State — жизненный цикл",
            "stateDiagram-v2\n    direction TB\n    [*] --> Idle\n    Idle --> Active: start\n    state Active {\n        [*] --> Loading\n        Loading --> Ready: loaded\n    }\n    Active --> Error: fail\n    Error --> [*]\n    state Check <<choice>>\n    Error --> Check\n    Check --> Done\n    note right of Idle: waiting",
            "https://mermaid.ai/open-source/syntax/stateDiagram.html",
        ),
        (
            "er-notes",
            "ER — заметки и связи",
            "erDiagram\n    USER ||--o{ NOTE : пишет\n    NOTE ||--o{ TAG : помечена\n    NOTE }o--|| VAULT : лежит\n    NOTE {\n        string id PK\n        string title\n    }",
            "https://mermaid.ai/open-source/syntax/entityRelationshipDiagram.html",
        ),
        (
            "sequence-checkout",
            "Sequence — сохранение заметки",
            "sequenceDiagram\n    autonumber\n    box Aqua Client\n        participant U as User\n    end\n    box Purple Service\n        participant A as Editor\n        participant D as Disk\n    end\n    U->>+A: Save note\n    loop While dirty\n        A->>+D: Write block\n        D-->>-A: Confirmation\n    end\n    alt Success\n        A-->>-U: Saved\n    else Error\n        A-->>-U: Show error\n    end",
            "https://mermaid.ai/open-source/syntax/sequenceDiagram.html",
        ),
        (
            "zenuml-save",
            "ZenUML — сохранение",
            "zenuml\n    title Save note\n    @Actor Client\n    @Starter(Client)\n    Editor.save(note) {\n        result = Disk.write(note)\n        if(result.ok) {\n            Index.update(note)\n        } else {\n            return error\n        }\n    }",
            "https://mermaid.ai/open-source/syntax/zenuml.html",
        ),
    ];
    let only = std::env::var("AQ_ONLY").unwrap_or_default();
    let width: u32 = std::env::var("AQ_WIDTH").ok().and_then(|w| w.parse().ok()).unwrap_or(1400);
    let height: u32 = std::env::var("AQ_HEIGHT").ok().and_then(|h| h.parse().ok()).unwrap_or(1200);
    let mut h = Harness::with(None, 2.0);
    h.root.handle_window_event(masonry::core::WindowEvent::Resize(PhysicalSize::new(width * 2, height * 2)));
    h.app.window_resized(&mut h.root, Size::new(f64::from(width), f64::from(height)));
    h.settle();
    let set_engine = |h: &mut Harness, engine: &str| {
        let mut config = h.config();
        if config.editor.mermaid_engine != engine {
            config.editor.mermaid_engine = engine.to_owned();
            h.app.workspace.core.settings.update_config(config).unwrap();
            h.app.render_note(&mut h.root);
            h.settle();
        }
    };
    let mut cards = Vec::new();
    for (slug, title, source, reference) in cases {
        if !only.is_empty() && !only.split(',').any(|name| name == slug) {
            continue;
        }
        let note = h.write_note(&format!("{slug}.md"), &format!("# {title}\n\n```mermaid\n{source}\n```\n"));
        h.open(note);
        set_engine(&mut h, "classic");
        let classic = comparison_crop(&h.frame((width * 2) as u16, (height * 2) as u16, 2.0).png(), width, height);
        set_engine(&mut h, "next");
        let next = comparison_crop(&h.frame((width * 2) as u16, (height * 2) as u16, 2.0).png(), width, height);
        let gap = 24u32;
        let (w, hh) = (classic.width() + gap + next.width(), classic.height().max(next.height()));
        let mut pair = image::RgbaImage::from_pixel(w, hh, image::Rgba([24, 28, 36, 255]));
        image::imageops::overlay(&mut pair, &classic, 0, 0);
        image::imageops::overlay(&mut pair, &next, i64::from(classic.width() + gap), 0);
        let file = format!("{slug}-classic-vs-next.png");
        pair.save(out.join(&file)).unwrap();
        cards.push((slug.to_owned(), title.to_owned(), source.to_owned(), reference.to_owned(), file));
    }
    let mut html = String::from("<!doctype html><html lang=\"ru\"><head><meta charset=\"utf-8\"><title>Milly — Mermaid Classic vs Next</title><style>body{margin:0;background:#0b0f17;color:#e6edf7;font:15px/1.5 system-ui,\"Segoe UI\",sans-serif}header{padding:28px 32px 8px}h1{font-size:24px;margin:0 0 6px}header p{margin:0;color:#93a3b8}.pair{padding:12px 32px 32px}.pair h2{font-size:18px;margin:20px 0 8px}.pair h2 a{color:#93c5fd;font-size:13px;font-weight:400;margin-left:10px}.pair img{display:block;max-width:100%;height:auto;border:1px solid #243044;border-radius:12px}.pair .cols{display:grid;grid-template-columns:1fr 1fr;gap:12px;color:#cbd5e1}.pair pre{overflow-x:auto;background:#111827;border:1px solid #243044;border-radius:10px;padding:12px;color:#cbd5e1}</style></head><body><header><h1>Milly — Mermaid Classic vs Next</h1><p>Слева старый движок Classic, справа новый Next. Один и тот же исходник и тема; ссылка рядом с заголовком открывает официальный пример на mermaid.ai.</p></header>");
    for (slug, title, source, reference, file) in &cards {
        use std::fmt::Write as _;
        let source = source.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let _ = write!(html, "<section class=\"pair\"><h2>{title} <code>{slug}</code> <a href=\"{reference}\" target=\"_blank\" rel=\"noreferrer\">эталон mermaid.ai</a></h2><div class=\"cols\"><div>Classic</div><div>Next</div></div><a href=\"{file}\"><img src=\"{file}\" alt=\"{title}\"></a><details><summary>Исходник</summary><pre>{source}</pre></details></section>");
    }
    html.push_str("</body></html>");
    std::fs::write(out.join("index.html"), html).unwrap();
}

#[test]
#[ignore]
fn mermaid_snapshots() {
    let out = std::path::PathBuf::from(std::env::var("AQ_OUT").unwrap());
    let texts = [
        include_str!("../../../testdata/mermaid-cases.md"),
        include_str!("../../../testdata/markdown-test.md"),
        include_str!("../../../testdata/mermaid-figma.md"),
        include_str!("../../../../../vault_test/Notes/Галерея Mermaid.md"),
    ];
    let bodies: Vec<&str> = texts.iter().flat_map(|t| t.split("```mermaid").skip(1)).map(|b| b[..b.find("```").unwrap()].trim()).collect();
    let only = std::env::var("AQ_ONLY").unwrap_or_default();
    let width: u32 = std::env::var("AQ_WIDTH").ok().and_then(|w| w.parse().ok()).unwrap_or(1400);
    let mut h = Harness::with(None, 2.0);
    h.root.handle_window_event(masonry::core::WindowEvent::Resize(PhysicalSize::new(width * 2, 4400)));
    h.app.window_resized(&mut h.root, Size::new(f64::from(width), 2200.0));
    h.settle();
    for (i, body) in bodies.into_iter().enumerate() {
        if !only.is_empty() && !only.split(',').any(|n| n.parse() == Ok(i)) {
            continue;
        }
        h.open(h.write_note(&format!("m{i:02}.md"), &format!("# {i}\n\n```mermaid\n{body}\n```\n")));
        let shot = image::load_from_memory(&h.frame((width * 2) as u16, 4400, 2.0).png()).unwrap();
        let left = if width < 600 { 0 } else { 680 };
        shot.crop_imm(left, 480, (width * 2 - left).min(1320), 3900).save(out.join(format!("m{i:02}-{width}.png"))).unwrap();
    }
}

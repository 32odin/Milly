use masonry::kurbo::Point;

use super::Scene;
use crate::links::{Item, Listing, Method, Mode, Target};
use crate::ui::backlinks::{self, HistoryRow, PropertiesModel, PropertyItem};
use crate::ui::snapshot::{W, open_parts, parts};
use crate::ui::titlebar::window_controls;
use crate::ui::tokens::size;
use crate::ui::widgets::Slot;

fn item(title: &str, counter: Option<&str>) -> Item {
    Item { title: title.into(), counter: counter.map(str::to_owned), target: Target::Wiki(title.into()), reasons: Vec::new(), depth: 0, level: None }
}

fn heading(title: &str, depth: usize, level: u8) -> Item {
    Item { title: title.into(), counter: None, target: Target::Spot(0..0), reasons: Vec::new(), depth, level: Some(level) }
}

fn footnote(title: &str, id: &str) -> Item {
    Item { title: title.into(), counter: Some(format!("[^{id}]")), target: Target::Spot(0..0), reasons: Vec::new(), depth: 0, level: None }
}

fn history_row(label: &str, time: &str, selected: bool) -> HistoryRow {
    HistoryRow { label: label.into(), time: time.into(), selected, renaming: false }
}

pub(super) fn snapshots(scene: &Scene) {
    for mode in [Mode::Backlinks, Mode::Analysis, Mode::Outline, Mode::Footnotes] {
        let mut p = parts("# Заметка");
        p.panel_mode = mode;
        let (mut root, chrome) = open_parts(Some(scene.vault), scene.data, p);
        let items = if mode == Mode::Outline {
            vec![heading("Fieldbook", 0, 1), heading("The coast at a glance", 1, 2), heading("Working notes", 1, 2), heading("Next pass", 2, 3)]
        } else if mode == Mode::Footnotes {
            vec![
                footnote("North Coast survey dates and tide tables are kept in the field notebook.", "1"),
                footnote("Chapter references follow the autumn edition.", "note"),
            ]
        } else {
            vec![item("Уход от Tauri", Some("92.4%")), item("Aquilum", Some("71.0%")), item("Очень длинное название заметки, которое не влезет", Some("12.5%"))]
        };
        let listing = Listing { generation: 1, items, mentions: Vec::new(), notice: None };
        let methods = [Method::Bm25f, Method::AdamicAdar, Method::Wikixiv];
        let (body, _) = backlinks::body(mode, &methods, Method::Bm25f, Some(&listing), false);
        chrome.panel_parts.body.edit(&mut root, |mut slot| Slot::set_child(&mut slot, body));
        let (controls, _) = window_controls(false);
        root.add_layer(controls, Point::new(f64::from(W) - size::TITLEBAR_CONTROLS_INSET, 0.0));
        scene.save(&mut root, &format!("panel-{}", mode.key()));
    }
    properties(scene);
    history(scene);
}

fn properties(scene: &Scene) {
    use aquilum_core::search::fields::FieldKind;

    let mut p = parts("# Заметка");
    p.panel_mode = Mode::Properties;
    let (mut root, chrome) = open_parts(Some(scene.vault), scene.data, p);
    let row = |key: &str, kind: FieldKind, value: &str, list: Option<&[&str]>| PropertyItem {
        key: key.into(),
        kind,
        value: value.into(),
        list: list.map(|items| items.iter().map(|item| (*item).to_owned()).collect()),
        complex: false,
    };
    let fields = [
        row("status", FieldKind::Text, "draft", None),
        row("cover", FieldKind::Bool, "true", None),
        row("tags", FieldKind::List, "fiction, classic", Some(&["fiction", "classic"])),
        row("aliases", FieldKind::List, "Карта заметок, Оглавление", Some(&["Карта заметок", "Оглавление"])),
        row("Page_cover", FieldKind::Text, "pattern:weave", None),
    ];
    let model = PropertiesModel { fields: &fields, add_open: false, new_key: "", new_value: "", error: None, editable: true };
    let (body, _) = backlinks::properties_body(model);
    chrome.panel_parts.body.edit(&mut root, |mut slot| Slot::set_child(&mut slot, body));
    let (controls, _) = window_controls(false);
    root.add_layer(controls, Point::new(f64::from(W) - size::TITLEBAR_CONTROLS_INSET, 0.0));
    scene.save(&mut root, "panel-properties");
}

fn history(scene: &Scene) {
    let mut p = parts("");
    p.panel_mode = Mode::History;
    let (mut root, chrome) = open_parts(Some(scene.vault), scene.data, p);
    let days = vec![
        ("Сегодня".to_owned(), vec![(0, history_row("Агент", "14:05", true)), (1, history_row("Вы", "13:40", false))]),
        ("Вчера".to_owned(), vec![(2, history_row("Черновик к созвону", "18:12", false))]),
    ];
    let (body, _) = backlinks::history_body(false, days, false, true);
    chrome.panel_parts.body.edit(&mut root, |mut slot| Slot::set_child(&mut slot, body));
    let lines = crate::history::diff(
        Some("# Заметка\n\nСтарый абзац.\nОбщая строка."),
        "# Заметка\n\nНовый абзац,\nсовсем другой.\nОбщая строка.",
    );
    let (view, _) = backlinks::version_view("Агент · 8 октября в 14:05", true, true, &lines, None);
    chrome.version_page.edit(&mut root, |mut slot| Slot::set_child(&mut slot, view));
    chrome.pages.edit(&mut root, |mut pages| masonry::widgets::IndexedStack::set_active_child(&mut pages, crate::ui::Page::Version as usize));
    scene.save(&mut root, "history");
}

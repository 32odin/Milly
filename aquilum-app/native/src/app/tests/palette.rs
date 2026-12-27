use masonry::core::keyboard::{Key, Modifiers, NamedKey};
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Rect;

use super::*;
use crate::app::note_page::menu::NoteCommand;
use crate::app::{MenuCommand, Popup};
use crate::i18n::t;
use crate::ui::editor::TextAction;
use crate::ui::keymap::{self, Command, Scope};
use crate::ui::menu::MenuChoice;

fn open(h: &mut Harness) {
    h.app
        .command(&mut h.root, Command::CommandPalette)
        .expect("command palette handled");
    h.deliver();
    h.settle();
}

fn field_id(h: &Harness) -> WidgetId {
    match &h.app.popup {
        Some(Popup::Palette(state)) => state.field_id(),
        _ => panic!("command palette is not open"),
    }
}

fn filter(h: &mut Harness, query: &str) {
    let field = field_id(h);
    let action = ErasedAction::from(Box::new(TextAction::Changed(query.to_owned())));
    h.app.on_palette_action(&mut h.root, field, &action);
    h.deliver();
    h.settle();
}

#[test]
fn palette_lists_commands_with_shortcuts_filters_and_runs_the_selected_one() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    open(&mut h);

    let expected_label = t("settings.shortcuts.newNote");
    let expected_shortcut = keymap::label(Scope::Global, Command::NewNote);
    let open_shortcut = keymap::label(Scope::Global, Command::OpenSettings);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert!(state.result_count() > 10, "the palette should list app commands");
    assert!(state.labels().contains(&expected_label.as_str()));
    assert_eq!(state.shortcut_of(&expected_label), Some(expected_shortcut.as_str()));
    assert_eq!(
        state.shortcut_of(&t("settings.shortcuts.openSettings")),
        Some(open_shortcut.as_str())
    );

    let settings_label = t("settings.shortcuts.openSettings");
    filter(&mut h, &settings_label);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert!(state.result_count() >= 1);
    assert_eq!(state.selected_label(), settings_label);

    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert!(
        matches!(h.app.popup, Some(Popup::Settings { .. })),
        "the selected command should run and close the palette"
    );
}

#[test]
fn compact_palette_hides_desktop_shortcut_hints_in_rows_and_footer() {
    let escape = keymap::label(Scope::Dialog, Command::Close);
    let desktop_shortcut = keymap::label(Scope::Global, Command::NewNote);

    let mut h = Harness::new();
    let new_note = t("settings.shortcuts.newNote");
    let bold = t("settings.shortcuts.bold");
    let run_hint = t("commandPalette.run");
    h.open(h.vault_root().join("a.md"));
    open(&mut h);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.shortcut_of(&new_note), Some(desktop_shortcut.as_str()));
    assert!(state.shortcut_of(&bold).is_some_and(|keys| !keys.is_empty()), "desktop keeps formatting hints");
    let layer = state.layer;
    let shown = texts(h.root.get_widget(layer).unwrap());
    assert!(shown.contains(&escape) && shown.contains(&run_hint), "desktop footer shows keys: {shown:?}");
    drop(h);

    let mut h = super::adaptive::at_width(360.0);
    h.open(h.vault_root().join("a.md"));
    open(&mut h);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("compact command palette is not open");
    };
    assert_eq!(state.shortcut_of(&new_note), Some(""), "compact rows hide desktop key chords");
    assert_eq!(state.shortcut_of(&bold), Some(""), "compact formatting rows hide key chords");
    let layer = state.layer;
    let shown = texts(h.root.get_widget(layer).unwrap());
    assert!(!shown.contains(&escape) && !shown.contains(&run_hint), "compact footer hides key hints: {shown:?}");
}

#[test]
fn palette_navigation_wraps_and_escape_closes_it() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    open(&mut h);
    let first = match &h.app.popup {
        Some(Popup::Palette(state)) => state.selected_label().to_owned(),
        _ => panic!("command palette is not open"),
    };
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::ArrowDown), Modifiers::empty());
    h.deliver();
    let second = match &h.app.popup {
        Some(Popup::Palette(state)) => state.selected_label().to_owned(),
        _ => panic!("command palette is not open"),
    };
    assert_ne!(first, second, "ArrowDown moves the selection");
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::ArrowUp), Modifiers::empty());
    h.deliver();
    assert_eq!(
        match &h.app.popup {
            Some(Popup::Palette(state)) => state.selected_label(),
            _ => panic!("command palette is not open"),
        },
        first,
        "ArrowUp moves back"
    );
    h.escape();
    h.settle();
    assert!(!matches!(h.app.popup, Some(Popup::Palette(_))), "Escape closes the palette");
}

#[test]
fn palette_search_without_matches_shows_the_empty_state() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    open(&mut h);
    filter(&mut h, "no-such-command-xyz");
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.result_count(), 0);
    assert!(state.card_ids().is_empty());
    h.escape();
    h.settle();
}

#[test]
fn palette_lists_and_runs_a_plugin_command() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "text"));
    h.write_note("from-palette.md", "opened by plugin");
    let folder = h.vault.path().join(".milly/plugins/paletteux");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"paletteux.lua\"\nname = \"Palette UX\"\nversion = \"0.1.0\"\napi_version = 5\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.command(\"paletteux.open\", \"Palette: open target\", function() return { open = \"from-palette.md\" } end, { menus = {} })\n",
    )
    .unwrap();
    h.app.install_plugins();
    h.app.replace_root(&mut h.root);
    h.settle();

    open(&mut h);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert!(
        state.labels().contains(&"Palette: open target"),
        "plugin commands should appear in the palette"
    );

    filter(&mut h, "Palette:");
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.labels(), ["Palette: open target"]);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.parked();
    h.settle();
    assert!(
        h.app
            .tabs
            .active()
            .path()
            .is_some_and(|path| path.ends_with("from-palette.md")),
        "the plugin command should open its note"
    );
}

#[test]
fn shortcut_sheet_lists_groups_filters_and_uses_live_overrides() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    h.app
        .command(&mut h.root, Command::ShowShortcuts)
        .expect("shortcut sheet handled");
    h.deliver();
    h.settle();
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("shortcut sheet is not open");
    };
    assert_eq!(state.mode(), crate::app::palette::PaletteMode::Shortcuts);
    let new_note = t("settings.shortcuts.newNote");
    assert!(state.labels().contains(&new_note.as_str()));
    let palette_shortcut = keymap::label(Scope::Global, Command::CommandPalette);
    let new_note_shortcut = keymap::label(Scope::Global, Command::NewNote);
    assert_eq!(state.shortcut_of(&new_note), Some(new_note_shortcut.as_str()));
    assert_eq!(
        state.shortcut_of(&t("settings.shortcuts.commandPalette")),
        Some(palette_shortcut.as_str())
    );

    filter(&mut h, &palette_shortcut);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("shortcut sheet is not open");
    };
    assert!(state.labels().contains(&t("settings.shortcuts.commandPalette").as_str()));
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert!(
        matches!(h.app.popup, Some(Popup::Palette(_))),
        "Enter on a read-only shortcut row keeps the sheet open"
    );
    h.escape();
    h.settle();

    let mut config = h.config();
    config
        .ui
        .shortcuts
        .insert("global/newNote".into(), "action|alt|char:k".into());
    h.app.workspace.core.settings.update_config(config).unwrap();
    h.app.sync_shortcuts();
    h.app.open_shortcuts(&mut h.root);
    h.settle();
    let custom = keymap::label(Scope::Global, Command::NewNote);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("shortcut sheet is not open");
    };
    assert_eq!(state.shortcut_of(&new_note), Some(custom.as_str()));
    assert!(custom.contains("Alt"));
}

#[test]
fn command_palette_opens_the_shortcut_sheet() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    open(&mut h);
    let label = t("settings.shortcuts.shortcutsSheet");
    filter(&mut h, &label);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.selected_label(), label);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("shortcut sheet is not open");
    };
    assert_eq!(state.mode(), crate::app::palette::PaletteMode::Shortcuts);
}

#[test]
fn palette_formatting_command_wraps_the_active_note_selection() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "word"));
    h.settle();
    let body = h.app.editor_id().expect("active note editor");
    h.root.edit_widget(body, |mut widget| {
        crate::ui::editor::TextEditor::select_byte_range(&mut widget.downcast(), 0, 4);
    });
    open(&mut h);
    let bold = t("settings.shortcuts.bold");
    filter(&mut h, &bold);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.selected_label(), bold);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert_eq!(h.body_text(), "**word**");
}

#[test]
fn palette_lists_editor_actions_and_runs_undo_and_insert_table() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "word"));
    h.focus_editor();
    h.type_text("!");
    assert_eq!(h.body_text(), "!word");
    open(&mut h);
    let insert_table = t("editor.insertTable");
    let undo = t("settings.shortcuts.undo");
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert!(state.labels().contains(&insert_table.as_str()));
    assert!(state.labels().contains(&undo.as_str()), "undo appears once history has a step");
    assert!(!state.labels().contains(&t("settings.shortcuts.redo").as_str()));

    filter(&mut h, &undo);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.selected_label(), undo);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert_eq!(h.body_text(), "word");

    open(&mut h);
    filter(&mut h, &insert_table);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.selected_label(), insert_table);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert!(
        h.body_text().contains('|'),
        "Insert table ran from the palette: {:?}",
        h.body_text()
    );
}

#[test]
fn palette_settings_section_opens_that_settings_page() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    open(&mut h);
    let label = crate::ui::settings::schema::Section::Editor.label();
    filter(&mut h, &label);
    let Some(Popup::Palette(state)) = &h.app.popup else {
        panic!("command palette is not open");
    };
    assert_eq!(state.selected_label(), label);
    h.app
        .palette_key(&mut h.root, &Key::Named(NamedKey::Enter), Modifiers::empty());
    h.deliver();
    h.settle();
    assert!(matches!(h.app.popup, Some(Popup::Settings { .. })));
    assert_eq!(h.section(), Some(crate::ui::settings::schema::Section::Editor));
}

#[test]
fn note_actions_menu_offers_the_command_palette() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "body"));
    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("note actions menu is not open");
    };
    let index = commands
        .iter()
        .position(|command| {
            matches!(
                command,
                MenuCommand::Note(NoteCommand::CommandPalette)
            )
        })
        .expect("the note actions menu lists the command palette");
    let layer = *layer;
    h.act(layer, MenuChoice::Item(index));
    h.deliver();
    h.settle();
    assert!(matches!(h.app.popup, Some(Popup::Palette(_))));
}

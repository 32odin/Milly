use masonry::kurbo::Rect;

use super::*;
use crate::app::MenuCommand;
use crate::app::book::Picked;
use crate::app::note_page::menu::NoteCommand;
use crate::transfer::{self, TransferMode};
use crate::ui::menu::MenuChoice;
use crate::workspace::Root;

fn menu_commands(h: &mut Harness) -> Vec<MenuCommand> {
    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { commands, .. }) = &h.app.popup else {
        panic!("меню действий не открыто")
    };
    let commands = commands.clone();
    let _ = h.escape();
    commands
}

fn loose_note(name: &str, text: &str) -> (tempfile::TempDir, std::path::PathBuf) {
    let folder = crate::test_dir::tempdir();
    let path = folder.path().join(name);
    std::fs::write(&path, text).unwrap();
    (folder, path)
}

#[test]
fn transfer_entries_show_only_for_notes_outside_vaults() {
    let mut h = Harness::new();
    h.open(h.write_note("В базе.md", "текст"));
    let inside = menu_commands(&mut h);
    assert!(
        !inside.contains(&MenuCommand::Note(NoteCommand::TransferMove)),
        "заметка в базе не переносится"
    );
    assert!(!inside.contains(&MenuCommand::Note(NoteCommand::TransferCopy)));

    let (_folder, loose) = loose_note("Свободная.md", "текст");
    h.open(loose);
    let outside = menu_commands(&mut h);
    assert!(
        outside.contains(&MenuCommand::Note(NoteCommand::TransferMove)),
        "свободную заметку можно перенести"
    );
    assert!(outside.contains(&MenuCommand::Note(NoteCommand::TransferCopy)));
}

#[test]
fn a_copy_switches_to_the_vault_and_opens_the_copy() {
    let mut h = Harness::new();
    let (_folder, note) = loose_note("Заметка.md", "текст");
    h.open(note.clone());

    let vault = crate::test_dir::tempdir();
    let report =
        transfer::transfer_note(&note, vault.path(), vault.path(), TransferMode::Copy).unwrap();
    let picked = Picked::Transferred {
        note: note.clone(),
        vault: vault.path().to_path_buf(),
        mode: TransferMode::Copy,
        result: Ok(report.clone()),
    };
    let title = h.app.on_picked(&mut h.root, picked).title;
    h.parked();
    h.settle();

    assert!(title, "смена базы меняет заголовок окна");
    assert!(note.is_file(), "копирование оставляет оригинал");
    assert!(
        matches!(&h.app.workspace.root, Root::Vault(root) if aquilum_core::search::paths::same_path(root, vault.path())),
        "рабочая область перешла в базу"
    );
    assert!(
        h.app
            .note
            .as_ref()
            .is_some_and(|open| aquilum_core::search::paths::same_path(&open.path, &report.note)),
        "открыта копия"
    );
}

#[test]
fn a_move_removes_the_source_note() {
    let mut h = Harness::new();
    let (_folder, note) = loose_note("Заметка.md", "текст");
    h.open(note.clone());

    let vault = crate::test_dir::tempdir();
    let report =
        transfer::transfer_note(&note, vault.path(), vault.path(), TransferMode::Move).unwrap();
    let picked = Picked::Transferred {
        note: note.clone(),
        vault: vault.path().to_path_buf(),
        mode: TransferMode::Move,
        result: Ok(report.clone()),
    };
    h.app.on_picked(&mut h.root, picked);
    h.parked();
    h.settle();

    assert!(!note.exists(), "перенос убирает файл из старой папки");
    assert!(
        h.app
            .note
            .as_ref()
            .is_some_and(|open| aquilum_core::search::paths::same_path(&open.path, &report.note)),
        "открыта перенесённая заметка"
    );
}

#[test]
fn adding_a_loose_note_uses_the_vault_folder_menu_and_opens_the_copy() {
    let mut h = Harness::new();
    let archive = h.vault.path().join("Архив");
    std::fs::create_dir(&archive).unwrap();
    let (_folder, note) = loose_note("Внешний.md", "из другого приложения\n");
    h.open(note.clone());
    h.app
        .notify_info(&mut h.root, crate::i18n::t("editor.externalDocumentNotice"));

    h.app
        .transfer_to_vault(&mut h.root, note.clone(), TransferMode::Copy);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("folder menu did not open")
    };
    let (layer, commands, folders) = (*layer, commands.clone(), h.app.transfer_folders.clone());
    let index = commands
        .iter()
        .position(|command| {
            matches!(command, MenuCommand::TransferFolder(index) if folders.get(*index).is_some_and(|folder| aquilum_core::search::paths::same_path(folder, &archive)))
        })
        .expect("Архив is offered in the folder menu");
    h.act(layer, MenuChoice::Item(index));

    let saved = archive.join("Внешний.md");
    assert!(h.wait_for(|_| saved.is_file()), "the note is copied into the chosen folder");
    assert!(
        h.wait_for(|h| h.app.tabs.active().path().is_some_and(|path| aquilum_core::search::paths::same_path(path, &saved))),
        "the saved copy becomes the active tab"
    );
    h.parked();
    h.settle();
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "из другого приложения\n");
    assert!(note.is_file(), "copying keeps the external source");
    assert!(h.app.transferable_note().is_none(), "the copied note lives inside the vault");
    assert!(
        h.app.notices.head().is_none(),
        "the external-document hint goes away once the note is in the vault"
    );
}

#[test]
fn a_single_file_window_offers_known_vault_folders_instead_of_its_own_folder() {
    let mut h = Harness::new();
    let vault_root = h.vault_root();
    let archive = vault_root.join("Архив");
    std::fs::create_dir(&archive).unwrap();
    let (_folder, note) = loose_note("Заметка.md", "текст\n");
    let source_child = note.parent().unwrap().join("Источник");
    std::fs::create_dir(&source_child).unwrap();

    h.app.load_scope(&mut h.root, Root::SingleFile(note.clone()));
    assert!(h.open(note.clone()));
    h.settle();
    assert_eq!(h.app.tree.root(), note.parent(), "single-file window still scopes its own folder");
    let commands = menu_commands(&mut h);
    assert!(
        commands.contains(&MenuCommand::Note(NoteCommand::TransferCopy))
            && commands.contains(&MenuCommand::Note(NoteCommand::TransferMove)),
        "a loose note in a single-file window still offers saving into a vault"
    );
    h.app.transfer_to_vault(&mut h.root, note.clone(), TransferMode::Copy);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("folder menu did not open")
    };
    let (layer, commands, folders) = (*layer, commands.clone(), h.app.transfer_folders.clone());
    assert!(
        commands.iter().all(|command| matches!(command, MenuCommand::TransferFolder(_))),
        "a single known vault skips the vault chooser"
    );
    assert!(
        folders.iter().any(|folder| aquilum_core::search::paths::same_path(folder, &vault_root)),
        "the known vault root is offered: {folders:?}"
    );
    assert!(
        folders.iter().any(|folder| aquilum_core::search::paths::same_path(folder, &archive)),
        "the known vault structure is offered: {folders:?}"
    );
    assert!(
        !folders.iter().any(|folder| aquilum_core::search::paths::same_path(folder, &source_child)),
        "the loose note's folder is not presented as a vault: {folders:?}"
    );
    let index = commands
        .iter()
        .position(|command| {
            matches!(command, MenuCommand::TransferFolder(index) if folders.get(*index).is_some_and(|folder| aquilum_core::search::paths::same_path(folder, &archive)))
        })
        .expect("archive is in the folder menu");
    h.act(layer, MenuChoice::Item(index));
    let saved = archive.join("Заметка.md");
    assert!(h.wait_for(|_| saved.is_file()), "the note is copied into the known vault folder");
    assert!(
        h.wait_for(|h| h.app.tabs.active().path().is_some_and(|path| aquilum_core::search::paths::same_path(path, &saved))),
        "the saved copy opens after switching to the vault"
    );
    h.parked();
    h.settle();
    assert_eq!(std::fs::read_to_string(&saved).unwrap(), "текст\n");
}

#[test]
fn several_known_vaults_are_chosen_before_the_folder_structure() {
    let mut h = Harness::new();
    let second = crate::test_dir::tempdir();
    let nested = second.path().join("Вложенная");
    std::fs::create_dir(&nested).unwrap();
    h.app
        .workspace
        .core
        .ui_state
        .resolve_workspace(&second.path().to_string_lossy(), crate::dates::now_ms() + 10_000)
        .unwrap();
    let (_folder, note) = loose_note("Заметка.md", "текст\n");
    h.app.load_scope(&mut h.root, Root::SingleFile(note.clone()));
    assert!(h.open(note.clone()));
    h.settle();

    h.app.transfer_to_vault(&mut h.root, note.clone(), TransferMode::Copy);
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("vault chooser did not open")
    };
    let (layer, commands) = (*layer, commands.clone());
    let vaults = h.app.transfer_vaults.clone();
    assert!(vaults.len() >= 2, "both known vaults are offered: {vaults:?}");
    assert!(
        commands.iter().all(|command| matches!(command, MenuCommand::TransferVault(_))),
        "the first menu chooses a vault"
    );
    let index = vaults
        .iter()
        .position(|vault| aquilum_core::search::paths::same_path(vault, second.path()))
        .expect("second vault is offered");
    h.act(layer, MenuChoice::Item(index));
    h.deliver();
    let Some(Popup::Menu { commands, .. }) = &h.app.popup else {
        panic!("folder menu did not open after choosing a vault")
    };
    assert!(commands.iter().all(|command| matches!(command, MenuCommand::TransferFolder(_))));
    let folders = h.app.transfer_folders.clone();
    assert!(
        folders.first().is_some_and(|root| aquilum_core::search::paths::same_path(root, second.path())),
        "folders come from the chosen vault: {folders:?}"
    );
    assert!(
        folders.iter().any(|folder| aquilum_core::search::paths::same_path(folder, &nested)),
        "the chosen vault structure is listed: {folders:?}"
    );
}

#[test]
fn a_loose_note_without_any_known_vault_asks_to_open_one_first() {
    let mut h = Harness::new();
    let known = h.app.workspace.core.ui_state.list_workspaces().unwrap();
    for workspace in known {
        h.app.workspace.core.ui_state.forget_workspace(workspace.id).unwrap();
    }
    let (_folder, note) = loose_note("Заметка.md", "текст\n");
    h.app.load_scope(&mut h.root, Root::SingleFile(note.clone()));
    assert!(h.open(note.clone()));
    h.settle();
    h.app.transfer_to_vault(&mut h.root, note.clone(), TransferMode::Copy);
    h.deliver();
    assert!(h.app.popup.is_none(), "no system folder picker opens for a loose note");
    assert!(
        matches!(h.app.notices.head(), Some(crate::app::notice::NoticeKey::Flash(text)) if text == &crate::i18n::t("editor.transferNoVault")),
        "missing no-vault notice: {:?}",
        h.app.notices.head()
    );
}

#[test]
fn moving_a_loose_note_lists_attachments_and_moves_only_after_confirmation() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let note = folder.path().join("Move me.md");
    let picture = folder.path().join("pic.png");
    let shared = folder.path().join("shared.png");
    std::fs::write(&note, "![[pic.png]] ![[shared.png]]").unwrap();
    std::fs::write(&picture, b"pic").unwrap();
    std::fs::write(&shared, b"shared").unwrap();
    std::fs::write(folder.path().join("Other.md"), "![[shared.png]]").unwrap();
    h.open(note.clone());

    h.app
        .transfer_to_vault(&mut h.root, note.clone(), TransferMode::Move);
    let Some(Popup::Menu { layer, .. }) = &h.app.popup else {
        panic!("folder menu did not open");
    };
    let layer = *layer;
    h.act(layer, MenuChoice::Item(0));
    assert!(
        h.wait_for(|h| matches!(h.app.popup, Some(Popup::Confirm(..)))),
        "Move must wait for confirmation"
    );
    let Some(Popup::Confirm(dialog, crate::app::confirm::Confirmed::TransferPlan { plan, .. })) =
        &h.app.popup
    else {
        panic!("move confirmation did not open");
    };
    assert_eq!(plan.files.len(), 2);
    let (dialog_layer, cancel) = (dialog.layer, dialog.cancel());
    let shown = super::texts(h.root.get_widget(dialog_layer).unwrap());
    assert!(shown.iter().any(|line| line.contains("Move me.md")), "{shown:?}");
    assert!(shown.iter().any(|line| line.contains("pic.png")), "{shown:?}");
    assert!(shown.iter().any(|line| line.contains("shared.png")), "{shown:?}");
    assert!(
        shown
            .iter()
            .any(|line| line.contains(&crate::i18n::t("editor.transferMoveShared"))),
        "shared attachment is marked as kept in the source: {shown:?}"
    );
    assert!(note.is_file() && picture.is_file() && shared.is_file());

    h.act(cancel, crate::ui::widgets::Pressed);
    assert!(h.app.popup.is_none());
    assert!(note.is_file() && picture.is_file() && shared.is_file());

    h.app
        .transfer_to_vault(&mut h.root, note.clone(), TransferMode::Move);
    let Some(Popup::Menu { layer, .. }) = &h.app.popup else {
        panic!("folder menu did not open again");
    };
    let layer = *layer;
    h.act(layer, MenuChoice::Item(0));
    assert!(h.wait_for(|h| matches!(h.app.popup, Some(Popup::Confirm(..)))));
    let Some(Popup::Confirm(dialog, _)) = &h.app.popup else {
        unreachable!()
    };
    let dialog_layer = dialog.layer;
    h.act(dialog_layer, crate::ui::dialog::DialogAnswer::Confirm);
    let moved = h.vault.path().join("Move me.md");
    assert!(h.wait_for(|_| moved.is_file() && !note.exists()));
    h.parked();
    h.settle();
    assert!(!picture.exists() && shared.is_file(), "shared source stays");
    assert!(h.vault.path().join("attachments").join("pic.png").is_file());
    assert!(h.vault.path().join("attachments").join("shared.png").is_file());
}

#[test]
fn a_failed_transfer_shows_a_dialog_and_keeps_the_workspace() {
    let mut h = Harness::new();
    let folder = crate::test_dir::tempdir();
    let note = folder.path().join("Заметка.md");
    std::fs::write(&note, "текст").unwrap();
    h.open(note.clone());
    let before = h.app.workspace.root.clone();

    let picked = Picked::Transferred {
        note: note.clone(),
        vault: folder.path().to_path_buf(),
        mode: TransferMode::Copy,
        result: Err("нет прав".into()),
    };
    let titled = h.app.on_picked(&mut h.root, picked).title;

    assert!(!titled);
    assert!(
        matches!(&h.app.popup, Some(Popup::Info(..))),
        "ошибка переноса показана окном"
    );
    let Some(Popup::Info(dialog, crate::app::confirm::Confirmed::TransferFailed(..))) = &h.app.popup else { unreachable!() };
    let shown = super::texts(h.root.get_widget(dialog.layer).unwrap());
    assert!(shown.contains(&crate::i18n::t("editor.transferFailedTitle")));
    assert!(shown.contains(&"нет прав".to_owned()), "{shown:?}");
    assert_eq!(h.app.workspace.root, before, "база не сменилась");
    assert!(note.is_file(), "заметка осталась на месте");
}

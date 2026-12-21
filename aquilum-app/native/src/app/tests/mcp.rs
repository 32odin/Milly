use super::*;
use crate::ui::dialog::DialogAnswer;
use crate::ui::settings::schema::{Action, Section};
use crate::ui::settings::Binding;
use crate::ui::widgets::Pressed;
use aquilum_core::mcp::McpJournalStatus;
use serde_json::json;

fn enable_confirmations(h: &Harness) {
    let mut config = h.config();
    config.mcp.allow_write = true;
    config.mcp.confirm_writes = true;
    h.app.workspace.core.settings.update_config(config).unwrap();
}

#[test]
fn mcp_writes_ask_for_confirmation_and_show_the_journal_in_settings() {
    let mut h = Harness::new();
    enable_confirmations(&h);
    let vault = h.vault_root();
    let workspace = vault.to_string_lossy().into_owned();
    h.app
        .workspace
        .core
        .ui_state
        .resolve_workspace(&workspace, 0)
        .unwrap();

    let core = Arc::clone(&h.app.workspace.core);
    let arguments =
        json!({ "workspace": workspace, "path": "MCP.md", "content": "text", "open": false });
    let call =
        std::thread::spawn(move || aquilum_core::mcp::invoke(&core, "create_note", &arguments));
    assert!(
        h.wait_for(|h| matches!(h.app.popup, Some(Popup::Confirm(..)))),
        "confirmation dialog did not appear"
    );
    assert!(
        !vault.join("MCP.md").exists(),
        "the agent wrote before confirmation"
    );
    let layer = match &h.app.popup {
        Some(Popup::Confirm(dialog, _)) => dialog.layer,
        _ => unreachable!(),
    };
    h.act(layer, DialogAnswer::Cancel);
    assert!(call.join().unwrap().is_err(), "cancel must deny the call");
    assert!(!vault.join("MCP.md").exists());
    assert_eq!(
        h.app.workspace.core.mcp.journal()[0].status,
        McpJournalStatus::Denied
    );

    h.app.show_settings(&mut h.root, Section::Mcp);
    h.settle();
    let core = Arc::clone(&h.app.workspace.core);
    let workspace = vault.to_string_lossy().into_owned();
    let arguments =
        json!({ "workspace": workspace, "path": "MCP.md", "content": "text", "open": false });
    let call =
        std::thread::spawn(move || aquilum_core::mcp::invoke(&core, "create_note", &arguments));
    assert!(
        h.wait_for(|h| matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if dialog.confirm.is_some())),
        "confirmation did not appear inside the open settings dialog"
    );
    let layer = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => {
            dialog
                .confirm
                .as_ref()
                .expect("settings confirmation")
                .0
                .layer
        }
        _ => unreachable!(),
    };
    h.act(layer, DialogAnswer::Confirm);
    let allowed = call.join().unwrap();
    assert!(allowed.is_ok(), "confirmed call failed: {allowed:?}");
    assert!(vault.join("MCP.md").exists());
    assert!(
        h.wait_for(|h| matches!(h.app.workspace.core.mcp.journal().first(), Some(entry) if entry.tool == "create_note" && entry.status == McpJournalStatus::Ok)),
        "confirmed call was not journaled"
    );

    h.settle();
    let ctx = h.app.settings_context(Section::Mcp, None, 0);
    assert!(
        ctx.mcp_journal
            .iter()
            .any(|entry| entry.tool == "create_note" && entry.status == McpJournalStatus::Ok),
        "settings context carries the journal"
    );
    let blocks = crate::ui::settings::schema::blocks(Section::Mcp, &h.config(), &ctx);
    let journal = blocks
        .iter()
        .find(|block| block.title == crate::i18n::t("settings.mcp.journal"))
        .expect("journal block");
    assert!(journal.rows.iter().any(|row| row.label == "create_note"));
    let rollback = h.binding("rollback", |binding| {
        matches!(binding, Binding::Button(Action::McpRollback(_)))
    });
    h.act(rollback, Pressed);
    h.settle();
    assert!(
        !vault.join("MCP.md").exists(),
        "rollback removed the created note"
    );
    assert!(
        !h.app.workspace.core.mcp.journal()[0].can_rollback(),
        "rollback data is cleared after rolling back"
    );
    let clear = h.binding("clear journal", |binding| {
        matches!(binding, Binding::Button(Action::McpJournalClear))
    });
    h.act(clear, Pressed);
    assert!(h.app.workspace.core.mcp.journal().is_empty());
}

#[test]
fn mcp_diff_review_applies_only_the_fragments_left_selected() {
    let mut h = Harness::new();
    enable_confirmations(&h);
    let vault = h.vault_root();
    let workspace = vault.to_string_lossy().into_owned();
    h.app
        .workspace
        .core
        .ui_state
        .resolve_workspace(&workspace, 0)
        .unwrap();
    let note = vault.join("Правка.md");
    std::fs::write(&note, "строка слово один\n\nсередина\n\nстрока слово два\n").unwrap();
    let core = Arc::clone(&h.app.workspace.core);
    let arguments = json!({
        "workspace": workspace,
        "note": "Правка",
        "mode": "findReplace",
        "find": "слово",
        "content": "СЛОВО",
        "all": true,
        "open": false,
    });
    let call = std::thread::spawn(move || aquilum_core::mcp::invoke(&core, "update_note", &arguments));
    assert!(
        h.wait_for(|h| matches!(h.app.popup, Some(Popup::Confirm(..)))),
        "diff review dialog did not appear"
    );
    let (layer, toggle) = match &h.app.popup {
        Some(Popup::Confirm(
            dialog,
            crate::app::confirm::Confirmed::McpConfirmation(review),
        )) => {
            let toggles = review.toggle_ids();
            assert_eq!(toggles.len(), 2, "two diff fragments");
            (dialog.layer, toggles[1].0)
        }
        _ => unreachable!(),
    };
    h.act(toggle, crate::ui::settings::controls::Changed::Bool(false));
    assert!(
        matches!(h.app.popup, Some(Popup::Confirm(..))),
        "toggling a fragment keeps the panel open"
    );
    h.act(layer, DialogAnswer::Confirm);
    let result = call.join().unwrap().unwrap();
    assert_eq!(result["partial"], true);
    assert_eq!(result["acceptedFragments"], 1);
    assert_eq!(result["totalFragments"], 2);
    assert_eq!(
        std::fs::read_to_string(&note).unwrap(),
        "строка СЛОВО один\n\nсередина\n\nстрока слово два\n"
    );
}

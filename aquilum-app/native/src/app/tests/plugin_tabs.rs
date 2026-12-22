use super::*;
use crate::ui::editor::TextAction;
use crate::ui::plugin_view::PluginViewAction;
use crate::ui::settings::schema::{Setter, Value};

const TAB_PACK: &str = r#"
milly.tab("today", "Today", function(ctx)
  local query = string.lower((ctx.query or ""):gsub("^%s+", ""):gsub("%s+$", ""))
  local items = {}
  local hits = {}
  local y = 0
  if query ~= "" then
    for _, note in ipairs(ctx.notes or {}) do
      if string.find(string.lower((note.title or "") .. " " .. (note.path or "")), query, 1, true) then
        items[#items + 1] = { text = "match:" .. note.path, x = 0, y = y, size = 12 }
        hits[#hits + 1] = { id = "open:" .. note.path, x = 0, y = y, w = 100, h = 16 }
        y = y + 18
      end
    end
    if #items == 0 then
      items[#items + 1] = { text = "no matches", x = 0, y = 0, size = 12 }
    end
  else
    items[#items + 1] = { text = (ctx.title or "Today") .. "|" .. (ctx.today or ""), x = 0, y = y, size = 14 }
    hits[#hits + 1] = { id = "command:daily.open", x = 0, y = y, w = 100, h = 16 }
    y = y + 20
    for _, note in ipairs(ctx.notes or {}) do
      items[#items + 1] = { text = "note:" .. note.path, x = 0, y = y, size = 12 }
      hits[#hits + 1] = { id = "open:" .. note.path, x = 0, y = y, w = 100, h = 16 }
      y = y + 16
    end
    for _, task in ipairs(ctx.tasks or {}) do
      if not task.done then
        items[#items + 1] = { text = "task:" .. task.text, x = 0, y = y, size = 12 }
        hits[#hits + 1] = { id = "task:" .. task.path .. "|" .. task.line, x = 0, y = y, w = 100, h = 16 }
        y = y + 16
      end
    end
    items[#items + 1] = { text = "refresh", x = 0, y = y, size = 12 }
    hits[#hits + 1] = { id = "refresh", x = 0, y = y, w = 60, h = 16 }
  end
  local scene = items
  scene.hits = hits
  return { scene = scene }
end, { notes = true, tasks = true, omnibox = "Search notes" })
milly.command("today.open", "Today: open dashboard", function()
  return { tab = "today" }
end)
"#;

const TAB_MANIFEST: &str = r#"
id = "demo.today"
name = "Today demo"
version = "0.1.0"
api_version = 15
entry = "main.lua"

[permissions]
vault_read = true

[[commands]]
id = "today.open"
title = "Today: open dashboard"
ribbon = true
menus = []
"#;

fn install_tab_pack(h: &mut Harness) {
    let folder = h.vault_root().join(".milly/plugins/demo.today");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("manifest.toml"), TAB_MANIFEST).unwrap();
    std::fs::write(folder.join("main.lua"), TAB_PACK).unwrap();
    h.app.install_plugins();
    h.app.replace_root(&mut h.root);
    h.settle();
}

fn set_plugin(h: &mut Harness, id: &str, enabled: bool) {
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == id)
        .unwrap_or_else(|| panic!("missing plugin {id}"));
    let effect = h
        .app
        .apply(Setter::PluginEnabled(index), Value::Bool(enabled));
    h.app.finish(&mut h.root, effect);
    h.deliver();
}

#[test]
fn a_lua_pack_tab_renders_opens_tasks_searches_and_closes_with_the_plugin() {
    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Notes")).unwrap();
    let task_note = h.write_note("Notes/Plan.md", "- [ ] Ship tasks\n");
    let other = h.write_note("Other.md", "other body\n");

    assert!(
        !h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|command| command.id.as_str() == "today.open"),
        "the plugin is opt-in until the pack is installed or enabled"
    );
    install_tab_pack(&mut h);
    assert!(
        h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|command| command.id.as_str() == "today.open"),
        "the pack registers its open command"
    );

    let indexed = h.wait_for(|h| {
        let workspace = root.to_string_lossy().into_owned();
        h.app
            .workspace
            .core
            .search
            .run_dataview_query(&workspace, &workspace, "TASK WITHOUT ID", 0)
            .is_ok_and(|output| !output.rows.is_empty())
    });
    assert!(indexed, "task index did not settle");

    h.app.run_plugin_command_id(&mut h.root, "today.open");
    h.settle();
    assert!(h.app.tabs.active().is_plugin_tab());
    assert_eq!(h.app.tabs.active().label(), "Today");
    assert_eq!(h.app.page(), crate::ui::Page::PluginTab);
    let field = h
        .app
        .plugin_tab_field_id()
        .expect("the tab declares an omnibox");
    assert!(h.root.has_widget(field), "the omnibox field is in the page");
    let hits = h.app.plugin_tab_hit_ids();
    assert!(
        hits.iter().any(|hit| hit == "command:daily.open"),
        "{hits:?}"
    );
    assert!(
        hits.iter().any(|hit| hit == "open:Notes/Plan.md"),
        "{hits:?}"
    );
    assert!(hits.iter().any(|hit| hit == "open:Other.md"), "{hits:?}");
    assert!(
        hits.iter().any(|hit| hit == "task:Notes/Plan.md|1"),
        "{hits:?}"
    );
    assert!(hits.iter().any(|hit| hit == "refresh"), "{hits:?}");

    // The task hit toggles the note line and refreshes the scene.
    let body = h.app.plugin_tab_body_id().expect("plugin tab body");
    h.act(body, PluginViewAction::Hit("task:Notes/Plan.md|1".into()));
    let toggled = h.wait_for(|_| {
        std::fs::read_to_string(&task_note)
            .map(|text| text == "- [x] Ship tasks\n")
            .unwrap_or(false)
    });
    assert!(toggled, "task hit should toggle the note line");
    assert!(
        h.app.tabs.active().is_plugin_tab(),
        "task toggling keeps the tab open"
    );

    // The today card runs the existing Daily notes command.
    let body = h.app.plugin_tab_body_id().expect("plugin tab body");
    h.act(body, PluginViewAction::Hit("command:daily.open".into()));
    h.parked();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let daily = root.join("Daily notes").join(format!("{date}.md"));
    assert!(daily.is_file(), "the today card creates the daily note");
    assert_eq!(h.app.tabs.active().path(), Some(daily.as_path()));
    assert!(
        h.app.tabs.tabs().iter().any(|tab| tab.is_plugin_tab()),
        "the Today tab stays open behind the note"
    );

    // Reopen the tab and use the omnibox: filter then Enter opens the first match.
    h.app.run_plugin_command_id(&mut h.root, "today.open");
    h.settle();
    assert!(h.app.tabs.active().is_plugin_tab());
    assert_eq!(
        h.app
            .tabs
            .tabs()
            .iter()
            .filter(|tab| tab.is_plugin_tab())
            .count(),
        1
    );
    let field = h.app.plugin_tab_field_id().expect("omnibox after reopen");
    h.act(field, TextAction::Changed("other".into()));
    assert_eq!(
        h.app
            .tabs
            .active()
            .plugin_tab()
            .map(|tab| tab.query.as_str()),
        Some("other")
    );
    let hits = h.app.plugin_tab_hit_ids();
    assert_eq!(
        hits,
        ["open:Other.md"],
        "search results replace dashboard hits"
    );
    h.act(field, TextAction::Entered("other".into()));
    h.parked();
    assert_eq!(
        h.app.tabs.active().path().and_then(|path| path.file_name()),
        other.file_name(),
        "Enter opens the first omnibox result"
    );
    assert!(h.app.tabs.tabs().iter().any(|tab| tab.is_plugin_tab()));

    // Disabling the pack closes its tabs and removes its entry points.
    h.app.run_plugin_command_id(&mut h.root, "today.open");
    h.settle();
    assert!(h.app.tabs.active().is_plugin_tab());
    assert!(
        h.app
            .chrome
            .as_ref()
            .is_some_and(|chrome| h.root.get_widget(chrome.plugin_page.id()).is_some()),
        "plugin page slot holds the tab"
    );
    set_plugin(&mut h, "demo.today", false);
    assert!(
        !h.app.tabs.tabs().iter().any(|tab| tab.is_plugin_tab()),
        "disabling the plugin closes its tabs"
    );
    assert_ne!(h.app.page(), crate::ui::Page::PluginTab);
}

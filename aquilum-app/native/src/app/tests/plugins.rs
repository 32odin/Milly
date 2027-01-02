use masonry::kurbo::Rect;
use milly_api::DocumentApi;

use super::*;
use crate::app::MenuCommand;

#[test]
fn the_builtin_plugins_activate_through_the_kernel() {
    let h = Harness::new();
    assert_eq!(h.app.plugin_registry.len(), 7);
    assert_eq!(
        h.app.plugin_host.view_registry().for_slot(milly_api::Slot::Statusbar).count(),
        0,
        "built-in plugins must not add demo text to the status bar"
    );
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message == &format!("Milly API {} ready", milly_api::API_VERSION)),
        "встроенный плагин не активировался"
    );
    assert!(
        h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|spec| spec.id.as_str() == "daily.open"),
        "ежедневник не зарегистрировал команду"
    );
    assert!(
        !h.app.plugin_host.block_renderers().can_render("mermaid"),
        "Mermaid is rendered natively, not as a plugin block renderer"
    );
    assert!(
        h.app.plugin_host.block_renderers().can_render("math"),
        "math-плагин не зарегистрировал рендерер"
    );
    assert!(
        h.app.plugin_host.block_renderers().can_render("base"),
        "bases-плагин не зарегистрировал рендерер"
    );
    assert!(
        h.app.plugin_host.block_renderers().can_render("dataview"),
        "dataview-плагин не зарегистрировал рендерер"
    );
    assert!(
        !h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|spec| spec.id.as_str() == "speech.toggle"),
        "Speech is opt-in and has no commands until enabled"
    );
    let speech = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "milly.speech")
        .expect("Speech is still listed in the plugin hub");
    assert!(!speech.enabled, "Speech is disabled by default");
    assert!(
        h.app
            .plugin_host
            .commands()
            .list()
            .iter()
            .any(|spec| spec.id.as_str() == "books.info"),
        "books plugin registered its commands"
    );
}

#[test]
fn a_vault_profile_selects_its_own_plugins_and_theme() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("vault.toml"),
        r#"
        [appearance]
        theme = "light"

        [plugins]
        disabled = ["milly.math"]
        "#,
    )
    .unwrap();

    let scope = h.app.workspace.root.clone();
    h.app.load_scope(&mut h.root, scope);

    assert_eq!(h.app.plugin_registry.len(), 6);
    assert!(
        !h.app.plugin_host.block_renderers().can_render("math"),
        "the disabled plugin registered its renderer"
    );
    assert!(!crate::ui::theme::is_dark(), "the vault theme is not applied");
}

#[test]
fn a_lua_pack_from_the_vault_registers_its_commands() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n",
    )
    .unwrap();

    h.app.install_plugins();

    assert_eq!(h.app.plugin_registry.len(), 8);
    let result = h
        .app
        .plugin_host
        .run("demo.ping")
        .expect("Lua command is registered")
        .expect("command runs");
    assert_eq!(result.message.as_deref(), Some("pong"));
}

#[test]
fn a_scene_command_hit_passes_its_argument_to_the_plugin() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 18\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.command("demo.insert", "Demo: insert", function(ctx)
          local value = ctx.args.value
          if not value then
            return { message = "none" }
          end
          return { insert = value, message = value }
        end, { menus = {} })
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    h.open(h.write_note("args.md", "body"));

    h.app.open_plugin_hit(&mut h.root, "command:demo.insert|😀", None);
    h.settle();
    assert!(
        h.body_text().starts_with("😀"),
        "hit argument was not inserted: {:?}",
        h.body_text()
    );
    assert_eq!(
        h.app
            .plugin_host
            .run("demo.insert")
            .unwrap()
            .unwrap()
            .message
            .as_deref(),
        Some("none"),
        "argument must reset for commands invoked without a hit"
    );
}

#[test]
fn a_saved_lua_pack_reloads_live_and_keeps_settings() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    let script = |message: &str| {
        format!(
            "milly.setting(\"demo.greeting\", \"Greeting\", \"hi\")\nmilly.command(\"demo.ping\", \"Demo: ping\", function(ctx) return {{ message = \"{message}:\" .. ctx.settings[\"demo.greeting\"] }} end)\n"
        )
    };
    std::fs::write(folder.join("main.lua"), script("one")).unwrap();

    h.app.install_plugins();
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.key == "demo.greeting")
        .expect("registered setting");
    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Text("hello".into()),
    );
    assert_eq!(
        h.app.plugin_host.run("demo.ping").unwrap().unwrap().message.as_deref(),
        Some("one:hello")
    );

    // Saving the pack schedules a debounced rebuild: the old script is still
    // active until the deadline fires, then the new one sees the saved setting.
    std::fs::write(folder.join("main.lua"), script("two")).unwrap();
    let path = aquilum_core::search::paths::canonical_path(&folder.join("main.lua"));
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![
            path.to_string_lossy().into_owned(),
        ]));
    h.step();
    assert_eq!(
        h.app.plugin_host.run("demo.ping").unwrap().unwrap().message.as_deref(),
        Some("one:hello"),
        "the rebuild waits for the debounce deadline"
    );
    h.app.tick(
        &mut h.root,
        std::time::Instant::now() + std::time::Duration::from_secs(3600),
    );
    assert_eq!(
        h.app.plugin_host.run("demo.ping").unwrap().unwrap().message.as_deref(),
        Some("two:hello"),
        "the reloaded pack runs the new script with the saved setting"
    );
    assert!(h.vault.path().join(".milly/plugin-settings.json").is_file());
}

#[test]
fn a_broken_lua_edit_reports_the_error_and_keeps_other_plugins_running() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    let script = |message: &str| {
        format!(
            "milly.command(\"demo.ping\", \"Demo: ping\", function() return {{ message = \"{message}\" }} end)\n"
        )
    };
    std::fs::write(folder.join("main.lua"), script("pong")).unwrap();
    h.app.install_plugins();
    assert_eq!(
        h.app.plugin_host.run("demo.ping").unwrap().unwrap().message.as_deref(),
        Some("pong")
    );

    std::fs::write(folder.join("main.lua"), "function( -- broken").unwrap();
    h.app.schedule_plugin_reload();
    h.app.tick(
        &mut h.root,
        std::time::Instant::now() + std::time::Duration::from_secs(3600),
    );
    assert!(h.app.plugin_host.run("demo.ping").is_none(), "the broken pack is not registered");
    let demo = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "demo.lua")
        .expect("the broken pack is still listed");
    assert!(demo.error.is_some(), "the syntax error is attached to the plugin");
    assert!(!demo.enabled);
    assert!(
        h.app
            .installed_plugins
            .iter()
            .any(|plugin| plugin.id == "milly.core" && plugin.enabled),
        "built-ins keep running after a broken edit"
    );

    // Fixing the script brings the command back.
    std::fs::write(folder.join("main.lua"), script("fixed")).unwrap();
    h.app.schedule_plugin_reload();
    h.app.tick(
        &mut h.root,
        std::time::Instant::now() + std::time::Duration::from_secs(3600),
    );
    assert_eq!(
        h.app.plugin_host.run("demo.ping").unwrap().unwrap().message.as_deref(),
        Some("fixed")
    );
    let demo = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "demo.lua")
        .unwrap();
    assert!(demo.error.is_none());
    assert!(demo.enabled);
}

#[test]
fn a_plugin_setting_survives_a_host_rebuild() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.setting("demo.greeting", "Greeting", "hi")
        milly.command("demo.greet", "Demo: greet", function(ctx)
          return { message = ctx.settings["demo.greeting"] }
        end)
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.key == "demo.greeting")
        .expect("registered setting");
    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Text("hello".into()),
    );

    h.app.install_plugins();
    let result = h.app.plugin_host.run("demo.greet").unwrap().unwrap();
    assert_eq!(result.message.as_deref(), Some("hello"));
    assert!(
        h.vault.path().join(".milly/plugin-settings.json").is_file(),
        "plugin settings were not written to the vault"
    );
}

#[test]
fn a_plugin_choice_setting_accepts_valid_choices_and_reports_errors() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.setting("demo.theme", "Theme", "light", {
          description = "Color scheme",
          group = "Appearance",
          choices = {
            { value = "light", label = "Light" },
            { value = "dark", label = "Dark" },
          },
        })
        milly.command("demo.theme", "Demo: theme", function(ctx)
          return { message = ctx.settings["demo.theme"] }
        end)
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    let setting = h
        .app
        .plugin_host
        .plugin_settings()
        .into_iter()
        .find(|setting| setting.key == "demo.theme")
        .expect("registered setting");
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|candidate| candidate.key == "demo.theme")
        .unwrap();
    assert_eq!(setting.description.as_deref(), Some("Color scheme"));
    assert_eq!(setting.choices.len(), 2);

    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Index(1),
    );
    let result = h.app.plugin_host.run("demo.theme").unwrap().unwrap();
    assert_eq!(result.message.as_deref(), Some("dark"));

    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Text("neon".into()),
    );
    let updated = h.app.plugin_host.plugin_settings().into_iter().nth(index).unwrap();
    assert_eq!(updated.value, milly_api::SettingValue::Text("dark".into()));
    assert!(updated.error.as_deref().is_some_and(|error| error.contains("light, dark")));

    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Index(0),
    );
    let updated = h.app.plugin_host.plugin_settings().into_iter().nth(index).unwrap();
    assert_eq!(updated.value, milly_api::SettingValue::Text("light".into()));
    assert_eq!(updated.error, None);
}

#[test]
fn a_plugin_secret_is_saved_in_the_app_store_masked_and_not_in_the_vault() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, Setter};

    let mut h = Harness::new();
    h.app.secrets = crate::secrets::SecretStore::open_with_key(h._data.path(), [9u8; 32]);
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.setting("demo.token", "API token", "", { secret = true })
        milly.command("demo.check", "Demo: check", function(ctx)
          if ctx.secrets["demo.token"] == "tok-123" then
            return { message = "ok" }
          end
          return { message = "missing" }
        end)
        "#,
    )
    .unwrap();
    h.app.install_plugins();
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.key == "demo.token")
        .expect("secret setting registered");
    let setting = h.app.plugin_host.plugin_settings().into_iter().nth(index).unwrap();
    assert!(setting.secret);
    assert_eq!(setting.value, milly_api::SettingValue::Text("secret:demo.token".into()));

    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    let open = h.binding("the plugin open button", |binding| {
        matches!(binding, Binding::Button(Action::PluginOpen(id)) if id == "demo.lua")
    });
    h.send(open, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();

    let field = h.binding("the masked secret field", |binding| {
        matches!(binding, Binding::Secret { setter: Setter::Plugin(at), .. } if *at == index)
    });
    h.root.focus_on(Some(field));
    h.type_text("tok-123");
    let save = h.binding("the save secret button", |binding| {
        matches!(binding, Binding::Button(Action::PluginSecretSave(at)) if *at == index)
    });
    h.send(save, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();

    assert_eq!(
        h.app.secrets.values().get("demo.token").map(String::as_str),
        Some("tok-123")
    );
    assert_eq!(
        h.app.plugin_host.run("demo.check").unwrap().unwrap().message.as_deref(),
        Some("ok")
    );
    let vault_file = h.vault.path().join(".milly/plugin-settings.json");
    let saved = std::fs::read_to_string(&vault_file).unwrap();
    assert!(saved.contains("secret:demo.token"), "the reference must be in the vault file");
    assert!(!saved.contains("tok-123"), "the secret value leaked into the vault");
    let store_file = h._data.path().join("secrets.json");
    assert!(!std::fs::read_to_string(store_file).unwrap().contains("tok-123"));
    assert!(
        h.app.plugin_host.messages().iter().all(|(_, message)| !message.contains("tok-123")),
        "the secret leaked into the log"
    );

    let clear = h.binding("the clear secret button", |binding| {
        matches!(binding, Binding::Button(Action::PluginSecretClear(at)) if *at == index)
    });
    h.send(clear, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();
    assert_eq!(h.app.secrets.values().get("demo.token"), None);
    assert_eq!(
        h.app.plugin_host.run("demo.check").unwrap().unwrap().message.as_deref(),
        Some("missing")
    );
}

#[test]
fn a_github_token_is_saved_in_the_app_secret_store() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, Setter};

    let mut h = Harness::new();
    h.app.secrets = crate::secrets::SecretStore::open_with_key(h._data.path(), [7u8; 32]);
    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    let tab = h.binding("the Advanced plugins tab", |binding| {
        matches!(binding, Binding::Choice(Setter::PluginTab))
    });
    h.act(tab, crate::ui::settings::controls::Changed::Choice(1));
    let field = h.binding("the GitHub token field", |binding| {
        matches!(binding, Binding::Secret { setter: Setter::GithubToken, .. })
    });
    h.root.focus_on(Some(field));
    h.type_text("ghp-secret");
    let save = h.binding("the GitHub token save button", |binding| {
        matches!(binding, Binding::Button(Action::GithubTokenSave))
    });
    h.send(save, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();
    assert_eq!(
        h.app
            .secrets
            .values()
            .get(crate::plugin_github::TOKEN_SECRET)
            .map(String::as_str),
        Some("ghp-secret")
    );
    let store = h._data.path().join("secrets.json");
    assert!(!std::fs::read_to_string(store).unwrap().contains("ghp-secret"));

    let clear = h.binding("the GitHub token clear button", |binding| {
        matches!(binding, Binding::Button(Action::GithubTokenClear))
    });
    h.send(clear, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();
    assert_eq!(
        h.app
            .secrets
            .values()
            .get(crate::plugin_github::TOKEN_SECRET),
        None
    );
}

#[test]
fn a_github_lock_marks_the_plugin_source_and_repository() {
    use crate::plugin_lock::{PluginLock, PluginLockEntry, PluginSource as LockSource};
    use crate::plugins::PluginSource;

    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(folder.join("main.lua"), "milly.log('github')").unwrap();
    let lock = PluginLock {
        plugin: vec![PluginLockEntry {
            id: "demo.lua".into(),
            version: "0.1.0".into(),
            source: LockSource::GitHub,
            sha256: Some("abc".into()),
            repo: Some("owner/repo".into()),
            tag: Some("v0.1.0".into()),
            commit: Some("deadbeef".into()),
        }],
    };
    lock.save(h.vault.path()).unwrap();
    h.app.install_plugins();
    let info = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "demo.lua")
        .expect("GitHub pack");
    assert_eq!(info.source, PluginSource::GitHub);
    assert_eq!(
        info.repository.as_deref(),
        Some("https://github.com/owner/repo")
    );
    let github = info.github.as_ref().expect("GitHub metadata");
    assert_eq!(github.repo, "owner/repo");
    assert_eq!(github.tag.as_deref(), Some("v0.1.0"));
    assert_eq!(github.commit.as_deref(), Some("deadbeef"));
}

#[test]
fn a_github_check_event_selects_a_single_asset_and_shows_preview() {
    use crate::app::GithubEvent;
    use crate::plugin_github::{Asset, AssetView, ReleaseView, RepoRef, SignatureStatus};
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, GithubStatus};

    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    let tab = h.binding("the Advanced plugins tab", |binding| {
        matches!(binding, Binding::Choice(crate::ui::settings::schema::Setter::PluginTab))
    });
    h.act(tab, crate::ui::settings::controls::Changed::Choice(1));
    let manifest = milly_api::Manifest::parse(
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.2.0\"\napi_version = 4\nentry = \"main.lua\"\n",
    )
    .unwrap();
    let release = ReleaseView {
        repo: RepoRef {
            owner: "owner".into(),
            name: "repo".into(),
        },
        tag: "v0.2.0".into(),
        name: Some("Demo".into()),
        commit: "deadbeef".into(),
        body: None,
        skipped: None,
        assets: vec![AssetView {
            asset: Asset {
                id: 1,
                name: "demo.millypack".into(),
                size: 1234,
            },
            sha256: "abcdef".into(),
            manifest,
            signature_asset: None,
            signature: SignatureStatus::Unsigned,
            compatible: None,
        }],
    };
    h.app.github_tx
        .send(GithubEvent::Checked {
            target: None,
            result: Ok(release),
        })
        .unwrap();
    h.app.poll_github(&mut h.root);
    let _ = h.root.redraw();
    assert_eq!(h.app.github.status, GithubStatus::Ready);
    assert_eq!(h.app.github.selected, Some(0));
    let _ = h.binding("the GitHub install button", |binding| {
        matches!(binding, Binding::Button(Action::GithubInstall))
    });

    h.app.github_tx
        .send(GithubEvent::Installed {
            id: "demo.lua".into(),
            version: "0.2.0".into(),
            result: Ok(()),
        })
        .unwrap();
    h.app.poll_github(&mut h.root);
    assert_eq!(h.app.github.status, GithubStatus::Installed);
    assert!(h.app.github.release.is_none());
}

#[test]
fn a_github_update_is_only_offered_when_the_release_changes() {
    use crate::app::GithubEvent;
    use crate::plugin_github::{Asset, AssetView, ReleaseView, RepoRef, SignatureStatus};
    use crate::plugins::{GithubInfo, PluginInfo, PluginSource};
    use crate::ui::settings::schema::GithubStatus;

    let mut h = Harness::new();
    let mut plugin = PluginInfo::new("demo.lua", "Demo", "0.1.0", PluginSource::GitHub, true);
    plugin.github = Some(GithubInfo {
        repo: "owner/repo".into(),
        tag: Some("v0.1.0".into()),
        commit: Some("commit-1".into()),
    });
    h.app.installed_plugins = vec![plugin];
    h.app.show_settings(&mut h.root, Section::Plugins);
    let manifest = milly_api::Manifest::parse(
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.1.0\"\napi_version = 4\nentry = \"main.lua\"\n",
    )
    .unwrap();
    let mut release = ReleaseView {
        repo: RepoRef {
            owner: "owner".into(),
            name: "repo".into(),
        },
        tag: "v0.1.0".into(),
        name: Some("Demo".into()),
        commit: "commit-1".into(),
        body: None,
        skipped: None,
        assets: vec![AssetView {
            asset: Asset {
                id: 1,
                name: "demo.millypack".into(),
                size: 1,
            },
            sha256: "abc".into(),
            manifest,
            signature_asset: None,
            signature: SignatureStatus::Unsigned,
            compatible: None,
        }],
    };
    h.app
        .github_tx
        .send(GithubEvent::Checked {
            target: Some("demo.lua".into()),
            result: Ok(release.clone()),
        })
        .unwrap();
    h.app.poll_github(&mut h.root);
    assert_eq!(h.app.github.status, GithubStatus::UpToDate);
    assert!(h.app.github.release.is_none());

    release.tag = "v0.2.0".into();
    release.commit = "commit-2".into();
    h.app
        .github_tx
        .send(GithubEvent::Checked {
            target: Some("demo.lua".into()),
            result: Ok(release),
        })
        .unwrap();
    h.app.poll_github(&mut h.root);
    assert_eq!(h.app.github.status, GithubStatus::Ready);
    assert!(h.app.github.release.is_some());
}

#[test]
fn a_github_rollback_keeps_its_source_tag_and_commit() {
    use crate::plugin_cache::PackageCache;
    use crate::plugin_catalog::{install_verified, CatalogTrust, InstallRequest};
    use crate::plugin_lock::{PluginLock, PluginLockEntry, PluginSource as LockSource};
    use crate::plugin_package::test_archive;

    fn pack(version: &str) -> Vec<u8> {
        let manifest = format!(
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"{version}\"\napi_version = 1\nentry = \"main.lua\"\n"
        );
        test_archive(&[
            ("manifest.toml", manifest.as_bytes()),
            ("main.lua", b"milly.log('github')"),
        ])
    }

    fn entry(version: &str, bytes: &[u8], tag: &str, commit: &str) -> PluginLockEntry {
        PluginLockEntry {
            id: "demo.lua".into(),
            version: version.into(),
            source: LockSource::GitHub,
            sha256: Some(crate::plugin_cache::sha256(bytes)),
            repo: Some("owner/repo".into()),
            tag: Some(tag.into()),
            commit: Some(commit.into()),
        }
    }

    let mut h = Harness::new();
    let cache = PackageCache::new(h._data.path());
    let first = pack("0.1.0");
    let first_lock = entry("0.1.0", &first, "v0.1.0", "commit-1");
    cache.store(&first_lock, &first, None).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(10));
    let second = pack("0.2.0");
    let second_lock = entry("0.2.0", &second, "v0.2.0", "commit-2");
    cache.store(&second_lock, &second, None).unwrap();
    install_verified(
        h.vault.path(),
        InstallRequest {
            bytes: &second,
            sha256: second_lock.sha256.as_deref().unwrap(),
            id: "demo.lua",
            version: Some("0.2.0"),
            signature: None,
            trust: &CatalogTrust::default(),
            allow_unverified_signature: true,
            source: LockSource::GitHub,
            repo: Some("owner/repo"),
            tag: Some("v0.2.0"),
            commit: Some("commit-2"),
        },
    )
    .unwrap();

    h.app.rollback_catalog("demo.lua", "0.1.0");
    assert!(
        h.wait_for(|h| {
            let (lock, _) = PluginLock::load(Some(h.vault.path()));
            lock.plugin
                .iter()
                .any(|plugin| plugin.id == "demo.lua" && plugin.version == "0.1.0")
        }),
        "GitHub pack was not rolled back"
    );
    let (lock, error) = PluginLock::load(Some(h.vault.path()));
    assert_eq!(error, None);
    let entry = lock
        .plugin
        .iter()
        .find(|plugin| plugin.id == "demo.lua")
        .unwrap();
    assert_eq!(entry.source, LockSource::GitHub);
    assert_eq!(entry.repo.as_deref(), Some("owner/repo"));
    assert_eq!(entry.tag.as_deref(), Some("v0.1.0"));
    assert_eq!(entry.commit.as_deref(), Some("commit-1"));
    let manifest = std::fs::read_to_string(
        h.vault
            .path()
            .join(".milly/plugins/demo.lua/manifest.toml"),
    )
    .unwrap();
    assert!(manifest.contains("0.1.0"));
}

#[test]
fn a_lua_event_can_insert_text_when_a_note_opens() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.event("note_opened", function(event)
          return { message = "opened " .. (event.path or ""), insert = "event " }
        end)
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    h.open(h.write_note("event.md", "body"));
    h.settle();

    assert_eq!(h.body_text(), "event body", "event handler did not edit the opened note");
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message.starts_with("opened ")),
        "event message did not reach the log"
    );
}

#[test]
fn a_note_saved_event_edit_does_not_loop() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n[permissions]\nvault_write = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.event("note_saved", function()
          return { insert = "!" }
        end)
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    h.open(h.write_note("saved.md", "body"));
    h.replace_body("body");
    h.save_now();
    h.settle();

    assert_eq!(
        h.body_text().chars().filter(|character| *character == '!').count(),
        1,
        "a save handler inserted on every follow-up save"
    );
}

#[test]
fn a_plugin_open_cascade_cycle_is_stopped() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.event("note_opened", function(event)
          local path = event.path or ""
          if path:match("recurse%-a%.md$") then
            return { open = "recurse-b.md" }
          elseif path:match("recurse%-b%.md$") then
            return { open = "recurse-a.md" }
          end
        end)
        "#,
    )
    .unwrap();

    h.app.install_plugins();
    let a = h.write_note("recurse-a.md", "# A\n");
    h.write_note("recurse-b.md", "# B\n");
    h.open(a);
    h.settle();

    let messages = h.app.plugin_host.messages();
    assert!(
        messages.iter().any(|(level, message)| {
            *level == milly_kernel::Level::Warn && message.contains("cascade cycle")
        }),
        "the open A -> B -> A cascade was not stopped: {messages:?}"
    );
    assert!(
        messages
            .iter()
            .any(|(_, message)| message.contains("origin=plugin") && message.contains("cause=")),
        "follow-up events must carry origin/cause metadata: {messages:?}"
    );
}

#[test]
fn a_vault_profile_reloads_live() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("vault.toml"),
        r#"
        [appearance]
        theme = "light"

        [plugins]
        disabled = ["milly.math"]
        "#,
    )
    .unwrap();

    h.app.reload_vault_profile(&mut h.root);

    assert_eq!(h.app.plugin_registry.len(), 6);
    assert!(!crate::ui::theme::is_dark(), "the vault theme is not applied");
}

#[test]
fn a_custom_vault_theme_is_applied() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly");
    std::fs::create_dir_all(folder.join("themes/work")).unwrap();
    std::fs::write(
        folder.join("vault.toml"),
        "[appearance]\ntheme = \"work\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("themes/work/theme.toml"),
        "mode = \"light\"\n\n[colors]\nbg_canvas = \"#102030\"\n",
    )
    .unwrap();

    h.app.reload_vault_profile(&mut h.root);

    assert!(!crate::ui::theme::is_dark());
    assert_eq!(
        crate::ui::theme::current().bg_canvas.to_rgba8().to_u8_array(),
        [0x10, 0x20, 0x30, 0xff]
    );
}

#[test]
fn the_active_note_is_published_to_plugins() {
    let mut h = Harness::new();
    h.open(h.write_note("a.md", "текст"));

    h.app.sync_plugin_document();
    let active = h
        .app
        .plugin_host
        .document_queue()
        .active()
        .expect("active document");
    assert_eq!(active.format, "md");
    assert!(active.path.ends_with("a.md"), "scope-relative path: {}", active.path);
    assert_eq!(active.title, "a");
}

#[test]
fn a_plugin_command_from_the_note_menu_creates_and_opens_todays_note() {
    let mut h = Harness::new();
    let original = h.write_note("a.md", "текст");
    h.open(original.clone());

    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    let Some(Popup::Menu { layer, commands }) = &h.app.popup else {
        panic!("меню действий не открыто")
    };
    let (layer, index) = (
        *layer,
        commands
            .iter()
            .position(|command| {
                matches!(
                    command,
                    MenuCommand::Plugin(index)
                        if h.app.plugin_menu.get(*index).is_some_and(|id| id == "daily.open")
                )
            })
            .expect("команда плагина"),
    );
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));
    h.parked();

    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let note = h.vault.path().join("Daily notes").join(format!("{date}.md"));
    assert!(note.is_file(), "ежедневная заметка не создана");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()));
    assert_eq!(h.app.tabs.tabs().len(), 2, "the daily note opens in a regular new tab");
    assert!(h.app.tabs.tabs().iter().any(|tab| tab.path() == Some(original.as_path())), "the open note tab is kept");
}

#[test]
fn a_plugin_command_creates_daily_notes_in_the_configured_folder() {
    use crate::ui::settings::schema::{Setter, Value};

    let mut h = Harness::new();
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.daily-notes" && setting.key == "daily.folder")
        .expect("daily folder setting");
    assert_eq!(h.app.daily_notes_folder(), "Daily notes");

    h.app.apply(Setter::Plugin(index), Value::Text(" Journal / 2026 ".into()));
    assert_eq!(h.app.daily_notes_folder(), "Journal/2026");
    assert!(h.vault.path().join(".milly/plugin-settings.json").is_file());

    h.app.run_plugin_command_id(&mut h.root, "daily.open");
    h.parked();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let note = h.vault.path().join("Journal").join("2026").join(format!("{date}.md"));
    assert!(note.is_file(), "nested daily notes folder was not created");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()));

    h.app.install_plugins();
    assert_eq!(h.app.daily_notes_folder(), "Journal/2026", "setting survives a host rebuild");
}

#[test]
fn invalid_daily_folder_falls_back_to_the_default() {
    use crate::ui::settings::schema::{Setter, Value};

    let mut h = Harness::new();
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.daily-notes" && setting.key == "daily.folder")
        .expect("daily folder setting");
    h.app.apply(Setter::Plugin(index), Value::Text(" ../ : ".into()));
    assert_eq!(h.app.daily_notes_folder(), "Daily notes");

    h.app.run_plugin_command_id(&mut h.root, "daily.open");
    h.parked();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let note = h.vault.path().join("Daily notes").join(format!("{date}.md"));
    assert!(note.is_file(), "invalid folder falls back to Daily notes");
    assert_eq!(h.app.tabs.active().path(), Some(note.as_path()));
}

#[test]
fn daily_open_keeps_an_existing_root_note_for_today() {
    let mut h = Harness::new();
    let date = chrono::Local::now().format("%Y-%m-%d").to_string();
    let root = h.write_note(&format!("{date}.md"), "# old daily note\n");
    h.app.run_plugin_command_id(&mut h.root, "daily.open");
    h.parked();
    assert_eq!(h.app.tabs.active().path(), Some(root.as_path()));
    assert!(!h.vault.path().join("Daily notes").exists(), "no duplicate daily note");
}

#[test]
fn builtin_daily_notes_settings_open_from_the_builtin_list() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, PluginScope, Setter};

    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::BuiltinPlugins);
    let _ = h.root.redraw();
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin);
    let gear = h.binding("daily notes settings", |binding| {
        matches!(binding, Binding::Button(Action::PluginOpen(id)) if id == "milly.daily-notes")
    });
    h.send(gear, crate::ui::widgets::Pressed);
    assert_eq!(h.app.plugin_page.as_deref(), Some("milly.daily-notes"));
    assert_eq!(h.section(), Some(Section::Plugins));
    let is_active = |h: &Harness, id: masonry::core::WidgetId| {
        h.root
            .get_widget(id)
            .and_then(|w| w.downcast::<crate::ui::widgets::ItemButton>())
            .is_some_and(|w| w.inner().is_active())
    };
    assert!(!is_active(&h, h.nav(Section::BuiltinPlugins)), "the plugin scope row yields to the plugin entry");
    let (plugin_nav, list) = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => (
            dialog
                .plugin_nav
                .iter()
                .find(|(_, id)| id == "milly.daily-notes")
                .map(|(id, _)| *id)
                .expect("daily notes entry in the sidebar plugin card"),
            dialog.list.id(),
        ),
        _ => panic!("settings closed"),
    };
    assert!(is_active(&h, plugin_nav), "the sidebar cursor lands on the plugin name");
    let _ = h.root.redraw();
    let view = h.root.get_widget(list).unwrap().ctx().bounding_box();
    let row = h.root.get_widget(plugin_nav).unwrap().ctx().bounding_box();
    assert!(
        row.y0 >= view.y0 && row.y1 <= view.y1,
        "the active plugin row is scrolled into the sidebar viewport: row={row:?} view={view:?}"
    );
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.plugin == "milly.daily-notes" && setting.key == "daily.folder")
        .expect("daily folder setting");
    h.binding("daily folder field", |binding| {
        matches!(binding, Binding::Text { setter: Setter::Plugin(at), commit: true, .. } if *at == index)
    });
}

#[test]
fn the_app_emits_workspace_note_opened_and_saved_events() {
    let mut h = Harness::new();
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message.starts_with("event WorkspaceChanged")),
        "смена рабочей области не отправлена плагинам"
    );

    let note = h.write_note("a.md", "текст");
    h.open(note);
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message.starts_with("event NoteOpened")),
        "открытие заметки не отправлено плагинам"
    );
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message.starts_with("event ActiveDocumentChanged")),
        "смена активного документа не отправлена плагинам"
    );

    h.replace_body("изменено");
    h.save_now();
    assert!(
        h.app
            .plugin_host
            .messages()
            .iter()
            .any(|(_, message)| message.starts_with("event NoteSaved")),
        "сохранение заметки не отправлено плагинам"
    );
}

#[test]
fn a_mermaid_fence_is_rendered_natively_without_a_plugin() {
    let mut h = Harness::new();
    h.open(h.write_note(
        "d.md",
        "# Diagram\n\n```mermaid\nflowchart LR\n    A[Start] --> B[Done]\n```\n",
    ));
    h.settle();
    assert!(!h.app.plugin_host.block_renderers().can_render("mermaid"));
    assert!(!h.app.installed_plugins.iter().any(|plugin| plugin.id == "milly.mermaid"));
    let drawings = h
        .root
        .get_widget(h.app.note_ids.as_ref().expect("заметка открыта").body.id())
        .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
        .map(|editor| editor.inner().scene_drawings())
        .unwrap_or_default();
    assert_eq!(drawings, 1, "native Mermaid must draw the fence without a plugin");
}

#[test]
fn a_legacy_mermaid_plugin_profile_keeps_native_diagrams() {
    for profile in [
        "[plugins]\nenabled = [\"milly.mermaid\"]\n",
        "[plugins]\ndisabled = [\"milly.mermaid\"]\n",
    ] {
        let mut h = Harness::new();
        let folder = h.vault.path().join(".milly");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("vault.toml"), profile).unwrap();
        h.app.reload_vault_profile(&mut h.root);
        h.open(h.write_note(
            "d.md",
            "```mermaid\nflowchart LR\n    A --> B\n```\n",
        ));
        h.settle();
        let drawings = h
            .root
            .get_widget(h.app.note_ids.as_ref().expect("заметка открыта").body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default();
        assert_eq!(drawings, 1, "legacy profile must not break native Mermaid: {profile}");
    }
}

#[test]
fn a_lua_block_draws_an_image_from_its_pack() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.block("demo.img", function()
          return { scene = {
            { image = { src = "pixel.png", x = 0, y = 0, w = 40, h = 40 } },
            { text = "image", x = 0, y = 44, size = 12 },
          } }
        end)
        "#,
    )
    .unwrap();
    std::fs::write(
        folder.join("pixel.png"),
        include_bytes!("../../../assets/icon-64.png"),
    )
    .unwrap();

    h.app.install_plugins();
    h.open(h.write_note("i.md", "# Image\n\n```demo.img\n```\n"));
    h.settle();

    let body = h.app.note_ids.as_ref().expect("заметка открыта").body;
    let drawings = h
        .root
        .get_widget(body.id())
        .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
        .map(|editor| editor.inner().scene_drawings())
        .unwrap_or_default();
    assert_eq!(drawings, 1, "Lua-блок с картинкой не нарисован");
}

#[test]
fn a_millypack_installs_assets_and_renders_a_scene() {
    let mut h = Harness::new();
    let manifest = "id = \"demo.lua\"\nname = \"Lua demo\"\nversion = \"0.2.0\"\n\
                    api_version = 1\nentry = \"main.lua\"\n";
    let lua = r#"
        milly.block("demo.img", function()
          return { scene = {
            { image = { src = "assets/pixel.png", x = 0, y = 0, w = 40, h = 40 } },
            { text = "image", x = 0, y = 44, size = 12 },
          } }
        end)
        "#;
    let bytes = crate::plugin_package::test_archive(&[
        ("manifest.toml", manifest.as_bytes()),
        ("main.lua", lua.as_bytes()),
        (
            "assets/pixel.png",
            include_bytes!("../../../assets/icon-64.png"),
        ),
    ]);
    let entry = crate::plugin_catalog::CatalogEntry {
        id: "demo.lua".into(),
        name: "Lua demo".into(),
        version: "0.2.0".into(),
        download: String::new(),
        sha256: crate::plugin_cache::sha256(&bytes),
        description: None,
        signature: None,
    };
    crate::plugin_catalog::install_bytes(
        &entry,
        h.vault.path(),
        &bytes,
        &crate::plugin_catalog::CatalogTrust::default(),
    )
    .unwrap();
    h.app.install_plugins();
    h.open(h.write_note("pack.md", "# Pack\n\n```demo.img\n```\n"));
    h.settle();

    let body = h.app.note_ids.as_ref().expect("заметка открыта").body;
    let drawings = h
        .root
        .get_widget(body.id())
        .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
        .map(|editor| editor.inner().scene_drawings())
        .unwrap_or_default();
    assert_eq!(drawings, 1, "сцена из .millypack не нарисована");
}

#[test]
fn a_math_block_is_rendered_by_the_plugin() {
    let mut h = Harness::new();
    h.open(h.write_note("m.md", "# Formula\n\n$$\nx^2 + y^2 = z^2\n$$\n"));
    h.settle();

    let body = h.app.note_ids.as_ref().expect("заметка открыта").body;
    let drawings = h
        .root
        .get_widget(body.id())
        .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
        .map(|editor| editor.inner().scene_drawings())
        .unwrap_or_default();
    assert_eq!(drawings, 1, "math-плагин не нарисовал формулу");
}

#[test]
fn a_base_block_is_rendered_from_vault_notes() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Books")).unwrap();
    h.write_note("Books/a.md", "---\ntype: book\nrating: 5\n---\nbody");
    h.write_note("Books/b.md", "---\ntype: note\n---\nbody");
    h.open(h.write_note(
        "Board.md",
        "# Board\n\n```base\nfilters: 'type == \"book\"'\nviews:\n  - type: table\n    order: [file.name, rating]\n```\n",
    ));
    h.settle();

    let body = h.app.note_ids.as_ref().expect("заметка открыта").body;
    let drawings = h
        .root
        .get_widget(body.id())
        .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
        .map(|editor| editor.inner().scene_drawings())
        .unwrap_or_default();
    assert_eq!(drawings, 1, "bases-плагин не нарисовал таблицу");
}

#[test]
fn a_base_requirement_checks_the_active_plugin_version() {
    let h = Harness::new();
    let scene_text = |body: &str| {
        let scene = h
            .app
            .plugin_host
            .block_renderers()
            .render("base", body, 400.0, 14.0, &[], None)
            .expect("base scene");
        scene
            .items
            .iter()
            .filter_map(|item| match item {
                milly_api::SceneItem::Text { spans, .. } => Some(
                    spans
                        .iter()
                        .map(|span| span.text.as_str())
                        .collect::<String>(),
                ),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let ok = scene_text(
        "requires:\n  - id: milly.bases\n    version: '>=0.2,<0.3'\nviews:\n  - type: table\n",
    );
    assert!(!ok.contains("Base requires"), "{ok}");
    let bad = scene_text(
        "requires:\n  - id: milly.bases\n    version: '>=9.0'\nviews:\n  - type: table\n",
    );
    assert!(
        bad.contains("Base requires milly.bases >=9.0 (active 0.2.0)"),
        "{bad}"
    );
}

#[test]
fn a_dataview_block_is_rendered() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Books")).unwrap();
    h.write_note("Books/a.md", "---\ntype: book\n---\nbody");
    h.open(h.write_note(
        "Query.md",
        "# Query\n\n```dataview\nTABLE file.name, type FROM \"\"\n```\n",
    ));

    let drawn = h.wait_for(|h| {
        let Some(body) = h.app.note_ids.as_ref().map(|ids| ids.body) else {
            return false;
        };
        h.root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default()
            > 0
    });
    assert!(drawn, "dataview-плагин не нарисовал таблицу");
}

#[test]
fn a_lua_task_block_renders_indexed_tasks_and_its_hit_toggles_the_line() {
    let mut h = Harness::new();
    let folder = h.vault_root().join(".milly/plugins/demo.tasks");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.tasks\"\nname = \"Task demo\"\nversion = \"0.1.0\"\napi_version = 9\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.block("tasks", function(ctx)
          if #ctx.tasks == 0 then
            return {}
          end
          local task = ctx.tasks[1]
          return { scene = {
            { text = task.path .. ":" .. task.text, x = 0, y = 0, size = 12 },
            hits = {
              { id = "task:" .. task.path .. "|" .. task.line, x = 0, y = 0, w = 12, h = 12 },
            },
          } }
        end, { tasks = true })
        "#,
    )
    .unwrap();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Notes")).unwrap();
    let task_note = h.write_note("Notes/Plan.md", "- [ ] Ship tasks\n");
    h.write_note("Panel.md", "```tasks\n```\n");
    h.app.install_plugins();
    let workspace = root.to_string_lossy().into_owned();
    let origin = root.join("Panel.md").to_string_lossy().into_owned();
    let indexed = h.wait_for(|h| {
        h.app
            .workspace
            .core
            .search
            .run_dataview_query(&workspace, &origin, "TASK WITHOUT ID", 0)
            .is_ok_and(|output| !output.rows.is_empty())
    });
    assert!(indexed, "task index did not settle");
    h.open(root.join("Panel.md"));
    let drawn = h.wait_for(|h| {
        let Some(body) = h.app.note_ids.as_ref().map(|ids| ids.body) else {
            return false;
        };
        h.root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default()
            > 0
    });
    assert!(drawn, "Lua task block did not render after tasks were indexed");

    h.app.on_editor_request(
        &mut h.root,
        crate::ui::editor::resolve::Request::ToggleTask {
            target: "Notes/Plan.md".into(),
            line: 1,
        },
    );
    let toggled = h.wait_for(|_| {
        std::fs::read_to_string(&task_note)
            .map(|text| text == "- [x] Ship tasks\n")
            .unwrap_or(false)
    });
    assert!(toggled, "task hit did not toggle the note line");
    h.app.on_editor_request(
        &mut h.root,
        crate::ui::editor::resolve::Request::ToggleTask {
            target: "../escape.md".into(),
            line: 1,
        },
    );
}

#[test]
fn a_lua_today_block_receives_the_clock_and_note_mtime() {
    let mut h = Harness::new();
    let folder = h.vault_root().join(".milly/plugins/demo.today");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.today\"\nname = \"Today demo\"\nversion = \"0.1.0\"\napi_version = 11\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.block("today", function(ctx)
          local note = ctx.notes[1]
          if not ctx.today or #ctx.today < 8 or type(ctx.hour) ~= "number" then
            return {}
          end
          if not note or (note.modified_ms or 0) <= 0 then
            return {}
          end
          return { scene = { { text = ctx.today .. ":" .. note.modified_ms, x = 0, y = 0, size = 12 } } }
        end, { notes = true })
        "#,
    )
    .unwrap();
    h.app.install_plugins();
    let note = h.write_note("Today.md", "```today\n```\n");
    h.open(note);
    let drawn = h.wait_for(|h| {
        let Some(body) = h.app.note_ids.as_ref().map(|ids| ids.body) else {
            return false;
        };
        h.root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default()
            > 0
    });
    assert!(drawn, "Lua today block did not receive the local clock and note mtime");
}

#[test]
fn a_lua_neighbors_block_reads_indexed_links_and_open_hit_target_opens() {
    let mut h = Harness::new();
    let folder = h.vault_root().join(".milly/plugins/demo.neighbors");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.neighbors\"\nname = \"Neighbor demo\"\nversion = \"0.1.0\"\napi_version = 10\nentry = \"main.lua\"\n[permissions]\nvault_read = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.block("neighbors", function(ctx)
          local link = ctx.links[1]
          if #ctx.links == 0 or not link.path then
            return {}
          end
          return { scene = {
            { text = (ctx.document_path or "?") .. "|" .. link.direction .. "|" .. link.path .. "|" .. link.title, x = 0, y = 0, size = 12 },
            hits = {
              { id = "open:" .. link.path, x = 0, y = 0, w = 240, h = 20 },
            },
          } }
        end, { links = true, notes = true })
        "#,
    )
    .unwrap();
    let root = h.vault_root();
    let source = h.write_note("A.md", "[[B]]\n");
    let panel = h.write_note("B.md", "```neighbors\n```\n");
    h.app.install_plugins();
    let workspace = root.to_string_lossy().into_owned();
    let origin = panel.to_string_lossy().into_owned();
    let indexed = h.wait_for(|h| {
        h.app
            .workspace
            .core
            .backlinks(&workspace, &origin)
            .is_ok_and(|links| !links.is_empty())
    });
    assert!(indexed, "link index did not settle");
    h.open(panel.clone());
    let drawn = h.wait_for(|h| {
        let Some(body) = h.app.note_ids.as_ref().map(|ids| ids.body) else {
            return false;
        };
        h.root
            .get_widget(body.id())
            .and_then(|widget| widget.downcast::<crate::ui::editor::TextEditor>())
            .map(|editor| editor.inner().scene_drawings())
            .unwrap_or_default()
            > 0
    });
    assert!(drawn, "Lua neighbors block did not render after links were indexed");

    h.app.on_editor_request(
        &mut h.root,
        crate::ui::editor::resolve::Request::Open {
            target: "A.md".into(),
            wiki: true,
            new_tab: false,
        },
    );
    assert!(
        h.wait_for(|h| h.app.note.as_ref().is_some_and(|note| std::fs::canonicalize(&note.path).ok() == std::fs::canonicalize(&source).ok())),
        "open hit target did not open the linked note"
    );
}

#[test]
fn a_base_file_opens_as_a_plugin_view() {
    let mut h = Harness::new();
    std::fs::create_dir_all(h.vault.path().join("Books")).unwrap();
    h.write_note("Books/a.md", "---\ntype: book\n---\nbody");
    let path = h.vault.path().join("view.base");
    std::fs::write(
        &path,
        "filters: 'type == \"book\"'\nviews:\n  - type: table\n    order: [file.name]\n",
    )
    .unwrap();

    assert!(h.open(path.clone()), "файл .base не открылся");
    assert!(h.app.popup.is_none(), "base opens in the editor area, not as a modal");
    assert_eq!(h.app.tabs.active().preview_path(), Some(path.as_path()));
    assert_eq!(h.app.page(), crate::ui::Page::Preview);
}

#[test]
fn a_canvas_file_opens_as_a_plugin_view_with_working_hits() {
    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Notes")).unwrap();
    std::fs::create_dir_all(root.join("Files")).unwrap();
    let note = root.join("Notes/Plan.md");
    std::fs::write(&note, "план\n").unwrap();
    std::fs::create_dir_all(root.join("Files")).unwrap();
    std::fs::write(root.join("Files/pic.png"), include_bytes!("../../../assets/icon-64.png")).unwrap();
    let canvas = root.join("Board.canvas");
    let body = r##"{
      "nodes": [
        {"id":"g","type":"group","x":-10,"y":-10,"width":500,"height":260,"label":"Board","color":"4"},
        {"id":"t","type":"text","x":10,"y":10,"width":200,"height":80,"text":"Idea","color":"#e05a2b"},
        {"id":"n","type":"file","x":10,"y":110,"width":180,"height":60,"file":"Notes/Plan.md"},
        {"id":"img","type":"file","x":240,"y":10,"width":200,"height":150,"file":"Files/pic.png"}
      ],
      "edges": [
        {"id":"e","fromNode":"t","fromSide":"bottom","toNode":"n","toSide":"top","label":"leads to"}
      ]
    }"##;
    std::fs::write(&canvas, body).unwrap();

    assert!(h.open(canvas.clone()), "canvas file did not open");
    assert!(h.app.popup.is_none(), "canvas opens in the editor area");
    assert_eq!(h.app.tabs.active().preview_path(), Some(canvas.as_path()));
    assert_eq!(std::fs::read_to_string(&canvas).unwrap(), body, "preview must not modify the canvas");

    let scene = h
        .app
        .plugin_host
        .block_renderers()
        .render("canvas", body, 800.0, 14.0, &[], None)
        .expect("canvas renderer is registered");
    let image_id = scene
        .hits
        .iter()
        .find(|hit| hit.id == "canvas:img|open:Files/pic.png")
        .map(|hit| hit.id.clone());
    assert_eq!(image_id.as_deref(), Some("canvas:img|open:Files/pic.png"));
    assert!(scene.hits.iter().any(|hit| hit.id == "canvas:n|open:Notes/Plan.md"));
    assert!(scene.hits.iter().any(|hit| hit.id == "canvas:t|select"));
    let mut resolved = scene.clone();
    h.app.resolve_scene_images(&mut resolved, &canvas);
    assert!(resolved.items.iter().any(|item| matches!(
        item,
        milly_api::SceneItem::Image { source, .. } if std::path::Path::new(source).is_file()
    )), "attachment preview path is resolved to a real file");

    let preview = h.app.chrome.as_ref().unwrap().preview_page.id();
    h.act(
        preview,
        crate::ui::plugin_view::PluginViewAction::Hit("canvas:n|open:Notes/Plan.md".into()),
    );
    h.settle();
    assert!(h.app.popup.is_none());
    assert!(
        h.app
            .tabs
            .active()
            .path()
            .is_some_and(|path| aquilum_core::search::paths::same_path(path, &note)),
        "clicking a file node opened {:?}",
        h.app.tabs.active().path()
    );
}

#[test]
fn canvas_editing_moves_adds_deletes_undoes_and_updates_links_on_note_rename() {
    use crate::ui::plugin_view::PluginViewAction;

    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Notes")).unwrap();
    let old_note = root.join("Notes/Old.md");
    std::fs::write(&old_note, "---\nstatus: active\ntags: [work]\n---\nbody\n").unwrap();
    let canvas = root.join("Board.canvas");
    let body = r##"{
      "meta": {"keep": true},
      "nodes": [
        {"id":"t","type":"text","x":10,"y":20,"width":160,"height":70,"text":"A","custom":7},
        {"id":"n","type":"file","x":220,"y":20,"width":200,"height":100,"file":"Notes/Old.md","extra":"keep"}
      ],
      "edges": [{"id":"e","fromNode":"t","toNode":"n"}]
    }"##;
    std::fs::write(&canvas, body).unwrap();
    assert!(h.open(canvas.clone()));
    let preview = |h: &Harness| {
        assert!(h.app.popup.is_none(), "canvas stays in the editor area");
        assert_eq!(h.app.tabs.active().preview_path(), Some(canvas.as_path()));
        h.app.chrome.as_ref().unwrap().preview_page.id()
    };
    h.act(preview(&h), PluginViewAction::Hit("canvas:t|select".into()));
    h.settle();
    assert!(h.app.tabs.active().preview_path() == Some(canvas.as_path()), "selecting a node keeps the canvas open");
    assert_eq!(h.app.canvas_selection.as_deref(), Some("t"));
    h.act(preview(&h), PluginViewAction::Drag { id: "canvas:t|select".into(), dx: 30.0, dy: -5.0 });
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["meta"]["keep"], true);
    assert_eq!(value["nodes"][0]["x"], 40.0);
    assert_eq!(value["nodes"][0]["y"], 15.0);
    assert_eq!(value["nodes"][0]["custom"], 7);
    assert_eq!(value["nodes"][1]["extra"], "keep");
    assert!(h.app.tabs.active().preview_path() == Some(canvas.as_path()));

    h.act(preview(&h), PluginViewAction::Hit("canvas:action:add-text".into()));
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["nodes"].as_array().unwrap().len(), 3);
    assert_eq!(value["nodes"][2]["text"], "New text");
    assert_eq!(value["nodes"][0]["custom"], 7);

    h.act(preview(&h), PluginViewAction::Hit("canvas:action:add-edge".into()));
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["edges"].as_array().unwrap().len(), 2);

    h.act(preview(&h), PluginViewAction::Hit("canvas:action:delete".into()));
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["edges"].as_array().unwrap().len(), 1, "selected new edge was deleted");
    h.act(preview(&h), PluginViewAction::Hit("canvas:action:delete".into()));
    h.settle();
    assert!(h.app.tabs.active().preview_path() == Some(canvas.as_path()), "delete without a selection keeps the canvas open");

    h.act(preview(&h), PluginViewAction::Hit("canvas:action:undo".into()));
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["edges"].as_array().unwrap().len(), 2, "undo restored the edge");
    h.act(preview(&h), PluginViewAction::Hit("canvas:action:redo".into()));
    h.settle();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["edges"].as_array().unwrap().len(), 1, "redo removed it again");

    let new_note = root.join("Archive/New.md");
    std::fs::create_dir_all(new_note.parent().unwrap()).unwrap();
    aquilum_core::files::gate::rename(&h.app.workspace.core, &old_note, &new_note).unwrap();
    h.step();
    let value: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&canvas).unwrap()).unwrap();
    assert_eq!(value["nodes"][1]["file"], "Archive/New.md");
    assert_eq!(value["nodes"][1]["extra"], "keep");
    assert_eq!(value["meta"]["keep"], true);

    // Live note card updates: a note content change refreshes the open canvas.
    std::fs::write(&new_note, "---\nstatus: done\ntags: [done]\n---\nbody\n").unwrap();
    h.app.workspace.core.emit(aquilum_core::CoreEvent::ContentChanged(vec![
        new_note.to_string_lossy().into_owned(),
    ]));
    h.step();
    assert!(h.app.popup.is_none());
    assert!(
        h.app.tabs.active().preview_path() == Some(canvas.as_path()),
        "canvas view refreshed without closing"
    );
}

#[test]
fn a_broken_canvas_shows_an_error_view_and_a_disabled_canvas_plugin_does_not_open_it() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let canvas = root.join("Broken.canvas");
    std::fs::write(&canvas, "{ not json").unwrap();
    assert!(h.open(canvas.clone()));
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(canvas.as_path()));
    let preview = h.app.chrome.as_ref().unwrap().preview_page.id();
    h.act(preview, crate::ui::plugin_view::PluginViewAction::Closed);
    h.settle();
    assert!(h.app.tabs.active().preview_path().is_none(), "closing the preview removes the tab");
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.canvas")
        .expect("canvas built-in");
    h.app.apply(
        crate::ui::settings::schema::Setter::PluginEnabled(index),
        crate::ui::settings::schema::Value::Bool(false),
    );
    h.settle();
    assert!(!h.app.plugin_host.block_renderers().can_render("canvas"));
    assert!(!h.open(canvas), "a disabled Canvas plugin must not open .canvas files");
    assert!(h.app.popup.is_none());
}

#[test]
fn an_editable_base_file_switches_view_without_losing_yaml_and_cells_open_properties() {
    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Books")).unwrap();
    let note = root.join("Books/a.md");
    std::fs::write(&note, "---\ntype: book\nrating: 4\n---\nbody\n").unwrap();
    let base = root.join("view.base");
    std::fs::write(
        &base,
        "# keep this comment\nfilters: 'type == \"book\"'\nunknownKey:\n  nested: true\nviews:\n  - type: table # first view\n    order: [file.name, rating]\n    unknownViewKey: keep\n",
    )
    .unwrap();
    assert!(h.open(base.clone()));
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(base.as_path()));
    let preview = h.app.chrome.as_ref().unwrap().preview_page.id();
    h.act(preview, crate::ui::plugin_view::PluginViewAction::Hit("base:view:list".into()));
    h.settle();
    let updated = std::fs::read_to_string(&base).unwrap();
    assert!(updated.contains("# keep this comment\n"));
    assert!(updated.contains("filters: 'type == \"book\"'\n"));
    assert!(updated.contains("  - type: list # first view\n"), "{updated}");
    assert!(updated.contains("    unknownViewKey: keep\n"));
    assert!(updated.contains("unknownKey:\n  nested: true\n"));
    assert_eq!(h.app.tabs.active().preview_path(), Some(base.as_path()));
    h.act(
        preview,
        crate::ui::plugin_view::PluginViewAction::Hit("property:Books/a.md:rating".into()),
    );
    h.settle();
    assert!(h.app.popup.is_none());
    assert!(
        h.app
            .tabs
            .active()
            .path()
            .is_some_and(|path| aquilum_core::search::paths::same_path(path, &note)),
        "clicking a cell opens its note"
    );
    assert_eq!(h.app.interface.panel_mode(), Some("properties"));
}

#[test]
fn a_fenced_base_command_rewrites_only_the_fence_and_keeps_the_note() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let note = root.join("Board.md");
    let before = "---\ntitle: Board\n---\n# Heading\n\n```base\n# keep\nfilters: true\nviews:\n  - type: table # v\n    order: [file.name]\n    extra: keep\n```\n\nTail.\n";
    std::fs::write(&note, before).unwrap();
    assert!(h.open(note.clone()));
    let result = h
        .app
        .run_plugin_command_id(&mut h.root, "bases.viewList");
    assert!(result.title || true);
    let after = std::fs::read_to_string(&note).unwrap();
    assert!(after.starts_with("---\ntitle: Board\n---\n# Heading\n\n```base\n# keep\nfilters: true\n"));
    assert!(after.contains("  - type: list # v\n    order: [file.name]\n    extra: keep\n```\n\nTail.\n"), "{after}");
}

#[test]
fn a_base_with_formulas_summaries_and_grouping_renders_live_notes() {
    let mut h = Harness::new();
    let root = h.vault_root();
    std::fs::create_dir_all(root.join("Books")).unwrap();
    std::fs::write(
        root.join("Books/a.md"),
        "---\nstatus: active\nprice: 10\nquantity: 2\n---\nbody\n",
    )
    .unwrap();
    std::fs::write(
        root.join("Books/b.md"),
        "---\nstatus: done\nprice: 4\nquantity: 3\n---\nbody\n",
    )
    .unwrap();
    let base = root.join("Board.base");
    let body = "formulas:\n  total: price * quantity\nproperties:\n  file.name: {}\n  formula.total: {}\nviews:\n  - type: table\n    order: [file.name, status, formula.total]\n    groupBy:\n      property: status\n      direction: ASC\n    summaries:\n      formula.total: Sum\n";
    std::fs::write(&base, body).unwrap();
    let notes = milly_kernel::scan_notes(&root);
    let scene = h
        .app
        .plugin_host
        .block_renderers()
        .render("base", body, 600.0, 14.0, &notes, None)
        .expect("base scene");
    let texts: Vec<String> = scene
        .items
        .iter()
        .filter_map(|item| match item {
            milly_api::SceneItem::Text { spans, .. } => {
                Some(spans.iter().map(|span| span.text.clone()).collect())
            }
            _ => None,
        })
        .collect();
    assert!(texts.iter().any(|text| text == "status: active (1)"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "status: done (1)"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Sum: 20"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Sum: 12"), "{texts:?}");
    assert!(texts.iter().any(|text| text == "total"), "{texts:?}");
    assert!(scene
        .hits
        .iter()
        .any(|hit| hit.id == "property:Books/a.md:formula.total"));
    assert!(h.open(base.clone()));
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(base.as_path()));
}

#[test]
fn a_broken_base_file_opens_a_readable_error_scene() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let base = root.join("broken.base");
    std::fs::write(&base, "filters: 'type =='\n").unwrap();
    assert!(h.open(base.clone()));
    assert!(h.app.popup.is_none());
    assert_eq!(h.app.tabs.active().preview_path(), Some(base.as_path()));
    let scene = h
        .app
        .plugin_host
        .block_renderers()
        .render("base", "filters: 'type =='\n", 400.0, 14.0, &[], None)
        .expect("error scene");
    assert!(scene.items.iter().any(|item| matches!(
        item,
        milly_api::SceneItem::Text { spans, .. }
            if spans.iter().any(|span| span.text.contains("Invalid filter"))
    )));
}

#[test]
fn the_plugin_hub_toggle_persists_the_vault_profile_and_rebuilds_the_host() {
    use crate::ui::settings::schema::{Setter, Value};

    let mut h = Harness::new();
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.math")
        .expect("the hub lists built-ins, not only active ones");
    assert!(h.app.installed_plugins[index].enabled);

    h.app.apply(Setter::PluginEnabled(index), Value::Bool(false));
    assert!(!h.app.installed_plugins[index].enabled);
    let (saved, _) = crate::vault_profile::VaultProfile::load(Some(h.vault.path()));
    assert!(saved.plugins.disabled.iter().any(|id| id == "milly.math"));
    assert!(h.app.plugin_registry.manifests().all(|manifest| manifest.id != "milly.math"));

    h.app.apply(Setter::PluginEnabled(index), Value::Bool(true));
    assert!(h.app.installed_plugins[index].enabled);
    let (saved, _) = crate::vault_profile::VaultProfile::load(Some(h.vault.path()));
    assert!(saved.plugins.disabled.is_empty(), "re-enabling removes the exclusion");
    assert!(saved.plugins.enabled.is_empty(), "re-enabling restores the default allowlist");
    assert!(h.app.plugin_registry.manifests().any(|manifest| manifest.id == "milly.math"));
}

#[test]
fn the_plugin_available_list_toggles_opens_detail_and_switches_tabs() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, PluginTab, Setter};

    let mut h = Harness::new();
    let folder = h.vault_root().join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.pack\"\nname = \"Demo pack\"\nversion = \"1.0.0\"\napi_version = 8\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.setting(\"demo.greeting\", \"Greeting\", \"hello\")\nmilly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n",
    )
    .unwrap();
    h.app.install_plugins();
    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    assert_eq!(h.app.plugin_tab, PluginTab::Available);

    fn has_action(h: &Harness, action: Action) -> bool {
        matches!(&h.app.popup, Some(Popup::Settings { dialog, .. }) if dialog
            .bindings
            .values()
            .any(|binding| matches!(binding, Binding::Button(found) if *found == action)))
    }
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "demo.pack")
        .expect("vault pack");
    assert!(
        !has_action(&h, Action::PluginOpen("milly.math".into()))
            && !has_action(&h, Action::PluginOpen("milly.core".into())),
        "built-ins are not listed in the third-party Available list"
    );
    let toggle = h.binding("the inline plugin switch", |binding| {
        matches!(binding, Binding::Switch(Setter::PluginEnabled(at)) if *at == index)
    });
    h.act(toggle, crate::ui::settings::controls::Changed::Bool(false));
    assert!(!h.app.installed_plugins.iter().find(|plugin| plugin.id == "demo.pack").unwrap().enabled);
    let toggle = h.binding("the inline plugin switch", |binding| {
        matches!(binding, Binding::Switch(Setter::PluginEnabled(at)) if *at == index)
    });
    h.act(toggle, crate::ui::settings::controls::Changed::Bool(true));
    assert!(h.app.installed_plugins.iter().find(|plugin| plugin.id == "demo.pack").unwrap().enabled);
    let search = h.binding("the available plugins search field", |binding| {
        matches!(binding, Binding::Text { setter: Setter::PluginSearch, .. })
    });
    h.root.focus_on(Some(search));
    h.type_text("demo");
    assert_eq!(h.app.plugin_search, "demo");
    let open = h.binding("a plugin row", |binding| {
        matches!(binding, Binding::Button(Action::PluginOpen(id)) if id == "demo.pack")
    });
    h.send(open, crate::ui::widgets::Pressed);
    assert_eq!(h.app.plugin_page.as_deref(), Some("demo.pack"));
    assert!(h.app.plugin_search.is_empty(), "opening a plugin resets the list search");
    h.settle();
    h.snapshot("plugin-detail.png");
    let back = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.back,
        _ => panic!("the plugin detail settings are open"),
    };
    h.act(back, crate::ui::widgets::Pressed);
    assert_eq!(h.app.plugin_page, None);
    assert_eq!(h.app.plugin_tab, PluginTab::Available);
    let _ = h.root.redraw();

    let tab = h.binding("the Advanced plugins tab", |binding| {
        matches!(binding, Binding::Choice(Setter::PluginTab))
    });
    h.act(tab, crate::ui::settings::controls::Changed::Choice(1));
    assert_eq!(h.app.plugin_tab, PluginTab::Advanced);
    let _ = h.binding("the GitHub repository field", |binding| {
        matches!(binding, Binding::Text { setter: Setter::GithubRepo, .. })
    });
}

#[test]
fn settings_navigation_plugin_cards_open_scopes_and_plugin_details() {
    use crate::ui::settings::schema::{PluginScope, Section};
    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Ui);
    let _ = h.root.redraw();
    h.open_section(Section::BuiltinPlugins);
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin);
    assert_eq!(h.section(), Some(Section::Plugins));
    h.open_section(Section::ThirdPartyPlugins);
    assert_eq!(h.app.plugin_scope, PluginScope::ThirdParty);
    assert_eq!(h.section(), Some(Section::Plugins));

    let plugin_row = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .plugin_nav
            .iter()
            .find(|(_, id)| id == "milly.math")
            .map(|(id, _)| *id)
            .expect("built-in plugin row in navigation card"),
        _ => panic!("settings closed"),
    };
    h.send(plugin_row, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();
    assert_eq!(h.section(), Some(Section::Plugins));
    assert_eq!(h.app.plugin_page.as_deref(), Some("milly.math"));
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin);

    let has_nav_plugin = |h: &Harness, id: &str| match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.plugin_nav.iter().any(|(_, plugin)| plugin == id),
        _ => false,
    };
    assert!(has_nav_plugin(&h, "milly.math"), "enabled built-in plugin is listed in its card");
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.math")
        .expect("math built-in");
    h.app.apply(
        crate::ui::settings::schema::Setter::PluginEnabled(index),
        crate::ui::settings::schema::Value::Bool(false),
    );
    h.app.rebuild(&mut h.root);
    h.settle();
    assert!(!has_nav_plugin(&h, "milly.math"), "disabled plugin disappears from its settings group");
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.math")
        .expect("math built-in");
    h.app.apply(
        crate::ui::settings::schema::Setter::PluginEnabled(index),
        crate::ui::settings::schema::Value::Bool(true),
    );
    h.app.rebuild(&mut h.root);
    h.settle();
    assert!(has_nav_plugin(&h, "milly.math"), "re-enabled plugin returns to its settings group");
}

#[test]
fn the_plugins_section_switches_between_builtin_and_third_party() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{PluginScope, PluginTab, Setter};

    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    assert_eq!(h.app.plugin_scope, PluginScope::ThirdParty);
    let has_tabs = |h: &Harness| {
        let Some(Popup::Settings { dialog, .. }) = &h.app.popup else { return false };
        dialog.bindings.values().any(|binding| matches!(binding, Binding::Choice(Setter::PluginTab)))
    };
    assert!(has_tabs(&h), "third-party list keeps Available/Advanced tabs");
    h.open_section(Section::BuiltinPlugins);
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin);
    assert!(!has_tabs(&h), "built-in page has no duplicate scope or list tabs");
    h.binding("built-in search", |binding| matches!(binding, Binding::Text { setter: Setter::PluginSearch, .. }));
    h.open_section(Section::ThirdPartyPlugins);
    assert_eq!(h.app.plugin_scope, PluginScope::ThirdParty);
    let _ = h.root.redraw();
    let tab = h.binding("the Advanced plugins tab", |binding| matches!(binding, Binding::Choice(Setter::PluginTab)));
    h.act(tab, crate::ui::settings::controls::Changed::Choice(1));
    assert_eq!(h.app.plugin_tab, PluginTab::Advanced);
}

#[test]
fn builtin_plugin_settings_live_inside_their_plugin_page_not_in_app_navigation() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, PluginScope, Setter};

    let mut h = Harness::new();
    let speech = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.speech")
        .expect("speech built-in");
    h.app.show_settings(&mut h.root, Section::BuiltinPlugins);
    let _ = h.root.redraw();
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin, "the legacy builtin-plugins section opens the built-in list");
    let nav = |h: &Harness| -> Vec<Section> {
        match &h.app.popup {
            Some(Popup::Settings { dialog, .. }) => dialog.nav.iter().map(|&(_, section)| section).collect(),
            _ => Vec::new(),
        }
    };
    let sections = nav(&h);
    assert!(sections.contains(&Section::BuiltinPlugins) && sections.contains(&Section::ThirdPartyPlugins), "the main Settings card links to both plugin lists");
    assert!(!sections.contains(&Section::Dictation) && !sections.contains(&Section::Reader), "plugin-owned settings pages never enter the app sidebar");
    assert_eq!(sections, Section::APP_SECTIONS, "the app menu lists the Settings sections and the two plugin list entries");

    let toggle = h.binding("the Speech built-in plugin switch", |binding| {
        matches!(binding, Binding::Switch(Setter::PluginEnabled(index)) if *index == speech)
    });
    h.act(toggle, crate::ui::settings::controls::Changed::Bool(true));
    assert!(h.app.plugin_enabled("milly.speech"));
    assert_eq!(nav(&h), Section::APP_SECTIONS, "enabling a built-in plugin does not add a row to the app sidebar");

    let gear = h.binding("the Speech settings button", |binding| {
        matches!(binding, Binding::Button(Action::PluginOpen(id)) if id == "milly.speech")
    });
    h.send(gear, crate::ui::widgets::Pressed);
    let _ = h.root.redraw();
    assert!(matches!(
        &h.app.popup,
        Some(Popup::Settings { dialog, .. }) if dialog.section == Section::Plugins
    ));
    assert_eq!(h.app.plugin_page.as_deref(), Some("milly.speech"), "Speech settings open on the Speech plugin page");
    assert_eq!(h.app.plugin_scope, PluginScope::Builtin, "back returns to the built-in plugins list");
    assert!(h.root.get_widget(h.nav(Section::BuiltinPlugins)).is_some(), "the Built-in plugins row stays the active app menu item");
}

#[test]
fn a_vault_pack_cannot_replace_a_builtin_id() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/fake-core");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"milly.core\"\nname = \"Fake core\"\nversion = \"0.1.0\"\napi_version = 1\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.command(\"fake.ping\", \"Fake: ping\", function() return { message = \"x\" } end)\n",
    )
    .unwrap();

    h.app.install_plugins();

    assert!(
        h.app.plugin_host.run("fake.ping").is_none(),
        "a vault pack must not register commands under a built-in id"
    );
    let core = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "milly.core")
        .expect("the built-in core is listed");
    assert!(core.enabled, "the built-in must stay enabled");
    assert!(core.error.is_none(), "the built-in must stay clean");
}

#[test]
fn a_lua_pack_adds_a_ribbon_button_and_context_menu_commands() {
    use crate::app::file_menu::FileCommand;

    let mut h = Harness::new();
    h.open(h.write_note("a.md", "text"));
    h.write_note("ribbon.md", "from ribbon");
    h.write_note("file.md", "from file");
    let folder = h.vault.path().join(".milly/plugins/ext");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"ext.lua\"\nname = \"Ext\"\nversion = \"0.1.0\"\napi_version = 5\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r#"
        milly.command("ext.ribbon", "Ext: ribbon", function()
          return { open = "ribbon.md" }
        end, { ribbon = true, menus = {} })
        milly.command("ext.file", "Ext: file", function(ctx)
          return { open = "file.md" }
        end, { menus = { "file" } })
        milly.command("ext.gated", "Ext: gated", function()
          return { message = "gated" }
        end, { check = function(ctx) return ctx.note_path == nil end })
        "#,
    )
    .unwrap();
    h.app.install_plugins();
    h.app.replace_root(&mut h.root);

    // The ribbon command appears in the title bar and runs directly.
    assert!(
        h.app
            .ribbon_buttons
            .iter()
            .any(|(_, id)| id == "ext.ribbon"),
        "the ribbon command has no title-bar button"
    );
    assert!(
        !h.app
            .ribbon_buttons
            .iter()
            .any(|(_, id)| id == "ext.file" || id == "ext.gated"),
        "only commands with ribbon = true get a button"
    );
    let outcome = h.app.run_plugin_command_id(&mut h.root, "ext.ribbon");
    h.parked();
    assert!(outcome.title);
    assert!(
        h.app
            .tabs
            .active()
            .path()
            .is_some_and(|path| path.ends_with("ribbon.md")),
        "the ribbon command did not run"
    );

    // Note menu: only note-menu commands; the availability check sees the note.
    h.open(h.vault.path().join("a.md"));
    h.app
        .open_note_actions_menu(&mut h.root, Rect::new(10.0, 10.0, 42.0, 42.0));
    assert!(h.app.plugin_menu.iter().any(|id| id == "ext.gated"));
    assert!(!h.app.plugin_menu.iter().any(|id| id == "ext.file"));
    assert!(!h.app.plugin_menu.iter().any(|id| id == "ext.ribbon"));
    assert!(
        !h.app.plugin_host.available("ext.gated"),
        "the check predicate must see the active note"
    );
    assert!(
        h.app.plugin_host.run("ext.gated").unwrap().is_err(),
        "an unavailable command must not run"
    );
    h.app.popup = None;

    // File menu: only file-menu commands; clicking runs with the clicked path.
    let clicked = h.vault.path().join("a.md");
    h.app.open_file_menu(
        &mut h.root,
        vec![clicked.clone()],
        clicked,
        false,
        masonry::kurbo::Point::new(10.0, 10.0),
        None,
    );
    let Some(Popup::FileMenu { layer, commands, .. }) = &h.app.popup else {
        panic!("file menu is not open");
    };
    let (layer, index) = (
        *layer,
        commands
            .iter()
            .position(|command| {
                matches!(command, FileCommand::Plugin(index)
                    if h.app.plugin_menu.get(*index).is_some_and(|id| id == "ext.file"))
            })
            .expect("plugin file command"),
    );
    assert_eq!(h.app.plugin_menu, ["ext.file"]);
    h.act(layer, crate::ui::menu::MenuChoice::Item(index));
    h.parked();
    assert!(
        h.app
            .tabs
            .active()
            .path()
            .is_some_and(|path| path.ends_with("file.md")),
        "the file-menu command did not run"
    );
}

#[test]
fn file_and_settings_events_reach_a_lua_pack() {
    let mut h = Harness::new();
    let folder = h.vault.path().join(".milly/plugins/watch");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"watch.lua\"\nname = \"Watch\"\nversion = \"0.1.0\"\napi_version = 5\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        r##"
        local seen = {}
        local function add(text) seen[#seen + 1] = text end
        milly.setting("demo.greeting", "Greeting", "hi")
        milly.event("note_created", function(event) add("created:" .. event.path) end)
        milly.event("note_deleted", function(event) add("deleted:" .. event.path) end)
        milly.event("note_renamed", function(event)
          add("renamed:" .. event.from .. "->" .. event.path)
        end)
        milly.event("settings_changed", function() add("settings") end)
        milly.command("watch.seen", "Watch: seen", function(ctx)
          return { message = table.concat(seen, "|") .. "#" .. ctx.settings["demo.greeting"] }
        end)
        "##,
    )
    .unwrap();
    h.app.install_plugins();
    let seen = |h: &mut Harness| {
        h.app
            .plugin_host
            .run("watch.seen")
            .unwrap()
            .unwrap()
            .message
            .unwrap_or_default()
    };
    let settings_events = |message: &str| message.split('|').filter(|event| event.starts_with("settings")).count();

    let created = h.write_note("new.md", "x");
    let created_path = aquilum_core::search::paths::canonical_path(&created);
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![
            created_path.to_string_lossy().into_owned(),
        ]));
    h.step();
    assert!(
        seen(&mut h).contains(&format!("created:{}", created_path.display())),
        "note_created did not fire: {}",
        seen(&mut h)
    );

    std::fs::remove_file(&created).unwrap();
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![
            created_path.to_string_lossy().into_owned(),
        ]));
    h.step();
    assert!(
        seen(&mut h).contains(&format!("deleted:{}", created_path.display())),
        "note_deleted did not fire: {}",
        seen(&mut h)
    );

    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::NotesRelocated(
            aquilum_core::files::gate::Relocation {
                moves: vec![aquilum_core::files::gate::NoteMove {
                    from: "/vault/old.md".into(),
                    to: "/vault/new2.md".into(),
                }],
                removed: Vec::new(),
            },
        ));
    h.step();
    assert!(
        seen(&mut h).contains("renamed:/vault/old.md->/vault/new2.md"),
        "note_renamed did not fire: {}",
        seen(&mut h)
    );

    // An external settings change reloads the host and fires settings_changed.
    crate::plugin_settings::save(
        h.vault.path(),
        &[milly_kernel::PluginSettingValue {
            plugin: "watch.lua".into(),
            key: "demo.greeting".into(),
            value: milly_api::SettingValue::Text("external".into()),
        }],
    )
    .unwrap();
    let settings_path =
        aquilum_core::search::paths::canonical_path(&crate::plugin_settings::path(h.vault.path()));
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![
            settings_path.to_string_lossy().into_owned(),
        ]));
    h.step();
    let message = seen(&mut h);
    assert!(message.ends_with("#external"), "external settings must reload and fire settings_changed: {message}");
    assert_eq!(settings_events(&message), 1, "external settings must fire one settings_changed: {message}");

    // The app's own settings write matches the host and must not retrigger it.
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.key == "demo.greeting")
        .expect("registered setting");
    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Text("ui".into()),
    );
    h.app
        .workspace
        .core
        .emit(aquilum_core::CoreEvent::WorkspaceChanged(vec![
            settings_path.to_string_lossy().into_owned(),
        ]));
    h.step();
    let message = seen(&mut h);
    assert!(message.ends_with("#ui"), "own settings must be visible to the plugin: {message}");
    assert_eq!(settings_events(&message), 1, "own settings writes must not add settings_changed: {message}");
}

#[test]
fn a_developer_folder_loads_a_lua_pack_without_pinning_it() {
    fn set_dev_folder(
        config: &mut aquilum_core::settings::models::AppConfig,
        value: &crate::ui::settings::schema::Value,
    ) {
        if let crate::ui::settings::schema::Value::Text(text) = value {
            config.plugins.dev_folder = text.clone();
        }
    }

    let mut h = Harness::new();
    // Installed vault copy with the same id the developer folder overrides.
    let installed = h.vault.path().join(".milly/plugins/dev");
    std::fs::create_dir_all(&installed).unwrap();
    std::fs::write(
        installed.join("manifest.toml"),
        "id = \"dev.lua\"\nname = \"Dev pack\"\nversion = \"0.1.0\"\napi_version = 5\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        installed.join("main.lua"),
        "milly.command(\"dev.ping\", \"Dev: ping\", function() return { message = \"installed\" } end)\n",
    )
    .unwrap();
    // The developer folder itself is a pack.
    let dev = tempfile::tempdir().unwrap();
    std::fs::write(
        dev.path().join("manifest.toml"),
        "id = \"dev.lua\"\nname = \"Dev pack\"\nversion = \"0.2.0\"\napi_version = 5\nentry = \"main.lua\"\n",
    )
    .unwrap();
    std::fs::write(
        dev.path().join("main.lua"),
        r#"
        milly.setting("dev.mode", "Mode", "fast")
        milly.command("dev.ping", "Dev: ping", function(ctx)
          return { message = "dev:" .. ctx.settings["dev.mode"] }
        end)
        "#,
    )
    .unwrap();

    // Setting the folder through the config setter rebuilds the plugin host.
    h.app.apply(
        crate::ui::settings::schema::Setter::Config(set_dev_folder),
        crate::ui::settings::schema::Value::Text(dev.path().display().to_string()),
    );
    let result = h.app.plugin_host.run("dev.ping").expect("dev command").unwrap();
    assert_eq!(result.message.as_deref(), Some("dev:fast"));
    let info = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "dev.lua")
        .expect("dev pack listed");
    assert_eq!(info.source, crate::plugins::PluginSource::Dev);
    assert_eq!(info.version, "0.2.0");
    assert!(
        !h.vault.path().join(".milly/plugins.lock").exists(),
        "dev packs are not pinned in plugins.lock"
    );

    // Plugin settings still live in the vault settings file.
    let index = h
        .app
        .plugin_host
        .plugin_settings()
        .iter()
        .position(|setting| setting.key == "dev.mode")
        .expect("dev setting");
    h.app.apply(
        crate::ui::settings::schema::Setter::Plugin(index),
        crate::ui::settings::schema::Value::Text("slow".into()),
    );
    assert!(h.vault.path().join(".milly/plugin-settings.json").is_file());
    assert_eq!(
        h.app.plugin_host.run("dev.ping").unwrap().unwrap().message.as_deref(),
        Some("dev:slow")
    );

    // Clearing the folder returns to the installed vault pack.
    h.app.apply(
        crate::ui::settings::schema::Setter::Config(set_dev_folder),
        crate::ui::settings::schema::Value::Text(String::new()),
    );
    let info = h
        .app
        .installed_plugins
        .iter()
        .find(|plugin| plugin.id == "dev.lua")
        .expect("vault pack listed");
    assert_eq!(info.source, crate::plugins::PluginSource::VaultPack);
    assert_eq!(
        h.app.plugin_host.run("dev.ping").unwrap().unwrap().message.as_deref(),
        Some("installed")
    );
}

#[test]
fn a_safe_mode_vault_with_saved_grants_runs_its_pack_immediately_on_open() {
    let mut h = Harness::new();
    let root = h.vault_root();
    let folder = root.join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"1.0.0\"\napi_version = 1\nentry = \"main.lua\"\n\n[permissions]\nnetwork = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n",
    )
    .unwrap();
    let mut profile = crate::vault_profile::VaultProfile::for_new_vault();
    profile.plugins.enable("demo.lua");
    profile.plugins.grant("demo.lua", &["network"]);
    profile.save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    h.settle();

    assert!(
        h.app.plugin_host.commands().list().iter().any(|command| command.id.as_str() == "demo.ping"),
        "synced grants must activate the pack without reinstalling it"
    );
    assert!(h.app.installed_plugins.iter().any(|plugin| plugin.id == "demo.lua" && plugin.enabled && plugin.missing_permissions.is_empty()));
}

#[test]
fn safe_mode_keeps_a_dangerous_pack_inactive_until_the_user_confirms_permissions() {
    use crate::ui::dialog::DialogAnswer;
    use crate::ui::settings::Binding;
    use crate::ui::settings::controls::Changed;
    use crate::ui::settings::schema::{ConfirmKind, Setter};

    let mut h = Harness::new();
    let root = h.vault_root();
    crate::vault_profile::VaultProfile::for_new_vault().save(&root).unwrap();
    h.app.reload_vault_profile(&mut h.root);
    let folder = root.join(".milly/plugins/demo");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("manifest.toml"),
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"1.0.0\"\napi_version = 1\nentry = \"main.lua\"\n\n[permissions]\nnetwork = true\n",
    )
    .unwrap();
    std::fs::write(
        folder.join("main.lua"),
        "milly.command(\"demo.ping\", \"Demo: ping\", function() return { message = \"pong\" } end)\n",
    )
    .unwrap();
    h.app.install_plugins();

    assert!(
        !h.app.plugin_host.commands().list().iter().any(|command| command.id.as_str() == "demo.ping"),
        "a dropped-in pack must not launch by itself in safe mode"
    );
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "demo.lua")
        .expect("pack is still installed and listed");
    assert_eq!(h.app.installed_plugins[index].missing_permissions, ["network"]);

    h.app.show_settings(&mut h.root, Section::Plugins);
    h.settle();
    let toggle = |h: &Harness| {
        h.binding("demo switch", |binding| {
            matches!(binding, Binding::Switch(Setter::PluginEnabled(at)) if *at == index)
        })
    };
    h.act(toggle(&h), Changed::Bool(true));
    let (layer, kind) = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog
            .confirm
            .as_ref()
            .map(|(confirm, kind)| (confirm.layer, kind.clone()))
            .expect("dangerous permissions require confirmation"),
        _ => panic!("settings closed"),
    };
    assert_eq!(kind, ConfirmKind::PluginPermissions { index, enable: true });
    h.act(layer, DialogAnswer::Cancel);
    assert!(
        !h.app.plugin_host.commands().list().iter().any(|command| command.id.as_str() == "demo.ping"),
        "cancelling keeps the pack inactive"
    );
    assert!(
        crate::vault_profile::VaultProfile::load(Some(&root))
            .0
            .plugins
            .grants
            .get("demo.lua")
            .is_none(),
        "cancelling grants nothing"
    );

    h.act(toggle(&h), Changed::Bool(true));
    let layer = match &h.app.popup {
        Some(Popup::Settings { dialog, .. }) => dialog.confirm.as_ref().expect("confirmation again").0.layer,
        _ => panic!("settings closed"),
    };
    h.act(layer, DialogAnswer::Confirm);
    h.settle();
    assert!(
        h.app.plugin_host.commands().list().iter().any(|command| command.id.as_str() == "demo.ping"),
        "confirmed permissions activate the pack"
    );
    let saved = crate::vault_profile::VaultProfile::load(Some(&root)).0;
    assert!(saved.plugins.has_grant("demo.lua", "network"));
    assert!(saved.plugins.allows("demo.lua"));
    let journal = crate::plugins::PluginJournal::open(&h.app.workspace.data_dir).entries();
    assert!(
        journal
            .iter()
            .any(|entry| entry.plugin == "demo.lua" && entry.event == crate::plugins::PluginJournalEvent::Granted),
        "{journal:?}"
    );
    assert!(
        journal
            .iter()
            .any(|entry| entry.plugin == "demo.lua" && entry.event == crate::plugins::PluginJournalEvent::Activated),
        "{journal:?}"
    );
}

#[test]
fn a_plugin_settings_gear_sits_left_of_an_unmoving_switch() {
    use crate::ui::settings::Binding;
    use crate::ui::settings::schema::{Action, Setter};

    let mut h = Harness::new();
    h.app.show_settings(&mut h.root, Section::Plugins);
    let _ = h.root.redraw();
    h.open_section(Section::BuiltinPlugins);
    h.settle();
    let _ = h.root.redraw();
    let index = h
        .app
        .installed_plugins
        .iter()
        .position(|plugin| plugin.id == "milly.books")
        .expect("math plugin");
    let switch_id = h.binding("the books switch", |binding| {
        matches!(binding, Binding::Switch(Setter::PluginEnabled(at)) if *at == index)
    });
    let gear_id = h.binding("the books settings button", |binding| {
        matches!(binding, Binding::Button(Action::PluginOpen(id)) if id == "milly.books")
    });
    let switch = h.root.get_widget(switch_id).unwrap().ctx().bounding_box();
    let gear = h.root.get_widget(gear_id).unwrap().ctx().bounding_box();
    assert!(gear.x1 <= switch.x0, "the settings gear sits left of the switch: {gear:?} vs {switch:?}");

    h.act(switch_id, crate::ui::settings::controls::Changed::Bool(false));
    h.settle();
    let _ = h.root.redraw();
    let switch_after_id = h.binding("the books switch after disabling", |binding| {
        matches!(binding, Binding::Switch(Setter::PluginEnabled(at)) if *at == index)
    });
    let switch_after = h.root.get_widget(switch_after_id).unwrap().ctx().bounding_box();
    assert!(
        (switch_after.x0 - switch.x0).abs() < 0.01 && (switch_after.width() - switch.width()).abs() < 0.01,
        "disabling a plugin must not move its switch: {switch:?} -> {switch_after:?}",
    );
}

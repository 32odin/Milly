use super::*;
use aquilum_core::settings::models::SyncSettings;

#[test]
fn numbers_parse_clamp_step_and_format() {
    let n = Number::new(1.6, 1.2, 2.0, 0.05);
    assert_eq!(n.parse("1,75"), Some(1.75));
    assert_eq!(n.parse("9"), Some(2.0));
    assert_eq!(n.parse(" "), None);
    assert_eq!(n.parse("abc"), None);
    assert_eq!(n.step_from(1.6, 1.0), 1.65);
    assert_eq!(n.step_from(2.0, 1.0), 2.0);
    assert_eq!(format_number(1.65), "1.65");
    assert_eq!(format_number(100.0), "100");
    assert_eq!(format_number(1.5), "1.5");
}

#[test]
fn setters_write_config() {
    let mut config = AppConfig::default();
    let ctx = Context::new(1.0);
    let theme = ui(&config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| matches!(row.setter, Some(Setter::Theme)))
        .expect("theme row");
    assert!(matches!(theme.setter, Some(Setter::Theme)), "theme uses the vault-aware setter");
    assert_eq!(config.ui.theme, "system");
    assert!(blocks(Section::Analysis, &config, &ctx).len() == 2);
    config.analysis.enable_bm25f = false;
    assert!(blocks(Section::Analysis, &config, &ctx).len() == 1);
}

#[test]
fn editor_settings_expose_switches_for_editor_features() {
    let _lock = crate::i18n::locked("en");
    let mut config = AppConfig::default();
    let ctx = Context::new(1.0);
    let rows = blocks(Section::Editor, &config, &ctx).into_iter().flat_map(|block| block.rows).collect::<Vec<_>>();
    let row = |label: &str| rows.iter().find(|row| row.label == t(label)).unwrap_or_else(|| panic!("missing row {label}"));
    let apply = |config: &mut AppConfig, row: &Row, value: Value| {
        let Some(Setter::Config(set)) = row.setter else { panic!("row {} has no config setter", row.label) };
        set(config, &value);
    };

    for (key, read) in [
        ("settings.editor.lineNumbers", (|c: &AppConfig| c.editor.line_numbers) as fn(&AppConfig) -> bool),
        ("settings.editor.indentGuides", |c| c.editor.indent_guides),
        ("settings.editor.tableCoordinates", |c| c.editor.table_coordinates),
        ("settings.editor.inlineTitle", |c| c.editor.inline_title),
        ("settings.editor.showCounter", |c| c.editor.show_counter),
        ("settings.editor.readingTime", |c| c.editor.show_reading_time),
        ("settings.editor.autoPairs", |c| c.editor.auto_pairs),
        ("settings.editor.spellcheck", |c| c.editor.spellcheck),
        ("settings.editor.doubleLineBreak", |c| c.editor.double_line_break),
    ] {
        let found = row(key);
        let current = read(&config);
        assert_eq!(found.control, Control::Switch(current), "{key} default");
        apply(&mut config, found, Value::Bool(!current));
        assert_eq!(read(&config), !current, "{key} setter");
    }
    let line_numbers = row("settings.editor.lineNumbers");
    assert!(matches!(line_numbers.control, Control::Switch(false)));
    let yaml = row("settings.editor.yamlProperties");
    assert!(matches!(yaml.control, Control::Segmented { ref options, selected: 0 } if options.len() == 3));
    apply(&mut config, yaml, Value::Index(1));
    assert_eq!(config.editor.yaml_properties, "hidden");
    apply(&mut config, yaml, Value::Index(2));
    assert_eq!(config.editor.yaml_properties, "source");
    assert_eq!(config.editor.yaml_properties, "source");
    assert_eq!(AppConfig::default().editor.yaml_properties, "visible");
}

#[test]
fn every_section_has_a_localized_intro_and_contextual_quick_actions() {
    use crate::dictation::Progress;
    use crate::updater::Status;
    use aquilum_core::speech::Tier;

    let config = AppConfig::default();
    for language in ["en", "ru"] {
        let _lock = crate::i18n::locked(language);
        let ctx = Context::new(1.0);
        for &section in Section::ALL {
            let intro = intro(section, &config, &ctx).expect("section intro");
            assert!(!intro.description.is_empty(), "{section:?} has no description");
            assert_ne!(intro.description, format!("settings.intro.{}", section.key()));
            assert!(intro.actions.len() <= 2, "{section:?} has too many quick actions");
        }
        let apps = intro(Section::Mcp, &config, &ctx).unwrap();
        let key = if crate::system::DESKTOP { "settings.intro.mcp" } else { "settings.intro.apps" };
        assert_eq!(apps.description, t(key));
        for section in [Section::Editor, Section::Reader, Section::Analysis, Section::Mcp, Section::History, Section::Sync, Section::Shortcuts] {
            assert!(intro(section, &config, &ctx).unwrap().actions.is_empty(), "{section:?} has unexpected actions");
        }
    }

    let _lock = crate::i18n::locked("en");
    let mut ctx = Context::new(1.0);
    let ui = intro(Section::Ui, &config, &ctx).unwrap();
    assert!(ui.actions.is_empty(), "theme export lives inside the appearance block, not as a header quick action");

    let dir = crate::test_dir::tempdir();
    ctx.workspace = Some(dir.path().to_path_buf());
    let data = intro(Section::Data, &config, &ctx).unwrap();
    let expected = if crate::system::DESKTOP {
        vec![Action::OpenVaultFolder, Action::CreateTemplates]
    } else {
        vec![Action::CreateTemplates]
    };
    assert_eq!(data.actions.iter().map(|b| b.action.clone()).collect::<Vec<_>>(), expected);
    std::fs::create_dir(dir.path().join("Templates")).unwrap();
    let data = intro(Section::Data, &config, &ctx).unwrap();
    let expected = if crate::system::DESKTOP { vec![Action::OpenVaultFolder] } else { Vec::new() };
    assert_eq!(data.actions.iter().map(|b| b.action.clone()).collect::<Vec<_>>(), expected);

    let plugins = intro(Section::Plugins, &config, &ctx).unwrap();
    assert_eq!(plugins.actions.iter().map(|b| b.action.clone()).collect::<Vec<_>>(), vec![Action::OpenExtensions, Action::PluginReload]);
    ctx.plugin_page = Some("demo.lua".into());
    assert!(intro(Section::Plugins, &config, &ctx).is_none(), "plugin detail keeps its own page");
    ctx.plugin_page = None;

    let trash = intro(Section::Trash, &config, &ctx).unwrap();
    if crate::system::DESKTOP {
        assert_eq!(trash.actions.iter().map(|b| b.action.clone()).collect::<Vec<_>>(), vec![Action::OpenTrash]);
        assert!(trash.actions[0].enabled);
    } else {
        assert!(trash.actions.is_empty());
    }

    for update in [
        None,
        Some(Status::Idle),
        Some(Status::Checking),
        Some(Status::ManualRequired { version: "1.0.0".into(), url: "https://example.com/app".into() }),
    ] {
        ctx.update = update;
        let system = intro(Section::System, &config, &ctx).unwrap();
        assert_eq!(
            system.actions.iter().map(|button| button.action.clone()).collect::<Vec<_>>(),
            vec![Action::WhatsNew],
            "System intro keeps only the What's new action; updates are checked in the Updates block"
        );
    }

    ctx.dictation = Some(DictationState { english: false, installed: None, progress: Progress::Idle, disk: 0, devices: Default::default() });
    assert_eq!(intro(Section::Dictation, &config, &ctx).unwrap().actions[0].action, Action::DictationDownload);
    ctx.dictation.as_mut().unwrap().installed = Some(Tier::from_key(&config.dictation.model));
    assert!(intro(Section::Dictation, &config, &ctx).unwrap().actions.is_empty());
    ctx.dictation.as_mut().unwrap().progress = Progress::Running { done: 1, total: 2 };
    assert_eq!(intro(Section::Dictation, &config, &ctx).unwrap().actions[0].action, Action::DictationCancel);
}

#[test]
fn templates_path_and_trash_size() {
    let workspace = Path::new("/kb");
    assert_eq!(templates_path(workspace, ""), workspace.join("Templates"));
    assert_eq!(templates_path(workspace, "Шаблоны/"), workspace.join("Шаблоны"));
    assert_eq!(templates_path(workspace, "/Шаблоны/"), PathBuf::from("/Шаблоны"));
    assert_eq!(templates_path(workspace, "D:\\T\\"), PathBuf::from("D:\\T"));
    let _lock = i18n::locked("ru");
    assert_eq!(format_size(512), "512 Б");
    assert_eq!(format_size(1_572_864), "1,5 МБ");
    drop(_lock);
    let _lock = i18n::locked("en");
    assert_eq!(format_size(512), "512 B");
    assert_eq!(format_size(1_572_864), "1.5 MB");
}

#[test]
fn font_lists_start_with_the_bundled_families_and_go_on_with_installed_ones() {
    let list = families(&EDITOR_FAMILIES);
    assert_eq!(list[..3], ["iA Writer Mono", "iA Writer Quattro", "Inter"]);
    assert_eq!(family(&EDITOR_FAMILIES, &Value::Index(1)), "iA Writer Quattro");
    if let Some(installed) = list.get(3) {
        assert_eq!(&family(&EDITOR_FAMILIES, &Value::Index(3)), installed);
    }
    assert_eq!(family(&EDITOR_FAMILIES, &Value::Index(10_000)), "iA Writer Mono");
}

#[test]
fn plugin_catalog_has_url_trust_key_and_signature_policy() {
    let _lock = crate::i18n::locked("ru");
    let mut config = AppConfig::default();
    config.plugins.catalog_url = "https://plugins.example/catalog.json".into();
    config.plugins.trust_key = "RWQ…".into();
    config.plugins.require_signature = true;
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Advanced;
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .map(|row| row.label)
        .collect::<Vec<_>>();
    assert!(rows.contains(&t("settings.plugins.catalogUrl")));
    assert!(rows.contains(&t("settings.plugins.trustKey")));
    assert!(rows.contains(&t("settings.plugins.requireSignature")));
}

#[test]
fn the_trust_key_row_mentions_the_builtin_catalog_key_when_empty() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.catalog.status = CatalogStatus::UpToDate;
    ctx.plugin_tab = PluginTab::Advanced;
    let rows = blocks(Section::Plugins, &config, &ctx);
    let flat = rows.iter().flat_map(|block| &block.rows).collect::<Vec<_>>();
    let key = flat
        .iter()
        .find(|row| row.label == t("settings.plugins.trustKey"))
        .expect("trust key row");
    assert!(
        key.description
            .as_deref()
            .is_some_and(|text| text.contains(&t("settings.plugins.trustKeyBuiltin"))),
        "empty trust key must mention the built-in catalog key: {:?}",
        key.description
    );
    assert!(flat.iter().any(|row| matches!(
        &row.control,
        Control::Status { text, .. } if text.as_str() == t("settings.plugins.catalogUpToDate").as_str()
    )));
}

#[test]
fn the_catalog_url_row_mentions_the_official_catalog_when_empty() {
    let _lock = crate::i18n::locked("en");
    let mut config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Advanced;
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    let row = rows
        .iter()
        .find(|row| row.label == t("settings.plugins.catalogUrl"))
        .expect("catalog URL row");
    assert!(
        row.description
            .as_deref()
            .is_some_and(|text| text.contains(&t("settings.plugins.catalogUrlBuiltin"))),
        "empty catalog URL must mention the official catalog: {:?}",
        row.description
    );
    assert!(matches!(
        &row.control,
        Control::Text { value, .. } if value.is_empty()
    ));

    config.plugins.catalog_url = "https://plugins.example/catalog.json".into();
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    let row = rows
        .iter()
        .find(|row| row.label == t("settings.plugins.catalogUrl"))
        .expect("catalog URL row");
    assert!(
        row.description
            .as_deref()
            .is_some_and(|text| !text.contains(&t("settings.plugins.catalogUrlBuiltin"))),
        "a custom catalog URL must not mention the built-in fallback: {:?}",
        row.description
    );
}

#[test]
fn the_available_tab_shows_catalog_refresh_feedback() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Available;
    ctx.catalog.status = CatalogStatus::Loading;
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|row| matches!(
        &row.control,
        Control::Status { text, tone } if text == &t("settings.plugins.loading") && *tone == Tone::Muted
    )));

    ctx.catalog.status = CatalogStatus::Idle;
    ctx.catalog.error = Some("catalog fetch failed".into());
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|row| matches!(
        &row.control,
        Control::Status { text, tone } if text.as_str() == "catalog fetch failed" && *tone == Tone::Danger
    ) && row.extra.iter().any(|button| button.action == Action::CatalogRefresh && button.label == t("common.retry"))));
}

#[test]
fn the_refresh_catalog_button_is_disabled_while_loading() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Advanced;
    ctx.catalog.status = CatalogStatus::Loading;
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|row| matches!(
        &row.control,
        Control::Buttons(buttons) if buttons.iter().any(|button| button.action == Action::CatalogRefresh && !button.enabled)
    )));
}

#[test]
fn plugins_settings_include_the_developer_folder_and_reload() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Advanced;
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.devFolder")
        && matches!(&row.control, Control::Text { value, .. } if value.is_empty())));
    assert!(rows.iter().any(|row| matches!(&row.control, Control::Buttons(buttons)
        if buttons.iter().any(|button| button.action == Action::PluginReload))));
}

#[test]
fn catalog_rows_expose_rollback_and_cache_actions() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.catalog = CatalogState {
        status: CatalogStatus::Ready,
        error: None,
        entries: vec![CatalogRow {
            id: "demo.lua".into(),
            name: "Demo".into(),
            version: "1.4.0".into(),
            description: String::new(),
            installed: Some("1.3.0".into()),
            cached: Some("1.2.0".into()),
        }],
        themes: Vec::new(),
        presets: Vec::new(),
        cache_count: 2,
        cache_bytes: 2048,
    };
    let rows = blocks(Section::Plugins, &config, &ctx);
    let buttons = |label: &str| {
        rows.iter()
            .flat_map(|block| &block.rows)
            .find(|row| row.label == label)
            .and_then(|row| match &row.control {
                Control::Buttons(buttons) => Some(buttons.iter().map(|button| button.label.clone()).collect::<Vec<_>>()),
                _ => None,
            })
            .unwrap_or_default()
    };
    assert_eq!(buttons("Demo 1.4.0"), vec![t("settings.plugins.update"), t("settings.plugins.rollback")]);
    ctx.plugin_tab = PluginTab::Advanced;
    let advanced = blocks(Section::Plugins, &config, &ctx);
    let cache = advanced
        .iter()
        .flat_map(|block| &block.rows)
        .find(|row| row.label == t("settings.plugins.cache"))
        .expect("cache row");
    let cache_buttons = match &cache.control {
        Control::Buttons(buttons) => buttons.iter().map(|button| button.label.clone()).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    assert_eq!(cache_buttons, vec![t("settings.plugins.clearCache")]);

    ctx.plugin_tab = PluginTab::Available;
    ctx.catalog.status = CatalogStatus::Installing("demo.lua".into());
    let row = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == "Demo 1.4.0")
        .expect("plugin row");
    assert!(matches!(row.control, Control::Indicated(_, Indicator::Syncing)), "a running install shows a spinner");
}

#[test]
fn reading_section_is_gone_and_book_progress_lives_in_the_books_plugin() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    assert_eq!(Section::from_key("reading"), Some(Section::Editor), "legacy reading key lands on editor settings");
    let rows: Vec<String> = blocks(Section::Reader, &config, &ctx).into_iter().flat_map(|b| b.rows).map(|r| r.label).collect();
    assert!(rows.contains(&t("settings.reading.progress")), "book progress belongs to the Books plugin page");
    assert!(rows.contains(&t("settings.font.family")), "book font lives inside the Books plugin page");
    assert!(rows.contains(&t("settings.font.size")));
}

#[test]
fn contrast_profile_row_selects_high_contrast() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let row = blocks(Section::Ui, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.contrast"))
        .expect("contrast row");
    let Control::Segmented { options, selected } = &row.control else { panic!("contrast row is segmented") };
    assert_eq!(options, &[t("settings.ui.contrastStandard"), t("settings.ui.contrastHigh")]);
    assert_eq!(*selected, 0);
    let Some(Setter::Config(set)) = row.setter else { panic!("contrast writes config") };
    let mut high = config.clone();
    set(&mut high, &Value::Index(1));
    assert_eq!(high.ui.contrast, "high");
    let Control::Segmented { selected, .. } = blocks(Section::Ui, &high, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.contrast"))
        .unwrap()
        .control
    else {
        panic!("contrast row is segmented")
    };
    assert_eq!(selected, 1);
    assert!(crate::ui::settings::find(&high, &ctx, "contrast").iter().any(|hit| hit.section == Section::Ui));
}

#[test]
fn bm25f_and_tunable_settings_explain_their_meaning() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let rows = |section: Section| blocks(section, &config, &ctx).into_iter().flat_map(|block| block.rows).collect::<Vec<_>>();
    let analysis = rows(Section::Analysis);
    for label in [
        "settings.analysis.bm25f",
        "settings.analysis.adamicAdar",
        "settings.analysis.wiki",
        "settings.analysis.bTitle",
        "settings.analysis.bBody",
        "settings.analysis.titleWeight",
    ] {
        let row = analysis.iter().find(|row| row.label == t(label)).unwrap_or_else(|| panic!("missing {label}"));
        assert!(row.description.as_deref().is_some_and(|description| !description.trim().is_empty()), "{label} has no explanation");
    }
    for label in ["k1", "k3"] {
        let row = analysis.iter().find(|row| row.label == label).unwrap_or_else(|| panic!("missing {label}"));
        assert_eq!(row.description.as_deref(), Some(t(&format!("settings.analysis.{label}Hint")).as_str()), "{label} is explained");
    }
    let accent = rows(Section::Ui)
        .into_iter()
        .find(|row| row.label == t("settings.ui.primaryColor"))
        .expect("accent row");
    assert!(accent.description.as_deref().is_some_and(|description| description.contains("#rrggbb")), "accent color explains the hex format");
    let mut overridden = Context::new(1.0);
    overridden.vault_accent = Some("#e05a2b".into());
    let row = blocks(Section::Ui, &config, &overridden)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.primaryColor"))
        .expect("accent row with vault override");
    let description = row.description.unwrap_or_default();
    assert!(description.contains("#e05a2b") && description.contains("vault.toml"), "vault accent override is explained in settings: {description}");
    if crate::system::DESKTOP {
        let port = rows(Section::Mcp).into_iter().find(|row| row.label == t("settings.mcp.port")).expect("MCP port row");
        assert!(port.description.as_deref().is_some_and(|description| description.contains("127.0.0.1")), "port explains where the server listens");
    }
    let mut ctx = Context::new(1.0);
    ctx.dictation = Some(DictationState {
        english: false,
        installed: None,
        progress: crate::dictation::Progress::Idle,
        disk: 0,
        devices: Default::default(),
    });
    let button = blocks(Section::Dictation, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.dictation.showButton"))
        .expect("dictation button row");
    assert!(button.description.as_deref().is_some_and(|description| !description.trim().is_empty()), "dictation button explains what it toggles");
    for query in ["#rrggbb", "word frequency"] {
        assert!(
            crate::ui::settings::find(&config, &ctx, query).iter().any(|hit| matches!(hit.section, Section::Ui | Section::Analysis)),
            "hints are searchable: {query}"
        );
    }
}

#[test]
fn mcp_settings_expose_confirmations_and_the_local_journal() {
    use aquilum_core::mcp::{McpJournalEntry, McpJournalStatus};

    let _lock = crate::i18n::locked("en");
    let mut config = AppConfig::default();
    assert!(config.mcp.confirm_writes, "confirmations are on by default");
    let ctx = Context::new(1.0);
    let rows: Vec<Row> = blocks(Section::Mcp, &config, &ctx).into_iter().flat_map(|block| block.rows).collect();
    let confirm = rows.iter().find(|row| row.label == t("settings.mcp.confirmWrites")).expect("confirmation switch");
    assert_eq!(confirm.control, Control::Switch(true));
    let Some(Setter::Config(set)) = confirm.setter else { panic!("confirmation switch has no setter") };
    set(&mut config, &Value::Bool(false));
    assert!(!config.mcp.confirm_writes);

    let journal_block = |ctx: &Context| {
        blocks(Section::Mcp, &config, ctx)
            .into_iter()
            .find(|block| block.title == t("settings.mcp.journal"))
            .expect("journal block")
    };
    let empty = journal_block(&Context::new(1.0));
    assert!(empty.rows.iter().any(|row| row.label == t("settings.mcp.journalEmpty")));

    let mut ctx = Context::new(1.0);
    ctx.mcp_journal = vec![
        McpJournalEntry {
            id: 2,
            tool: "create_note".into(),
            context: "D:/vault".into(),
            files: vec!["New.md".into()],
            at_ms: 1_700_000_000_000,
            status: McpJournalStatus::Denied,
            error: Some("declined".into()),
            rollback: Vec::new(),
        },
        McpJournalEntry {
            id: 1,
            tool: "list_notes".into(),
            context: "D:/vault".into(),
            files: Vec::new(),
            at_ms: 1_700_000_000_000,
            status: McpJournalStatus::Ok,
            error: None,
            rollback: Vec::new(),
        },
    ];
    let filled = journal_block(&ctx);
    assert_eq!(filled.rows[0].label, "create_note");
    let denied = t("settings.mcp.journalStatus.denied");
    assert_eq!(filled.rows[0].tag.as_ref().map(|(tag, tone)| (tag == &denied, *tone)), Some((true, Tone::Danger)));
    let description = filled.rows[0].description.as_deref().unwrap_or_default();
    assert!(description.contains("D:/vault") && description.contains("New.md") && description.contains("declined"), "{description}");
    assert_eq!(filled.rows[1].label, "list_notes");
    assert_eq!(filled.rows[1].tag.as_ref().map(|(_, tone)| *tone), Some(Tone::Success));
    assert!(
        filled.rows.iter().any(|row| matches!(&row.control, Control::Buttons(buttons) if buttons.iter().any(|button| button.action == Action::McpJournalClear))),
        "journal has a clear action"
    );
}

#[test]
fn templates_and_attachments_share_one_section_and_search_tuning_lives_with_bm25f() {
    let _lock = crate::i18n::locked("ru");
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let titles: Vec<String> = blocks(Section::Data, &config, &ctx).into_iter().map(|b| b.title).collect();
    assert_eq!(titles, [t("settings.templates.section"), t("settings.files.section")]);
    for old in ["templates", "files", "data"] {
        assert_eq!(Section::from_key(old), Some(Section::Data), "сохранённый раздел «{old}» открывает общий раздел");
    }
    assert_eq!(Section::from_key("search"), Some(Section::Analysis));
    assert_eq!(Section::ALL.len(), 16);

    let rows = |config: &AppConfig| blocks(Section::Analysis, config, &ctx).into_iter().flat_map(|b| b.rows).map(|r| r.label).collect::<Vec<_>>();
    let pool = t("settings.search.candidatePool");
    assert!(rows(&config).contains(&pool), "настройки подбора похожих заметок стоят среди параметров BM25F");
    let mut off = AppConfig::default();
    off.analysis.enable_bm25f = false;
    assert!(!rows(&off).contains(&pool), "без BM25F этих настроек нет");
}

#[test]
fn semantic_settings_show_model_index_and_actions() {
    let _lock = crate::i18n::locked("ru");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.workspace = Some(PathBuf::from("База"));
    ctx.semantic = Some(SemanticState {
        status: aquilum_core::semantic::Status { model: None, index: None },
        model_path: PathBuf::from("C:/data/semantic/model.json"),
        busy: false,
        mismatch: false,
    });
    let rows = |ctx: &Context| -> Vec<Row> {
        blocks(Section::Data, &config, ctx)
            .into_iter()
            .find(|block| block.title == t("settings.semantic.section"))
            .expect("semantic block")
            .rows
    };
    let missing = rows(&ctx);
    let model = missing.iter().find(|row| row.label == t("settings.semantic.model")).unwrap();
    assert!(model.description.as_deref().unwrap().contains("C:/data/semantic/model.json"));
    let index = missing.iter().find(|row| row.label == t("settings.semantic.index")).unwrap();
    assert_eq!(index.description.as_deref(), Some(t("settings.semantic.indexNeedsModel").as_str()));
    let buttons = |row: &Row| match &row.control {
        Control::Buttons(buttons) => buttons.clone(),
        _ => panic!("semantic action buttons"),
    };
    let model_buttons = buttons(model);
    assert!(model_buttons.iter().any(|button| button.action == Action::SemanticChooseModel && button.enabled));
    assert!(!buttons(index).iter().any(|button| button.action == Action::SemanticRebuild && button.enabled));
    assert!(!buttons(index).iter().any(|button| button.action == Action::SemanticRemoveIndex && button.enabled));

    ctx.semantic = Some(SemanticState {
        status: aquilum_core::semantic::Status {
            model: Some(aquilum_core::semantic::ModelInfo {
                name: "fixture".into(),
                dimensions: 4,
                tokens: 3,
                bytes: 128,
            }),
            index: Some(aquilum_core::semantic::IndexStats {
                documents: 2,
                chunks: 5,
                dimensions: 4,
                vector_bytes: 80,
                memory_bytes: 1024,
                file_bytes: 2048,
                bytes: 2048,
            }),
        },
        model_path: PathBuf::from("C:/data/semantic/model.json"),
        busy: false,
        mismatch: false,
    });
    let ready = rows(&ctx);
    let model = ready.iter().find(|row| row.label == t("settings.semantic.model")).unwrap();
    assert!(model.description.as_deref().unwrap().contains("fixture"));
    let index = ready.iter().find(|row| row.label == t("settings.semantic.index")).unwrap();
    assert!(index.description.as_deref().unwrap().contains("2"));
    assert!(buttons(index).iter().any(|button| button.action == Action::SemanticRebuild && button.enabled));
    assert!(buttons(index).iter().any(|button| button.action == Action::SemanticRemoveIndex && button.enabled));

    ctx.semantic.as_mut().unwrap().mismatch = true;
    let mismatch = rows(&ctx);
    let index = mismatch.iter().find(|row| row.label == t("settings.semantic.index")).unwrap();
    assert_eq!(index.description.as_deref(), Some(t("settings.semantic.indexMismatch").as_str()));

    ctx.semantic.as_mut().unwrap().mismatch = false;
    ctx.semantic.as_mut().unwrap().busy = true;
    let busy = rows(&ctx);
    assert!(busy.iter().any(|row| row.label == t("settings.semantic.busy")));
    let model = busy.iter().find(|row| row.label == t("settings.semantic.model")).unwrap();
    assert!(!buttons(model).iter().any(|button| button.enabled));
    let index = busy.iter().find(|row| row.label == t("settings.semantic.index")).unwrap();
    assert!(!buttons(index).iter().any(|button| button.enabled));
}

#[test]
fn sync_is_turned_on_per_vault_after_connecting() {
    let _lock = crate::i18n::locked("ru");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.workspace = Some(PathBuf::from("База"));
    ctx.vault_sync = Some(SyncSettings::default());
    let labels = |ctx: &Context| blocks(Section::Sync, &config, ctx).into_iter().flat_map(|b| b.rows).map(|r| r.label).collect::<Vec<_>>();
    assert!(!labels(&ctx).contains(&t("settings.sync.enabled")), "до входа настройки базы не показываются");

    ctx.clouds[0].status = SyncStatus::Ready;
    assert!(labels(&ctx).contains(&t("settings.sync.enabled")));
    assert!(!labels(&ctx).contains(&t("settings.sync.trash")), "новая база по умолчанию не синхронизируется");

    ctx.vault_sync = Some(SyncSettings { enabled: true, ..SyncSettings::default() });
    assert!(labels(&ctx).contains(&t("settings.sync.trash")) && labels(&ctx).contains(&t("settings.sync.history")));

    ctx.clouds[0].due = Some(std::time::Instant::now() + std::time::Duration::from_secs(90));
    let row = |ctx: &Context, label: &str| blocks(Section::Sync, &config, ctx).into_iter().flat_map(|b| b.rows).find(|r| r.label == t(label));
    assert!(row(&ctx, "settings.sync.enabled").is_some_and(|row| row.countdown.is_none() && matches!(row.control, Control::Switch(true))), "синхронизация идёт по правкам: переключатель без отсчёта до прохода");

    let description = |ctx: &Context| row(ctx, "settings.sync.enabled").and_then(|row| row.description);
    let hint = |ctx: &Context| row(ctx, "settings.sync.dropbox").and_then(|row| row.description);
    ctx.clouds[0].status = SyncStatus::Running(aquilum_core::sync::Progress::default());
    assert_eq!(description(&ctx), Some(t("settings.sync.checking")), "пока изменения только сравниваются, ничего не отправляется");
    assert_eq!(hint(&ctx), Some(t("settings.sync.checking")));

    let count = |done, total| aquilum_core::sync::Count { done, total };
    let stage = |key: &str, done: usize, total: usize| t_with("settings.sync.progress", &[("stage", &t(key)), ("done", &done.to_string()), ("total", &total.to_string())]);
    ctx.clouds[0].status = SyncStatus::Running(aquilum_core::sync::Progress { done: 1, total: 4, down: count(1, 2), up: count(0, 1) });
    assert_eq!(description(&ctx), Some(stage("settings.sync.downloading", 1, 2)));
    ctx.clouds[0].status = SyncStatus::Running(aquilum_core::sync::Progress { done: 2, total: 4, down: count(2, 2), up: count(0, 1) });
    assert_eq!(description(&ctx), Some(stage("settings.sync.uploading", 0, 1)));
    assert_eq!(hint(&ctx), Some(t("settings.sync.mainRunning")));
}

#[test]
fn language_is_automatic_by_default_and_writes_language_codes() {
    let _lock = i18n::locked("ru");
    let mut config = AppConfig::default();
    let ctx = Context::new(1.0);
    let language = blocks(Section::Ui, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.language"))
        .expect("language dropdown");
    let Control::Dropdown { options, selected } = &language.control else { panic!("язык — выпадающий список") };
    assert_eq!(options[0], t("settings.ui.languageAuto"));
    assert_eq!(options[1], "Русский");
    assert_eq!(options[2], "English");
    assert_eq!((options.len(), *selected), (i18n::LANGUAGES.len() + 1, 0));
    let Some(Setter::Config(set)) = language.setter else { panic!("язык пишется в настройки") };
    set(&mut config, &Value::Index(1));
    assert_eq!(config.ui.language, "ru");
    set(&mut config, &Value::Index(2));
    assert_eq!(config.ui.language, "en");
    set(&mut config, &Value::Index(0));
    assert_eq!(config.ui.language, "");
}

#[test]
fn navigation_contains_application_sections_only() {
    let _lock = crate::i18n::locked("en");
    assert!(!t("settings.groups.settings").is_empty(), "group heading is translated");
    let seen: Vec<Section> = Section::APP_SECTIONS.to_vec();
    assert!(seen.contains(&Section::BuiltinPlugins) && seen.contains(&Section::ThirdPartyPlugins), "the main Settings card links to both plugin lists");
    assert!(!seen.contains(&Section::Plugins), "the unified Plugins scope is reached from the Built-in / Third-party rows");
    assert_eq!(Section::for_builtin_plugin("milly.speech"), Some(Section::Dictation));
    assert_eq!(Section::for_builtin_plugin("milly.books"), Some(Section::Reader));
    assert_eq!(Section::for_builtin_plugin("milly.math"), None);
    assert!(!seen.contains(&Section::Dictation) && !seen.contains(&Section::Reader), "plugin-owned settings pages never enter the application menu");
    assert_eq!(seen.len(), Section::ALL.len() - 3, "only the unified Plugins target and the two plugin-owned pages stay out of navigation");
    assert!(Section::ALL.contains(&Section::BuiltinPlugins), "older saved sections still parse");
    assert_eq!(Section::from_key("builtin-plugins"), Some(Section::BuiltinPlugins));
    assert_eq!(Section::from_key("third-party-plugins"), Some(Section::ThirdPartyPlugins));
    assert_eq!(Section::from_key("plugins"), Some(Section::Plugins));
    for section in Section::ALL {
        let expected = usize::from(Section::APP_SECTIONS.contains(section));
        assert_eq!(seen.iter().filter(|item| *item == section).count(), expected, "{} appears once in navigation", section.key());
    }
}

#[test]
fn motion_row_offers_three_profiles_and_writes_the_setting() {
    let _lock = crate::i18n::locked("en");
    let mut config = AppConfig::default();
    let ctx = Context::new(1.0);
    assert_eq!(config.ui.motion, "balanced");
    let motion = blocks(Section::Ui, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.motion"))
        .expect("motion row");
    let Control::Segmented { options, selected } = &motion.control else { panic!("motion row is segmented") };
    assert_eq!(options, &[t("settings.ui.motionSwift"), t("settings.ui.motionBalanced"), t("settings.ui.motionGentle")]);
    assert_eq!(*selected, 1);
    let Some(Setter::Config(set)) = motion.setter else { panic!("motion row has a config setter") };
    set(&mut config, &Value::Index(0));
    assert_eq!(config.ui.motion, "swift");
    set(&mut config, &Value::Index(2));
    assert_eq!(config.ui.motion, "gentle");
}

#[test]
fn settings_search_finds_rows_by_label_description_and_section_name() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let hits = crate::ui::settings::find(&config, &ctx, "motion");
    assert!(hits.iter().any(|hit| hit.section == Section::Ui && hit.label == t("settings.ui.motion")));
    assert!(crate::ui::settings::find(&config, &ctx, "interface scale").iter().any(|hit| hit.section == Section::Ui));
    assert!(crate::ui::settings::find(&config, &ctx, "no such setting").is_empty());
}

#[test]
fn density_row_selects_the_compact_profile() {
    let _lock = crate::i18n::locked("en");
    let mut config = AppConfig::default();
    let ctx = Context::new(1.0);
    assert_eq!(config.ui.density, "comfortable");
    let density = blocks(Section::Ui, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.density"))
        .expect("density row");
    let Control::Segmented { options, selected } = &density.control else { panic!("density row is segmented") };
    assert_eq!(options, &[t("settings.ui.densityComfortable"), t("settings.ui.densityCompact")]);
    assert_eq!(*selected, 0);
    let Some(Setter::Config(set)) = density.setter else { panic!("density row has a config setter") };
    set(&mut config, &Value::Index(1));
    assert_eq!(config.ui.density, "compact");
    let selected = blocks(Section::Ui, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .find(|row| row.label == t("settings.ui.density"))
        .unwrap();
    assert!(matches!(selected.control, Control::Segmented { selected: 1, .. }));
}

#[test]
fn one_list_shows_every_cloud_with_its_role_and_hides_rare_actions_in_a_menu() {
    use aquilum_core::sync::Cloud::{Dropbox, Yandex};
    let _lock = crate::i18n::locked("ru");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.workspace = Some(PathBuf::from("База"));
    ctx.vault_sync = Some(SyncSettings::default());
    let view = |ctx: &Context| -> (Vec<String>, Vec<(String, Option<String>, Vec<Action>)>) {
        let mut blocks = blocks(Section::Sync, &config, ctx);
        let rows = blocks.remove(0).rows.into_iter().map(|row| {
            let actions = match row.control {
                Control::Buttons(buttons) | Control::Indicated(buttons, _) => buttons.into_iter().map(|button| button.action).collect(),
                _ => Vec::new(),
            };
            (row.label, row.tag.map(|(tag, _)| tag), actions)
        });
        let rows = rows.collect();
        (blocks.into_iter().map(|block| block.title).collect(), rows)
    };
    let menu = |actions: &[Action]| match actions {
        [Action::Menu(items)] => items.iter().map(|item| item.action.clone()).collect::<Vec<_>>(),
        _ => panic!("у подключённого облака только меню действий"),
    };
    let (dropbox, yandex) = (t("settings.sync.dropbox"), t("settings.sync.yandex"));
    let (main, copy) = (Some(t("settings.sync.main")), Some(t("settings.sync.copy")));

    let (rest, clouds) = view(&ctx);
    assert!(rest.is_empty(), "без входа настроек базы нет");
    assert_eq!(clouds, [(dropbox.clone(), None, vec![Action::SyncConnect(Dropbox, false)]), (yandex.clone(), None, vec![Action::SyncConnect(Yandex, false)])]);

    ctx.clouds[1].status = SyncStatus::Ready;
    let (rest, clouds) = view(&ctx);
    assert_eq!(rest, [t("settings.sync.settings")]);
    assert_eq!((&clouds[0].0, &clouds[0].1), (&yandex, &main), "основное облако стоит первым");
    assert_eq!(menu(&clouds[0].2), [Action::SyncDisconnect(Yandex)]);
    assert_eq!(clouds[1], (dropbox.clone(), None, vec![Action::SyncConnect(Dropbox, true)]), "второе подключается только копией");

    ctx.clouds[0].status = SyncStatus::Offline;
    ctx.clouds[0].backup = true;
    ctx.clouds[0].due = Some(std::time::Instant::now() + std::time::Duration::from_secs(30));
    let (_, clouds) = view(&ctx);
    assert_eq!((&clouds[1].0, &clouds[1].1), (&dropbox, &copy));
    assert_eq!(menu(&clouds[1].2), [Action::SyncMakeMain(Dropbox), Action::SyncDisconnect(Dropbox)]);
    let row = blocks(Section::Sync, &config, &ctx).remove(0).rows.remove(1);
    assert_eq!(row.countdown.map(|(_, text)| text(30)), Some(t_with("settings.sync.offlineRetry", &[("time", "0:30")])));

    ctx.clouds[1].status = SyncStatus::Off(None);
    let (rest, clouds) = view(&ctx);
    assert_eq!(clouds[1], (yandex, None, vec![Action::SyncConnect(Yandex, false)]), "без основного облака свободное подключается основным");
    assert_eq!(rest, [t("settings.sync.settings")], "копия тоже открывает настройки базы");
}

#[test]
fn builtin_plugins_list_toggles_and_shows_settings_pages() {
    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut speech = PluginInfo::new("milly.speech", "Speech", "0.1.0", PluginSource::BuiltIn, true);
    speech.description = "Dictation".into();
    let books = PluginInfo::new("milly.books", "Books", "0.1.0", PluginSource::BuiltIn, false);
    let math = PluginInfo::new("milly.math", "Math", "0.1.0", PluginSource::BuiltIn, true);
    let core = PluginInfo::new("milly.core", "Milly core", "0.1.0", PluginSource::BuiltIn, true);
    ctx.installed_plugins = vec![speech, books, math, core];

    let listed = blocks(Section::BuiltinPlugins, &config, &ctx);
    let page = listed
        .iter()
        .find(|block| block.title == t("settings.plugins.builtinPage.section"))
        .expect("built-in plugins block");
    assert_eq!(page.rows.len(), 4, "search + three user-facing plugins (core is hidden)");
    assert!(matches!(page.rows[0].setter, Some(Setter::PluginSearch)));
    let speech_row = page.rows.iter().find(|row| row.label == t("settings.plugins.builtinPage.speech")).expect("speech row");
    assert!(matches!(speech_row.control, Control::Switch(true)));
    assert!(matches!(speech_row.setter, Some(Setter::PluginEnabled(0))));
    assert_eq!(
        speech_row.extra.iter().map(|button| button.action.clone()).collect::<Vec<_>>(),
        vec![Action::PluginOpen("milly.speech".into())],
        "a built-in plugin with a settings page opens that plugin's own page"
    );
    let books_row = page.rows.iter().find(|row| row.label == t("settings.plugins.builtinPage.books")).expect("books row");
    assert!(matches!(books_row.control, Control::Switch(false)));
    assert!(books_row.extra.is_empty(), "a disabled plugin has no gear until it is enabled");
    let math_row = page.rows.iter().find(|row| row.label == t("settings.plugins.builtinPage.math")).expect("math row");
    assert!(math_row.extra.is_empty(), "math has no settings page");
    let tile = math_row.icon.expect("plugin tile");
    assert_eq!(tile.tone, crate::ui::widgets::PluginTone::Teal);
    assert!(!tile.large);
    assert_eq!(speech_row.icon.expect("speech tile").tone, crate::ui::widgets::PluginTone::Pink);

    ctx.plugin_scope = PluginScope::Builtin;
    let unified = blocks(Section::Plugins, &config, &ctx);
    assert_eq!(unified[0].title, t("settings.plugins.builtinPage.section"), "the unified section shows built-in plugins in that scope");
    assert!(unified[0].rows.iter().any(|row| row.label == t("settings.plugins.builtinPage.speech")));
    ctx.plugin_scope = PluginScope::ThirdParty;

    ctx.installed_plugins[1].enabled = true;
    let enabled = blocks(Section::BuiltinPlugins, &config, &ctx);
    let books_row = enabled[0]
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.builtinPage.books"))
        .expect("books row");
    assert_eq!(
        books_row.extra.iter().map(|button| button.action.clone()).collect::<Vec<_>>(),
        vec![Action::PluginOpen("milly.books".into())]
    );

    ctx.plugin_query = "nonexistent".into();
    let missing = blocks(Section::BuiltinPlugins, &config, &ctx);
    assert!(missing[0].rows.iter().any(|row| row.label == t("settings.plugins.noMatchingPlugins")));
    ctx.plugin_query = "math".into();
    let found = blocks(Section::BuiltinPlugins, &config, &ctx);
    assert_eq!(found[0].rows.len(), 2, "search + Math");
    assert_eq!(found[0].rows[1].label, t("settings.plugins.builtinPage.math"));
}

#[test]
fn builtin_plugin_with_settings_opens_its_detail_page() {
    use milly_api::SettingValue;
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new(
        "milly.daily-notes",
        "Daily notes",
        "0.1.0",
        PluginSource::BuiltIn,
        true,
    )];
    ctx.plugin_settings = vec![PluginSetting::new(
        "milly.daily-notes",
        "daily.folder",
        t("settings.plugins.builtinPage.dailyNotesFolder"),
        SettingValue::Text("Daily notes".into()),
    )];

    let listed = blocks(Section::BuiltinPlugins, &config, &ctx);
    let row = listed[0]
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.builtinPage.dailyNotes"))
        .expect("daily notes row");
    assert_eq!(
        row.extra.iter().map(|button| button.action.clone()).collect::<Vec<_>>(),
        vec![Action::PluginOpen("milly.daily-notes".into())],
        "a built-in plugin with its own settings opens a plugin detail page"
    );

    ctx.plugin_page = Some("milly.daily-notes".into());
    let detail = blocks(Section::Plugins, &config, &ctx);
    let rows: Vec<_> = detail.iter().flat_map(|block| &block.rows).collect();
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.builtinPage.dailyNotes")));
    let folder = rows
        .iter()
        .find(|row| row.label == t("settings.plugins.builtinPage.dailyNotesFolder"))
        .expect("daily folder field");
    assert!(matches!(folder.control, Control::Text { commit: true, .. }));
    assert!(matches!(folder.setter, Some(Setter::Plugin(0))));
}

#[test]
fn builtin_native_plugin_settings_render_inside_that_plugin_page_only() {
    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new("milly.books", "Books", "0.1.0", PluginSource::BuiltIn, true)];
    ctx.plugin_page = Some("milly.books".into());

    let detail = blocks(Section::Plugins, &config, &ctx);
    let titles: Vec<&str> = detail.iter().map(|block| block.title.as_str()).collect();
    assert!(titles.contains(&t("settings.font.section").as_str()), "Reader fonts render inside the Books plugin page: {titles:?}");
    assert!(titles.contains(&t("settings.reader.page").as_str()), "Reader page settings render inside the Books plugin page");
    assert!(titles.contains(&t("settings.plugins.detail.details").as_str()), "Details stay with the plugin page");
    assert!(
        detail.iter().all(|block| block.title != t("settings.reader.typesetting") || !block.rows.is_empty()),
        "native Reader blocks are embedded rather than dropped"
    );

    let crumbs = breadcrumbs(Section::Plugins, &ctx);
    assert_eq!(crumbs[0].label, t("settings.plugins.scope.builtin"));
    assert_eq!(crumbs[0].action, Some(Action::PluginBack));
    assert_eq!(crumbs[1].label, t("settings.plugins.builtinPage.books"));
    assert_eq!(
        intro(Section::Plugins, &config, &ctx).map(|intro| intro.description),
        intro(Section::Reader, &config, &ctx).map(|intro| intro.description),
        "the native Reader intro travels with its plugin page"
    );

    assert!(search_blocks(Section::Reader, &config, &ctx).is_empty(), "Reader rows never enter the application search");
    assert!(search_blocks(Section::Dictation, &config, &ctx).is_empty(), "Dictation rows never enter the application search");
    let hits = crate::ui::settings::find(&config, &ctx, "font");
    assert!(
        hits.iter().all(|hit| hit.section != Section::Reader && hit.section != Section::Dictation),
        "global search must not surface plugin-owned settings pages: {hits:?}"
    );
}

#[test]
fn available_plugins_list_states_and_open_a_detail_page() {
    use milly_api::SettingValue;
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![
        PluginInfo::new("demo.lua", "Lua demo", "1.2.0", PluginSource::VaultPack, true),
        PluginInfo::new("other.lua", "Other", "0.1.0", PluginSource::VaultPack, false),
        PluginInfo::new("milly.math", "Math", "0.1.0", PluginSource::BuiltIn, true),
        PluginInfo::new("milly.core", "Milly core", "0.1.0", PluginSource::BuiltIn, true),
    ];
    ctx.plugin_settings = vec![PluginSetting::new("demo.lua", "demo.greeting", "Greeting", SettingValue::Text("hi".into()))];
    ctx.catalog.entries = vec![CatalogRow {
        id: "ext.formula".into(),
        name: "Formula".into(),
        version: "0.9.0".into(),
        description: "Formulas".into(),
        installed: None,
        cached: None,
    }];
    let listed = blocks(Section::Plugins, &config, &ctx);
    let available = listed
        .iter()
        .find(|block| block.title == t("settings.plugins.availableSection"))
        .expect("available plugins block");
    assert_eq!(available.rows.len(), 4);
    assert_eq!(available.rows[0].label, t("settings.plugins.searchInstalled"));
    assert!(matches!(available.rows[0].setter, Some(Setter::PluginSearch)));
    assert_eq!(available.rows[1].label, "Lua demo 1.2.0");
    assert_eq!(available.rows[2].label, "Other 0.1.0");
    assert_eq!(available.rows[3].label, "Formula 0.9.0");
    assert!(
        !available.rows.iter().any(|row| row.label.contains("Math") || row.label.contains("Milly core")),
        "built-in plugins never appear in the third-party Available list"
    );
    assert!(matches!(&available.rows[1].control, Control::Switch(true)));
    assert!(matches!(available.rows[1].setter, Some(Setter::PluginEnabled(0))));
    assert!(available.rows[1].icon.is_some_and(|icon| icon.tone == crate::ui::widgets::PluginTone::Orange));
    assert!(available.rows[3].icon.is_some_and(|icon| icon.tone == crate::ui::widgets::PluginTone::Blue));
    assert!(matches!(&available.rows[2].control, Control::Switch(false)));
    assert!(available.rows[1]
        .extra
        .iter()
        .any(|button| button.action == Action::PluginOpen("demo.lua".into())));
    assert!(
        available.rows[2].extra.is_empty(),
        "a plugin without its own settings has no Settings button"
    );
    assert_eq!(
        available.rows[1].tag.as_ref().map(|(tag, tone)| (tag.clone(), *tone)),
        Some((t("settings.plugins.enabled"), Tone::Success))
    );
    assert_eq!(
        available.rows[2].tag.as_ref().map(|(tag, tone)| (tag.clone(), *tone)),
        Some((t("settings.plugins.disabled"), Tone::Muted))
    );
    assert_eq!(
        available.rows[3].tag.as_ref().map(|(tag, tone)| (tag.clone(), *tone)),
        Some((t("settings.plugins.state.notInstalled"), Tone::Muted))
    );
    let install = match &available.rows[3].control {
        Control::Buttons(buttons) => buttons.iter().map(|button| button.label.clone()).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    assert_eq!(install, vec![t("settings.plugins.install")]);

    let mut broken = PluginInfo::new("broken.lua", "Broken", "1.0.0", PluginSource::VaultPack, true);
    broken.error = Some("boom".into());
    ctx.installed_plugins.push(broken);
    let with_broken = blocks(Section::Plugins, &config, &ctx);
    let rows = &with_broken[0].rows;
    assert_eq!(rows.len(), 5, "search + Lua demo + Other + Formula + Broken");
    assert_eq!(rows[1].label, "Broken 1.0.0", "broken plugins sort first");
    assert_eq!(
        rows[1].tag.as_ref().map(|(tag, tone)| (tag.clone(), *tone)),
        Some((t("settings.plugins.state.error"), Tone::Danger))
    );
    assert_eq!(rows[1].error.as_deref(), Some("boom"));
    assert!(rows[1].extra.iter().any(|button| button.action == Action::PluginReload && button.label == t("common.retry")));
}

#[test]
fn plugin_subpages_carry_breadcrumbs_back_to_the_available_list() {
    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new("demo.lua", "Lua demo", "1.0.0", PluginSource::VaultPack, true)];
    assert!(breadcrumbs(Section::Plugins, &ctx).is_empty(), "the root list needs no crumbs");
    assert!(breadcrumbs(Section::Ui, &ctx).is_empty());

    ctx.plugin_page = Some("demo.lua".into());
    let detail = breadcrumbs(Section::Plugins, &ctx);
    assert_eq!(detail.len(), 2);
    assert_eq!(detail[0].label, t("settings.plugins.tab.available"));
    assert_eq!(detail[0].action, Some(Action::PluginBack));
    assert_eq!(detail[1].label, "Lua demo");
    assert_eq!(detail[1].action, None);
}

#[test]
fn plugins_fill_empty_and_advanced_sections() {
    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let found = blocks(Section::Plugins, &config, &ctx);
    let available = found
        .iter()
        .find(|item| item.title == t("settings.plugins.availableSection"))
        .expect("available plugins block");
    assert!(available.rows.iter().any(|row| row.control == Control::Note
        && row.label == t("settings.plugins.emptyInstalled")));
    ctx.installed_plugins = vec![
        crate::plugins::PluginInfo::new("milly.math", "Math", "0.1.0", crate::plugins::PluginSource::BuiltIn, true),
        crate::plugins::PluginInfo::new("milly.core", "Milly core", "0.1.0", crate::plugins::PluginSource::BuiltIn, true),
    ];
    let builtin_only = blocks(Section::Plugins, &config, &ctx);
    assert!(
        builtin_only[0]
            .rows
            .iter()
            .any(|row| row.control == Control::Note && row.label == t("settings.plugins.emptyInstalled")),
        "built-ins alone do not make the third-party list non-empty"
    );
    ctx.installed_plugins.clear();

    ctx.plugin_tab = PluginTab::Advanced;
    let advanced = blocks(Section::Plugins, &config, &ctx);
    let labels: Vec<&str> = advanced
        .iter()
        .flat_map(|block| &block.rows)
        .map(|row| row.label.as_str())
        .collect();
    assert!(labels.contains(&t("settings.plugins.catalogUrl").as_str()));
    assert!(labels.contains(&t("settings.plugins.githubRepo").as_str()));
    assert!(!labels.contains(&t("settings.plugins.emptyCatalog").as_str()));

    ctx.plugin_tab = PluginTab::Available;
    ctx.installed_plugins = vec![crate::plugins::PluginInfo::new(
        "demo.lua",
        "Lua demo",
        "1.0.0",
        crate::plugins::PluginSource::VaultPack,
        true,
    )];
    ctx.plugin_query = "missing".into();
    let available = blocks(Section::Plugins, &config, &ctx);
    let no_match = available[0]
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.noMatchingPlugins"));
    let expected = t_with("settings.plugins.noMatchingPluginsHint", &[("query", "missing")]);
    assert!(no_match.is_some_and(|row| row.control == Control::Note && row.description.as_deref() == Some(expected.as_str())));
}

#[test]
fn plugin_detail_shows_permissions_settings_errors_and_back() {
    use milly_api::{Permissions, SettingValue};
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut plugin = PluginInfo::new("demo.lua", "Lua demo", "1.2.0", PluginSource::VaultPack, true);
    plugin.description = "A demo pack".into();
    plugin.permissions = Permissions { vault_read: true, network: true, ..Permissions::default() };
    plugin.repository = Some("https://example.org/demo".into());
    plugin.error = Some("main.lua: bad script".into());
    ctx.installed_plugins = vec![plugin];
    ctx.plugin_page = Some("demo.lua".into());
    ctx.plugin_settings = vec![PluginSetting::new(
        "demo.lua",
        "demo.greeting",
        "Greeting",
        SettingValue::Text("hi".into()),
    )];
    ctx.catalog.entries = vec![CatalogRow {
        id: "demo.lua".into(),
        name: "Demo".into(),
        version: "1.3.0".into(),
        description: String::new(),
        installed: Some("1.2.0".into()),
        cached: Some("1.1.0".into()),
    }];
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    let labels = rows.iter().map(|row| row.label.clone()).collect::<Vec<_>>();
    assert!(labels.contains(&"Lua demo".to_owned()));
    assert!(labels.contains(&t("settings.plugins.detail.permissions")));
    assert!(labels.contains(&"Greeting".to_owned()));
    assert!(labels.contains(&t("settings.plugins.detail.actions")));
    let all_blocks = blocks(Section::Plugins, &config, &ctx);
    assert!(all_blocks[0].title.is_empty(), "the overview card has no duplicated heading");
    assert!(all_blocks.iter().any(|block| block.title == t("settings.plugins.detail.details")));
    assert!(!labels.contains(&t("settings.plugins.detail.back")));
    let permission_row = rows.iter().find(|row| row.label == t("settings.plugins.detail.permissions")).unwrap();
    let description = permission_row.description.as_deref().unwrap_or_default();
    assert!(description.contains(&t("settings.plugins.permission.vaultRead")));
    assert!(description.contains(&t("settings.plugins.permission.network")));
    assert!(!description.contains(&t("settings.plugins.permission.vaultWrite")));
    let main = rows.iter().find(|row| row.label == "Lua demo").unwrap();
    assert_eq!(main.error.as_deref(), Some("main.lua: bad script"));
    assert!(main.extra.iter().any(|button| button.action == Action::PluginReload && button.label == t("common.retry")));
    assert!(main.icon.is_some_and(|icon| icon.large), "overview uses a large plugin tile");
    assert!(matches!(main.control, Control::Switch(true)), "the overview switch toggles the plugin");
    assert!(matches!(main.setter, Some(Setter::PluginEnabled(0))));
    let id = rows.iter().find(|row| row.label == t("settings.plugins.detail.id")).unwrap();
    assert!(matches!(&id.control, Control::Status { text, .. } if text == "1.2.0"));
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.detail.health")
        && matches!(&row.control, Control::Status { text, tone: Tone::Danger } if text.as_str() == t("settings.plugins.health.broken"))));
    assert!(rows.iter().any(|row| row.label == "Greeting" && matches!(row.setter, Some(Setter::Plugin(0)))));
    let actions = rows.iter().find(|row| row.label == t("settings.plugins.detail.actions")).unwrap();
    let buttons = match &actions.control {
        Control::Buttons(buttons) => buttons.iter().map(|button| button.label.clone()).collect::<Vec<_>>(),
        _ => Vec::new(),
    };
    assert_eq!(buttons, vec![t("settings.plugins.update"), t("settings.plugins.rollback"), t("settings.plugins.detail.openSource")]);
}

#[test]
fn plugin_detail_shows_health_status() {
    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut plugins = vec![
        PluginInfo::new("demo.lua", "Lua demo", "1.0.0", PluginSource::VaultPack, true),
        PluginInfo::new("off.lua", "Off", "1.0.0", PluginSource::VaultPack, false),
    ];
    let mut broken = PluginInfo::new("broken.lua", "Broken", "1.0.0", PluginSource::VaultPack, true);
    broken.error = Some("boom".into());
    plugins.push(broken);
    ctx.installed_plugins = plugins.clone();
    for plugin in &plugins {
        let (expected_text, expected_tone) = if plugin.error.is_some() {
            (t("settings.plugins.health.broken"), Tone::Danger)
        } else if plugin.enabled {
            (t("settings.plugins.health.active"), Tone::Success)
        } else {
            (t("settings.plugins.health.disabled"), Tone::Muted)
        };
        ctx.plugin_page = Some(plugin.id.clone());
        let rows = blocks(Section::Plugins, &config, &ctx)
            .into_iter()
            .flat_map(|block| block.rows)
            .collect::<Vec<_>>();
        assert!(
            rows.iter().any(|row| row.label == t("settings.plugins.detail.health")
                && matches!(&row.control, Control::Status { text, tone }
                    if text.as_str() == expected_text.as_str() && tone == &expected_tone)),
            "health row for {}",
            plugin.id
        );
    }
}

#[test]
fn github_section_shows_repo_token_release_and_confirmation() {
    use crate::plugin_github::{Asset, AssetView, ReleaseView, RepoRef, SignatureStatus};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.github_repo = "owner/repo".into();
    ctx.secret_names = vec![crate::plugin_github::TOKEN_SECRET.into()];
    let manifest = milly_api::Manifest::parse(
        "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"0.2.0\"\napi_version = 4\nentry = \"main.lua\"\n",
    )
    .unwrap();
    let asset = AssetView {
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
    };
    ctx.github = GithubState {
        status: GithubStatus::Ready,
        error: None,
        target: None,
        release: Some(ReleaseView {
            repo: RepoRef {
                owner: "owner".into(),
                name: "repo".into(),
            },
            tag: "v0.2.0".into(),
            name: Some("Demo".into()),
            commit: "deadbeef".into(),
            body: Some("Release body".into()),
            skipped: None,
            assets: vec![asset],
        }),
        selected: Some(0),
    };
    ctx.plugin_tab = PluginTab::Advanced;
    let found = blocks(Section::Plugins, &config, &ctx);
    let github = found
        .iter()
        .find(|block| block.title == t("settings.plugins.githubSection"))
        .expect("GitHub section");
    assert!(github.rows.iter().any(|row| matches!(row.setter, Some(Setter::GithubRepo))
        && matches!(&row.control, Control::Text { value, .. } if value == "owner/repo")));
    assert!(github.rows.iter().any(|row| matches!(row.setter, Some(Setter::GithubToken))
        && matches!(&row.control, Control::Secret { saved: true, available: true })));
    assert!(github.rows.iter().any(|row| matches!(&row.control, Control::Buttons(buttons)
        if buttons.iter().any(|button| button.action == Action::GithubCheck))));
    assert!(github.rows.iter().any(|row| row.label == t("settings.plugins.githubChecksum")
        && row.description.as_deref() == Some("abcdef")));
    assert!(github.rows.iter().any(|row| row.label == t("settings.plugins.releaseNotes")
        && matches!(&row.control, Control::Status { text, .. } if text == "Release body")));
    assert!(github.rows.iter().any(|row| row.description.as_deref()
        == Some(t("settings.plugins.githubUnsignedWarning").as_str())));
    let confirm = github
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.githubConfirm"))
        .expect("confirmation row");
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstall && button.enabled));

    ctx.github.release.as_mut().unwrap().assets[0].signature =
        SignatureStatus::Invalid("bad signature".into());
    let found = blocks(Section::Plugins, &config, &ctx);
    let github = found
        .iter()
        .find(|block| block.title == t("settings.plugins.githubSection"))
        .expect("GitHub section");
    let confirm = github
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.githubConfirm"))
        .expect("confirmation row");
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstall && !button.enabled));
}

#[test]
fn github_plugin_detail_offers_update_check_and_rollback() {
    use crate::plugins::{GithubInfo, PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut plugin = PluginInfo::new("demo.lua", "Lua demo", "1.2.0", PluginSource::GitHub, true);
    plugin.repository = Some("https://github.com/owner/repo".into());
    plugin.github = Some(GithubInfo {
        repo: "owner/repo".into(),
        tag: Some("v1.2.0".into()),
        commit: Some("abc".into()),
    });
    plugin.cached_version = Some("1.1.0".into());
    ctx.installed_plugins = vec![plugin];
    ctx.plugin_page = Some("demo.lua".into());
    let rows = blocks(Section::Plugins, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect::<Vec<_>>();
    let main = rows
        .iter()
        .find(|row| row.label == "Lua demo")
        .expect("plugin overview");
    assert!(matches!(main.control, Control::Switch(true)));
    assert!(main.icon.is_some_and(|icon| icon.large));
    let actions = rows
        .iter()
        .find(|row| row.label == t("settings.plugins.detail.actions"))
        .expect("plugin actions");
    let Control::Buttons(buttons) = &actions.control else {
        panic!("plugin buttons")
    };
    assert!(buttons.iter().any(|button| {
        button.action == Action::GithubCheckUpdate("demo.lua".into())
    }));
    assert!(buttons.iter().any(|button| matches!(
        &button.action,
        Action::CatalogRollback(id, version) if id == "demo.lua" && version == "1.1.0"
    )));
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.detail.id")
        && row.description.as_deref().is_some_and(|text| text.contains(&t("settings.plugins.github")))));
    let health_row = rows.iter().find(|row| row.label == t("settings.plugins.detail.health")).unwrap();
    assert!(health_row.description.as_deref()
        .is_some_and(|text| text.contains("1.1.0")));
}

#[test]
fn github_update_shows_version_and_permission_diff_and_requires_confirmation() {
    use milly_api::Permissions;

    use crate::plugin_github::{Asset, AssetView, ReleaseView, RepoRef, SignatureStatus};
    use crate::plugins::{GithubInfo, PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut plugin = PluginInfo::new("demo.lua", "Lua demo", "1.0.0", PluginSource::GitHub, true);
    plugin.permissions = Permissions { vault_read: true, ..Permissions::default() };
    plugin.repository = Some("https://github.com/owner/repo".into());
    plugin.github = Some(GithubInfo {
        repo: "owner/repo".into(),
        tag: Some("v1.0.0".into()),
        commit: Some("old".into()),
    });
    ctx.installed_plugins = vec![plugin];
    ctx.plugin_page = Some("demo.lua".into());
    let asset = |permissions: &str| {
        let manifest = milly_api::Manifest::parse(&format!(
            "id = \"demo.lua\"\nname = \"Demo\"\nversion = \"2.0.0\"\napi_version = 4\nentry = \"main.lua\"\n\n[permissions]\n{permissions}\n"
        ))
        .unwrap();
        AssetView {
            asset: Asset { id: 1, name: "demo.millypack".into(), size: 10 },
            sha256: "abcdef".into(),
            manifest,
            signature_asset: None,
            signature: SignatureStatus::Unsigned,
            compatible: None,
        }
    };
    ctx.github = GithubState {
        status: GithubStatus::Ready,
        error: None,
        target: Some("demo.lua".into()),
        release: Some(ReleaseView {
            repo: RepoRef { owner: "owner".into(), name: "repo".into() },
            tag: "v2.0.0".into(),
            name: Some("Demo".into()),
            commit: "new".into(),
            body: None,
            skipped: None,
            assets: vec![asset("vault_read = true\nnetwork = true")],
        }),
        selected: Some(0),
    };
    let rows = |ctx: &Context| {
        blocks(Section::Plugins, &config, ctx)
            .into_iter()
            .flat_map(|block| block.rows)
            .collect::<Vec<_>>()
    };
    let found = rows(&ctx);
    assert!(found.iter().any(|row| row.label == t("settings.plugins.updateVersionChange")
        && matches!(&row.control, Control::Status { text, .. } if text.as_str() == "1.0.0 → 2.0.0")));
    assert!(found.iter().any(|row| row.label == t("settings.plugins.updatePermissionsAdded")
        && matches!(&row.control, Control::Status { text, .. } if text.as_str() == t("settings.plugins.permission.network").as_str())));
    assert!(!found.iter().any(|row| row.label == t("settings.plugins.updatePermissionsRemoved")));
    let confirm = found.iter().find(|row| row.label == t("settings.plugins.githubConfirm")).unwrap();
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstallConfirm && button.enabled));

    // Same permissions as the installed version: a plain update, no extra dialog.
    ctx.github.release.as_mut().unwrap().assets[0] = asset("vault_read = true");
    let found = rows(&ctx);
    assert!(!found.iter().any(|row| row.label == t("settings.plugins.updatePermissionsAdded")));
    let confirm = found.iter().find(|row| row.label == t("settings.plugins.githubConfirm")).unwrap();
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstall));

    // Dropping a permission is shown too.
    ctx.github.release.as_mut().unwrap().assets[0] = asset("network = true");
    let found = rows(&ctx);
    assert!(found.iter().any(|row| row.label == t("settings.plugins.updatePermissionsRemoved")
        && matches!(&row.control, Control::Status { text, .. } if text.as_str() == t("settings.plugins.permission.vaultRead").as_str())));
    assert!(found.iter().any(|row| row.label == t("settings.plugins.updatePermissionsAdded")
        && matches!(&row.control, Control::Status { text, .. } if text.as_str() == t("settings.plugins.permission.network").as_str())));

    // A new GitHub install with dangerous permissions asks first too.
    ctx.installed_plugins.clear();
    ctx.plugin_page = None;
    ctx.plugin_tab = PluginTab::Advanced;
    ctx.github.target = None;
    ctx.github.release.as_mut().unwrap().assets[0] = asset("network = true");
    let found = rows(&ctx);
    let confirm = found.iter().find(|row| row.label == t("settings.plugins.githubConfirm")).unwrap();
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstallConfirm));
    ctx.github.release.as_mut().unwrap().assets[0] = asset("vault_read = true");
    let found = rows(&ctx);
    let confirm = found.iter().find(|row| row.label == t("settings.plugins.githubConfirm")).unwrap();
    let Control::Buttons(buttons) = &confirm.control else {
        panic!("confirmation buttons")
    };
    assert!(buttons.iter().any(|button| button.action == Action::GithubInstall));
}

#[test]
fn all_plugin_settings_filter_by_title_owner_and_description() {
    use milly_api::SettingValue;
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    let mut demo = PluginInfo::new("demo.lua", "Lua demo", "1.2.0", PluginSource::VaultPack, true);
    demo.description = "Greeting tools".into();
    let mut other = PluginInfo::new("other.lua", "Silent tools", "1.0.0", PluginSource::VaultPack, true);
    other.description = "Background helpers".into();
    ctx.installed_plugins = vec![demo, other];
    ctx.plugin_settings = vec![
        PluginSetting::new(
            "demo.lua",
            "demo.greeting",
            "Greeting",
            SettingValue::Text("hi".into()),
        ),
        PluginSetting::new(
            "other.lua",
            "other.flag",
            "Flag",
            SettingValue::Bool(true),
        ),
    ];
    let block = |ctx: &Context| {
        blocks(Section::Plugins, &config, ctx)
            .into_iter()
            .find(|block| block.title == t("settings.plugins.availableSection"))
            .expect("available plugins block")
    };
    let first = block(&ctx);
    assert_eq!(first.rows.len(), 3);
    assert!(matches!(first.rows[0].setter, Some(Setter::PluginSearch)));
    assert_eq!(first.rows[1].label, "Lua demo 1.2.0");
    assert_eq!(first.rows[2].label, "Silent tools 1.0.0");
    ctx.plugin_query = "silent".into();
    let found = block(&ctx);
    assert_eq!(found.rows.len(), 2, "the plugin name matches even when no setting title does");
    assert_eq!(found.rows[1].label, "Silent tools 1.0.0");
    ctx.plugin_query = "background".into();
    assert_eq!(block(&ctx).rows[1].label, "Silent tools 1.0.0", "the plugin description is searchable");
    ctx.plugin_query = "greeting".into();
    let found = block(&ctx);
    assert_eq!(found.rows.len(), 2);
    assert_eq!(found.rows[1].label, "Lua demo 1.2.0");
    let matching = t_with("settings.plugins.matchingSettings", &[("settings", "Greeting")]);
    assert!(found.rows[1].description.as_deref().is_some_and(|text| text.contains(&matching)), "the matching setting is named");
}

#[test]
fn plugin_settings_get_text_number_and_switch_rows() {
    use milly_api::SettingValue;
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new(
        "demo.lua",
        "Lua demo",
        "1.0.0",
        PluginSource::VaultPack,
        true,
    )];
    ctx.plugin_page = Some("demo.lua".into());
    ctx.plugin_settings = vec![
        PluginSetting::new(
            "demo.lua",
            "demo.greeting",
            "Greeting",
            SettingValue::Text("hi".into()),
        ),
        PluginSetting::new(
            "demo.lua",
            "demo.flag",
            "Flag",
            SettingValue::Bool(true),
        ),
        PluginSetting::new(
            "demo.lua",
            "demo.count",
            "Count",
            SettingValue::Number(2.0),
        ),
    ];

    let blocks = blocks(Section::Plugins, &config, &ctx);
    assert!(blocks[0].rows.iter().any(|row| matches!(row.setter, Some(Setter::PluginSearch))));
    let rows: Vec<_> = blocks.iter().flat_map(|block| &block.rows).collect();
    let setting = |label: &str| rows.iter().find(|row| row.label == label).copied().unwrap();
    assert!(matches!(setting("Greeting").control, Control::Text { commit: true, .. }));
    assert!(matches!(setting("Flag").control, Control::Switch(true)));
    assert!(matches!(setting("Count").control, Control::Number(_)));
    assert!(matches!(setting("Greeting").setter, Some(Setter::Plugin(0))));
    assert!(matches!(setting("Count").setter, Some(Setter::Plugin(2))));
}

#[test]
fn rich_plugin_settings_render_select_groups_show_if_and_field_errors() {
    use milly_api::{SettingChoice, SettingCondition, SettingValue};
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new(
        "demo.lua",
        "Lua demo",
        "1.0.0",
        PluginSource::VaultPack,
        true,
    )];
    let mut mode = PluginSetting::new(
        "demo.lua",
        "demo.mode",
        "Mode",
        SettingValue::Text("advanced".into()),
    );
    mode.description = Some("Choose how the pack behaves".into());
    mode.group = Some("General".into());
    mode.order = Some(2);
    mode.choices = vec![
        SettingChoice { value: "simple".into(), label: "Simple".into() },
        SettingChoice { value: "advanced".into(), label: "Advanced".into() },
    ];
    let mut detail = PluginSetting::new(
        "demo.lua",
        "demo.detail",
        "Detail",
        SettingValue::Text("x".into()),
    );
    detail.group = Some("Limits".into());
    detail.order = Some(1);
    detail.show_if = Some(SettingCondition {
        key: "demo.mode".into(),
        equals: SettingValue::Text("advanced".into()),
    });
    let mut hidden = PluginSetting::new(
        "demo.lua",
        "demo.hidden",
        "Hidden",
        SettingValue::Number(1.0),
    );
    hidden.group = Some("Limits".into());
    hidden.show_if = Some(SettingCondition {
        key: "demo.mode".into(),
        equals: SettingValue::Text("simple".into()),
    });
    let mut count = PluginSetting::new(
        "demo.lua",
        "demo.count",
        "Count",
        SettingValue::Number(3.0),
    );
    count.group = Some("General".into());
    count.order = Some(5);
    count.min = Some(1.0);
    count.max = Some(4.0);
    count.error = Some("must be at most 4".into());
    ctx.plugin_settings = vec![mode, detail, hidden, count];
    ctx.plugin_page = Some("demo.lua".into());

    let detail_blocks = blocks(Section::Plugins, &config, &ctx);
    let titles = detail_blocks.iter().map(|block| block.title.clone()).collect::<Vec<_>>();
    assert_eq!(titles, vec![String::new(), "Limits".into(), "General".into(), "Details".into()]);
    let all_rows = detail_blocks.iter().flat_map(|block| &block.rows).collect::<Vec<_>>();
    assert!(!all_rows.iter().any(|row| row.label == "Hidden"), "show_if hides the field");
    let mode_row = all_rows.iter().find(|row| row.label == "Mode").unwrap();
    let description = mode_row.description.as_deref().unwrap_or_default();
    assert!(description.contains("Choose how the pack behaves"));
    assert_eq!(mode_row.tag, None, "the group is the block title, not a repeated row tag");
    let Control::Dropdown { options, selected } = &mode_row.control else {
        panic!("choices render as a dropdown");
    };
    assert_eq!(options, &vec!["Simple".to_owned(), "Advanced".to_owned()]);
    assert_eq!(*selected, 1);
    let general = detail_blocks.iter().find(|block| block.title == "General").unwrap();
    assert_eq!(
        general.rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(),
        vec!["Mode", "Count"],
        "order sorts settings inside a group"
    );
    let count_row = general.rows.iter().find(|row| row.label == "Count").unwrap();
    assert!(matches!(
        &count_row.control,
        Control::Number(number) if number.min == 1.0 && number.max == 4.0
    ));
    assert_eq!(count_row.error.as_deref(), Some("must be at most 4"));

    ctx.plugin_query = "behaves".into();
    let searched = blocks(Section::Plugins, &config, &ctx);
    let labels: Vec<_> = searched.iter().flat_map(|block| block.rows.iter().map(|row| row.label.as_str())).collect();
    assert!(labels.contains(&"Mode"), "setting description is searchable");
    assert!(!labels.contains(&"Count"), "non-matching settings are hidden");
    ctx.plugin_query = "limits".into();
    let searched = blocks(Section::Plugins, &config, &ctx);
    let detail = searched.iter().find(|block| block.title == "Limits").expect("matching group");
    assert_eq!(detail.rows.len(), 1);
    assert_eq!(detail.rows[0].label, "Detail", "group name is searchable");
    assert!(detail.rows[0].error.is_none());
    ctx.plugin_query = "zzz".into();
    let searched = blocks(Section::Plugins, &config, &ctx);
    let rows: Vec<_> = searched.iter().flat_map(|block| &block.rows).collect();
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.noMatchingSettings") && row.control == Control::Note));
}

#[test]
fn secret_plugin_settings_mask_values_and_show_the_storage_warning() {
    use milly_api::SettingValue;
    use milly_kernel::PluginSetting;

    use crate::plugins::{PluginInfo, PluginSource};

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.installed_plugins = vec![PluginInfo::new(
        "demo.lua",
        "Lua demo",
        "1.0.0",
        PluginSource::VaultPack,
        true,
    )];
    ctx.plugin_page = Some("demo.lua".into());
    ctx.secret_names = vec![milly_kernel::secret_name("demo.lua", "demo.token")];
    let mut setting = PluginSetting::new(
        "demo.lua",
        "demo.token",
        "API token",
        SettingValue::Text("secret:demo.token".into()),
    );
    setting.secret = true;
    ctx.plugin_settings = vec![setting];
    let first_blocks = blocks(Section::Plugins, &config, &ctx);
    let rows: Vec<_> = first_blocks.iter().flat_map(|block| block.rows.iter()).collect();
    let row = rows.iter().find(|row| row.label == "API token").unwrap();
    assert!(matches!(row.control, Control::Secret { saved: true, available: true }));
    assert!(!row.description.as_deref().unwrap_or_default().contains("secret:demo.token"));
    assert!(rows.iter().any(|row| row.label == t("settings.plugins.secretNote") && row.control == Control::Note));
    assert!(!rows.iter().any(|row| row.description.as_deref().is_some_and(|text| text.contains(&t("settings.plugins.secretHint")))));

    ctx.secrets_warning = Some("no secure backend".into());
    let blocks = blocks(Section::Plugins, &config, &ctx);
    let rows: Vec<_> = blocks.iter().flat_map(|block| block.rows.iter()).collect();
    let warning = rows.iter().find(|row| row.label == t("settings.plugins.secretStorage")).unwrap();
    assert!(matches!(
        &warning.control,
        Control::Status { text, tone: Tone::Danger }
            if text.contains("no secure backend")
    ));
    let secret = rows.iter().find(|row| row.label == "API token").unwrap();
    assert!(matches!(secret.control, Control::Secret { saved: true, available: false }));
}

#[test]
fn plugin_advanced_settings_show_safe_mode_and_the_local_journal() {
    use crate::plugins::PluginJournalEvent;

    let _lock = crate::i18n::locked("en");
    let config = AppConfig::default();
    let mut ctx = Context::new(1.0);
    ctx.plugin_tab = PluginTab::Advanced;
    ctx.vault_safe_mode = true;
    ctx.plugin_journal = vec![crate::plugins::PluginJournalEntry {
        id: 2,
        plugin: "demo.lua".into(),
        version: "1.0.0".into(),
        source: "vault".into(),
        event: PluginJournalEvent::Denied,
        permissions: vec!["network".into()],
        at_ms: 1_700_000_000_000,
        message: Some("permissions not confirmed".into()),
    }];
    let blocks = blocks(Section::Plugins, &config, &ctx);
    let advanced = blocks
        .iter()
        .find(|block| block.title == t("settings.plugins.section"))
        .expect("advanced plugin block");
    let safe = advanced
        .rows
        .iter()
        .find(|row| row.label == t("settings.plugins.safeMode"))
        .expect("safe mode switch");
    assert_eq!(safe.control, Control::Switch(true));
    assert!(matches!(safe.setter, Some(Setter::PluginSafeMode)));

    let journal = blocks
        .iter()
        .find(|block| block.title == t("settings.plugins.journal"))
        .expect("plugin journal block");
    assert_eq!(journal.rows[0].label, "demo.lua 1.0.0");
    let denied = t("settings.plugins.journalEvent.denied");
    assert_eq!(
        journal.rows[0].tag.as_ref().map(|(tag, tone)| (tag == &denied, *tone)),
        Some((true, Tone::Danger))
    );
    assert!(journal.rows[0]
        .description
        .as_deref()
        .unwrap_or_default()
        .contains("permissions not confirmed"));
    assert!(journal.rows.iter().any(|row| matches!(
        &row.control,
        Control::Buttons(buttons) if buttons.iter().any(|button| button.action == Action::PluginJournalClear)
    )));
}

#[test]
fn mermaid_settings_have_appearance_but_no_engine_selector() {
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let blocks = blocks(Section::Mermaid, &config, &ctx);
    assert_eq!(blocks.len(), 1, "Mermaid settings have one appearance section");
    let rows: Vec<_> = blocks.into_iter().flat_map(|block| block.rows).collect();
    assert!(
        !rows.iter().any(|row| row.label.contains("engine")),
        "Mermaid no longer offers a Classic/Next engine switch"
    );
    assert!(rows.iter().any(|row| row.label == t("settings.mermaid.connectors")));
}

#[test]
fn mermaid_appearance_settings_offer_all_six_global_presets() {
    let config = AppConfig::default();
    let ctx = Context::new(1.0);
    let rows: Vec<_> = blocks(Section::Mermaid, &config, &ctx)
        .into_iter()
        .flat_map(|block| block.rows)
        .collect();
    let find = |key: &str| rows.iter().find(|row| row.label == t(key)).unwrap_or_else(|| panic!("missing {key}"));
    let connectors = find("settings.mermaid.connectors");
    let Control::Segmented { options, selected } = &connectors.control else { panic!("connectors segmented") };
    assert_eq!(options.len(), 2);
    assert_eq!(*selected, 0, "Smooth is the default");
    let Some(Setter::Config(set)) = connectors.setter else { panic!("connectors setter") };
    let mut changed = config.clone();
    set(&mut changed, &Value::Index(1));
    assert_eq!(changed.editor.mermaid_connectors, "straight");

    let shadows = find("settings.mermaid.shadows");
    assert_eq!(shadows.control, Control::Switch(true));
    let Some(Setter::Config(set)) = shadows.setter else { panic!("shadows setter") };
    set(&mut changed, &Value::Bool(false));
    assert!(!changed.editor.mermaid_shadows);

    let line = find("settings.mermaid.lineWidth");
    let Control::Segmented { options, selected } = &line.control else { panic!("line width segmented") };
    assert_eq!(options.len(), 3);
    assert_eq!(*selected, 1);
    let Some(Setter::Config(set)) = line.setter else { panic!("line width setter") };
    set(&mut changed, &Value::Index(2));
    assert_eq!(changed.editor.mermaid_line_width, "bold");

    let density = find("settings.mermaid.density");
    let Control::Segmented { options, selected } = &density.control else { panic!("density segmented") };
    assert_eq!(options.len(), 3);
    assert_eq!(*selected, 1);
    let Some(Setter::Config(set)) = density.setter else { panic!("density setter") };
    set(&mut changed, &Value::Index(0));
    assert_eq!(changed.editor.mermaid_density, "compact");

    let gradients = find("settings.mermaid.gradients");
    assert_eq!(gradients.control, Control::Switch(true));
    let Some(Setter::Config(set)) = gradients.setter else { panic!("gradients setter") };
    set(&mut changed, &Value::Bool(false));
    assert!(!changed.editor.mermaid_gradients);

    let corners = find("settings.mermaid.corners");
    let Control::Segmented { options, selected } = &corners.control else { panic!("corners segmented") };
    assert_eq!(options.len(), 3);
    assert_eq!(*selected, 1);
    let Some(Setter::Config(set)) = corners.setter else { panic!("corners setter") };
    set(&mut changed, &Value::Index(2));
    assert_eq!(changed.editor.mermaid_corners, "soft");

    let hover = find("settings.mermaid.hoverHighlight");
    assert_eq!(hover.control, Control::Switch(true));
    let Some(Setter::Config(set)) = hover.setter else { panic!("hover highlight setter") };
    set(&mut changed, &Value::Bool(false));
    assert!(!changed.editor.mermaid_hover_highlight);
}

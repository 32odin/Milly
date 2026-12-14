use super::*;

impl App {
    pub fn new(workspace: Workspace, initial_text: String) -> Self {
        let tree = FileTree::new(workspace.root.clone(), &workspace.data_dir, Arc::clone(&workspace.wake));
        let interface = Interface::load(&workspace.data_dir);
        let navigation = crate::navigation::Navigation::load(&workspace.data_dir, workspace.root.folder());
        let (session, tabs) = match workspace.root.folder().and_then(|root| Session::open(&workspace.core, root)) {
            Some((session, tabs)) => (Some(session), tabs),
            None => (None, Tabs::default()),
        };
        let (panel_tx, panel_rx) = channel();
        let (search_tx, search_rx) = channel();
        let (picked_tx, picked_rx) = channel();
        let (home_tx, home_rx) = channel();
        let (titles_tx, titles_rx) = channel();
        let workspace_wake = Arc::clone(&workspace.wake);
        let data_dir = workspace.data_dir.clone();
        let auto_update = workspace.core.settings.get_config().updates.auto;
        let default_mode = crate::ui::editor::Mode::from_setting(&workspace.core.settings.get_config().editor.mode);
        let scope = workspace.root.folder().map(Path::to_path_buf).unwrap_or_else(|| data_dir.clone());
        let vault = milly_kernel::KernelVault::new(Arc::clone(&workspace.core), scope);
        let mut plugin_host = milly_kernel::KernelHost::new(Some(vault));
        plugin_host.set_text_measure(Arc::new(crate::text_measure::Native));
        let mut plugin_registry = milly_kernel::PluginRegistry::new();
        plugin_registry.register(crate::plugins::core_manifest(), Box::new(crate::plugins::MillyCore)).expect("built-in plugin");
        plugin_registry.register(crate::plugins::daily_manifest(), Box::new(crate::plugins::DailyNotes)).expect("daily-notes plugin");
        plugin_registry.register(milly_plugin_hello::manifest(), Box::new(milly_plugin_hello::Hello)).expect("hello plugin");
        plugin_registry.register(milly_plugin_mermaid::manifest(), Box::new(milly_plugin_mermaid::Mermaid)).expect("mermaid plugin");
        plugin_registry.register(milly_plugin_math::manifest(), Box::new(milly_plugin_math::Math)).expect("math plugin");
        plugin_registry.register(milly_plugin_bases::manifest(), Box::new(milly_plugin_bases::Bases)).expect("bases plugin");
        plugin_registry.register(milly_plugin_dataview::manifest(), Box::new(milly_plugin_dataview::Dataview)).expect("dataview plugin");
        plugin_registry.register(milly_plugin_speech::manifest(), Box::new(milly_plugin_speech::Speech)).expect("speech plugin");
        plugin_registry.register(milly_plugin_books::manifest(), Box::new(milly_plugin_books::Books)).expect("books plugin");
        for (id, result) in plugin_registry.activate(&mut plugin_host) {
            if let Err(error) = result {
                report!("плагин {id} не активен: {error}");
            }
        }
        for (level, message) in plugin_host.messages() {
            report!("плагин {level:?}: {message}");
        }
        if plugin_registry.is_empty() {
            report!("плагинов не зарегистрировано");
        }
        report!("команд плагинов: {}", plugin_host.commands().len());
        let mut app = App {
            workspace,
            tree,
            chrome: None,
            interface,
            popup: None,
            typing: None,
            graph: graph_page::GraphState::default(),
            reader: None,
            suggest_layer: None,
            editor_menu: None,
            find: None,
            note: None,
            opening: None,
            text: crop::Rope::from(initial_text),
            system_dark: false,
            tabs,
            modes: HashMap::new(),
            default_mode,
            plugin_registry,
            plugin_host,
            plugin_menu: Vec::new(),
            view_buttons: Vec::new(),
            tag_notes: Vec::new(),
            renaming_tab: None,
            rename_field: None,
            session,
            maximized: false,
            listing: None,
            panel_key: None,
            panel_generation: 0,
            outline_scan: Default::default(),
            panel_tx,
            panel_rx,
            panel_body: None,
            retention_done: Arc::default(),
            chores: Vec::new(),
            controls: None,
            window: Size::ZERO,
            resizing: None,
            history: None,
            history_body: None,
            opened_versions: HashMap::new(),
            version_view: None,
            version_notice: None,
            search_tx,
            search_rx,
            vault_error: None,
            note_ids: None,
            hidden: 0,
            view: None,
            view_due: None,
            live_due: None,
            restore: None,
            embeds: None,
            navigation,
            renaming_to: None,
            hero_shown: None,
            picked_tx,
            failed_renames: channel(),
            files_undo: file_ops::Journal::default(),
            picked_rx,
            home: None,
            home_tx,
            home_rx,
            home_generation: 0,
            shown: None,
            titles_tx,
            titles_rx,
            hold: None,
            dictation: crate::dictation::Dictation::new(&data_dir, Arc::clone(&workspace_wake)),
            spoken: Default::default(),
            quick: Default::default(),
            keyboard: false,
            updater: crate::updater::Updater::new(data_dir, Arc::clone(&workspace_wake)),
            update: Default::default(),
            open_error: None,
            open_error_ids: None,
            save_error_ids: None,
            pending_reveal: None,
        };
        crate::cover::set_waker(Arc::clone(&app.workspace.wake));
        let workspace_path = app.workspace.root.folder().map(|root| root.display().to_string());
        app.plugin_host.emit(milly_api::EventKind::WorkspaceChanged, workspace_path);
        app.start_index();
        if crate::system::DESKTOP {
            app.workspace.core.apply_mcp_settings();
        }
        if crate::updater::ASKS {
            app.updater.check();
        } else if auto_update {
            app.updater.install();
        }
        let remote = app.workspace.data_dir.join("remote");
        app.own(jobs::detach("очистка временных файлов", move || {
            embeds::prune_remote(&remote);
            if crate::updater::available() {
                aquilum_core::files::remove_matching(&std::env::temp_dir(), |name| name.starts_with(crate::updater::UPDATE_DIR));
            }
        }));
        app.refresh_home();
        app.cleanup_retention();
        app
    }
}

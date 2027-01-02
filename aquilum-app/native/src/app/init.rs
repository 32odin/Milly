use super::*;

impl App {
    /// The first window of the process: also starts process-wide services (MCP,
    /// updater, temp cleanup).
    pub fn new(workspace: Workspace, initial_text: String, window_id: impl Into<String>) -> Self {
        Self::build(workspace, initial_text, window_id.into(), true, false)
    }

    /// An additional window: same core, its own vault, no process-wide restarts.
    pub fn new_secondary(workspace: Workspace, initial_text: String, window_id: impl Into<String>) -> Self {
        Self::build(workspace, initial_text, window_id.into(), false, false)
    }

    /// Standalone desktop Settings window: same core and vault context as the
    /// requesting window, but no tabs, editor, indexing or watcher state.
    pub fn new_settings(
        workspace: Workspace,
        request: crate::app::SettingsWindowRequest,
        window_id: impl Into<String>,
    ) -> Self {
        let mut app = Self::build(workspace, String::new(), window_id.into(), false, true);
        app.settings_only = true;
        app.settings_initial = Some(request);
        app
    }

    fn build(
        workspace: Workspace,
        initial_text: String,
        window_id: String,
        process_init: bool,
        settings_only: bool,
    ) -> Self {
        let tree = FileTree::new(workspace.root.clone(), &workspace.data_dir, Arc::clone(&workspace.wake));
        let interface = Interface::load_keyed(&workspace.data_dir, &window_id);
        let navigation = crate::navigation::Navigation::load(&workspace.data_dir, workspace.root.folder());
        let session_root = matches!(&workspace.root, crate::workspace::Root::Vault(_)).then(|| workspace.root.folder()).flatten();
        let (session, tabs) = match session_root.and_then(|root| Session::open(&workspace.core, root, &window_id)) {
            Some((session, tabs)) => (Some(session), tabs),
            None => (None, Tabs::default()),
        };
        let (panel_tx, panel_rx) = channel();
        let (search_tx, search_rx) = channel();
        let (picked_tx, picked_rx) = channel();
        let (home_tx, home_rx) = channel();
        let (titles_tx, titles_rx) = channel();
        let (catalog_tx, catalog_rx) = channel();
        let (github_tx, github_rx) = channel();
        let (git_tx, git_rx) = channel();
        let workspace_wake = Arc::clone(&workspace.wake);
        let data_dir = workspace.data_dir.clone();
        let auto_update = workspace.core.settings.get_config().updates.auto;
        let (cache_count, cache_bytes) = crate::plugin_cache::PackageCache::new(&data_dir).count_size();
        let secrets = crate::secrets::open(&data_dir);
        let default_mode = crate::ui::editor::Mode::from_setting(&workspace.core.settings.get_config().editor.mode);
        let (vault_profile, profile_error) =
            crate::vault_profile::VaultProfile::load(workspace.root.folder());
        let (vault_theme, vault_snippets, theme_error) = crate::vault_theme::load_with_snippets(
            workspace.root.folder(),
            &vault_profile.appearance,
        );
        let density = crate::ui::theme::Density::from_setting(&workspace.core.settings.get_config().ui.density);
        let mut app = App {
            workspace,
            window_id,
            profile: None,
            window_directory: None,
            appearance_owner: {
                static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            },
            appearance: std::cell::RefCell::new(None),
            tree,
            chrome: None,
            interface,
            settings_only,
            delegate_settings: false,
            settings_request: None,
            settings_initial: None,
            popup: None,
            typing: None,
            graph: graph_page::GraphState::default(),
            feed_rows: Vec::new(),
            feed_today: Vec::new(),
            feed_back: None,
            properties: panel::PropertyPanel::default(),
            reader: None,
            suggest_layer: None,
            editor_menu: None,
            editor_menu_spell: None,
            find: None,
            note: None,
            held: Vec::new(),
            quiet_save_event: false,
            opening: None,
            text: crop::Rope::from(initial_text),
            system_dark: false,
            tabs,
            modes: HashMap::new(),
            default_mode,
            vault_profile,
            #[cfg(test)]
            launched: Vec::new(),
            vault_theme,
            vault_snippets,
            shortcut_capture: None,
            shortcut_pending: None,
            density,
            plugin_registry: milly_kernel::PluginRegistry::new(),
            plugin_host: milly_kernel::KernelHost::default(),
            plugin_tab_page: None,
            guest_watch: None,
            secrets,
            installed_plugins: Vec::new(),
            plugin_page: None,
            plugin_scope: Default::default(),
            plugin_tab: Default::default(),
            plugin_search: String::new(),
            plugin_menu: Vec::new(),
            view_buttons: Vec::new(),
            ribbon_buttons: Vec::new(),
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
            panel_loading: false,
            retention_done: Arc::default(),
            chores: Vec::new(),
            controls: None,
            window: Size::ZERO,
            resizing: None,
            history: None,
            history_body: None,
            git_panel: None,
            git_body: None,
            opened_versions: HashMap::new(),
            version_view: None,
            version_notice: None,
            search_tx,
            search_rx,
            vault_error: None,
            note_ids: None,
            note_scroll: 0.0,
            note_chrome_hidden: false,
            hidden: 0,
            view: None,
            view_due: None,
            live_due: None,
            plugin_reload_due: None,
            restore: None,
            embeds: None,
            navigation,
            renaming_to: None,
            hero_shown: None,
            picked_tx,
            failed_renames: channel(),
            files_undo: file_ops::Journal::default(),
            transfer_folders: Vec::new(),
            transfer_target: None,
            transfer_vaults: Vec::new(),
            transfer_pending: None,
            picked_rx,
            home: None,
            home_tx,
            home_rx,
            home_generation: 0,
            shown: None,
            titles_tx,
            titles_rx,
            catalog: crate::ui::settings::schema::CatalogState { cache_count, cache_bytes, ..Default::default() },
            catalog_data: None,
            pending_catalog: None,
            catalog_previews: HashMap::new(),
            catalog_tx,
            catalog_rx,
            semantic_job: None,
            github: crate::ui::settings::schema::GithubState::default(),
            github_repo: String::new(),
            github_tx,
            github_rx,
            git_tx,
            git_rx,
            hold: None,
            dictation: crate::dictation::Dictation::new(&data_dir, Arc::clone(&workspace_wake)),
            spoken: Default::default(),
            quick: Default::default(),
            keyboard: false,
            keyboard_hide: false,
            updater: crate::updater::Updater::new(data_dir, Arc::clone(&workspace_wake)),
            pending_update: None,
            update: Default::default(),
            notices: Default::default(),
            open_error: None,
            open_error_ids: None,
            save_error_ids: None,
            conflict_banner_ids: None,
            seen_syncthing_conflicts: Default::default(),
            pending_reveal: None,
            pending_mention: None,
            mcp_confirmations: Default::default(),
            plugin_view_file: None,
            preview_shown: None,
            preview_focus: None,
            canvas_selection: None,
            canvas_undo: Vec::new(),
            canvas_redo: Vec::new(),
        };
        if let Some(error) = profile_error {
            report!("Профиль vault не загружен: {error}");
        }
        if let Some(error) = theme_error {
            report!("Тема vault не загружена: {error}");
        }
        if let Some(warning) = app.secrets.warning() {
            report!("{warning}");
        }
        app.sync_shortcuts();
        app.install_plugins();
        if !app.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) && app.tabs.has_feed() {
            app.tabs.close_feed();
        }
        if !settings_only {
            crate::cover::set_waker(Arc::clone(&app.workspace.wake));
            let workspace_path = app.workspace.root.folder().map(|root| root.display().to_string());
            app.plugin_host.emit(milly_api::EventKind::WorkspaceChanged, workspace_path);
            app.start_index();
            if process_init {
                if crate::system::DESKTOP {
                    app.workspace.core.apply_mcp_settings();
                }
                if crate::updater::ASKS {
                    app.updater.check();
                } else if auto_update {
                    app.updater.install();
                }
                let remote = app.workspace.data_dir.join("remote");
                let cleanup_data = app.workspace.data_dir.clone();
                app.own(jobs::detach("очистка временных файлов", move || {
                    embeds::prune_remote(&remote);
                    if crate::updater::available() {
                        crate::updater::cleanup_attempt(&cleanup_data);
                    }
                }));
            }
            app.refresh_home();
            app.cleanup_retention();
            app.scan_syncthing_conflicts();
        }
        app
    }
}

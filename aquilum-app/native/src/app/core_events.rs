use super::*;

impl App {
    pub fn on_core_events(&mut self, root: &mut RenderRoot) -> Outcome {
        let mut outcome = Outcome::default();
        let mut title = false;
        while let Ok(picked) = self.picked_rx.try_recv() {
            outcome.merge(self.on_picked(root, picked));
        }
        self.refresh_covers(root);
        let requests = self.embeds.as_ref().map(embeds::Embeds::take_requests).unwrap_or_default();
        for request in requests {
            title |= self.on_editor_request(root, request);
        }
        if self.embeds.as_ref().is_some_and(embeds::Embeds::take_changed)
            && let Some(ids) = &self.note_ids
        {
            ids.body.edit(root, |mut body| crate::ui::editor::TextEditor::refresh_embeds(&mut body));
        }
        self.tree.poll(root);
        self.on_panel_results(root);
        self.on_search_results(root);
        self.on_home_resolved(root);
        self.on_link_titles(root);
        self.on_graph_results(root);
        title |= self.on_opened(root);
        let dictating = self.spoken.active();
        self.on_dictation(root);
        title |= dictating != self.spoken.active();
        self.on_update(root);
        self.poll_catalog(root);
        self.poll_github(root);
        self.poll_git(root);
        self.on_retention_done(root);
        self.undo_failed_renames(root);
        self.poll_find(root);
        self.poll_reader(root);
        self.poll_cloud(root);
        let mut links_changed = false;
        let mut history_changed = false;
        let mut profile_changed = false;
        let mut plugins_changed = false;
        let mut settings_file_changed = false;
        let mut decor_changed = false;
        let mut created_notes: Vec<String> = Vec::new();
        let mut deleted_notes: Vec<String> = Vec::new();
        let mut renamed_notes: Vec<(String, String)> = Vec::new();
        let mut changed = Vec::new();
        let mut edited: Vec<PathBuf> = Vec::new();
        let mut conflict_candidates: Vec<PathBuf> = Vec::new();
        let mut rescan = false;
        let mut navigations = Vec::new();
        let mut mcp_confirmations = Vec::new();
        let mut mcp_journal_changed = false;
        for event in self.workspace.drain_events() {
            match event {
                CoreEvent::Navigate(navigation) => navigations.push(navigation),
                CoreEvent::McpConfirmation(request) => mcp_confirmations.push(request),
                CoreEvent::McpJournalChanged => mcp_journal_changed = true,
                CoreEvent::SyncChanged => {
                    self.refresh_section(root, crate::ui::settings::schema::Section::Sync);
                    crate::system::show_sync(&self.workspace.core.sync);
                }
                CoreEvent::Settle(done) => {
                    if let Some(note) = &mut self.note {
                        note.flush(&self.workspace.core, &self.text);
                    }
                    self.flush_away();
                    let _ = done.send(());
                }
                CoreEvent::WorkspaceRescanned => rescan = true,
                CoreEvent::WorkspaceChanged(paths) => {
                    for path in paths {
                        let path = PathBuf::from(path);
                        let scoped = self.workspace.root.folder().map(aquilum_core::search::paths::canonical_path).is_none_or(|scope| path.starts_with(scope));
                        if scoped && aquilum_core::files::watcher::is_plugin_pack(&path) {
                            plugins_changed = true;
                        } else if scoped && crate::plugin_settings::is_path(&path) {
                            settings_file_changed = true;
                        } else if scoped && crate::ui::file_tree::is_decor_path(&path) {
                            decor_changed = true;
                        } else if scoped
                            && (crate::vault_profile::VaultProfile::is_path(&path)
                                || crate::plugin_lock::PluginLock::is_path(&path)
                                || crate::vault_theme::VaultTheme::is_path(&path)
                                || crate::vault_theme::is_snippet_path(&path))
                        {
                            profile_changed = true;
                        } else {
                            // Structural watcher events for markdown notes are
                            // creates or deletes; content edits arrive as
                            // ContentChanged instead (W7.59).
                            if scoped && aquilum_core::search::paths::is_markdown(&path) {
                                if path.exists() {
                                    created_notes.push(path.display().to_string());
                                    if path
                                        .file_name()
                                        .and_then(|name| name.to_str())
                                        .and_then(aquilum_core::files::names::syncthing_conflict)
                                        .is_some()
                                    {
                                        conflict_candidates.push(path.clone());
                                    }
                                } else {
                                    deleted_notes.push(path.display().to_string());
                                    self.seen_syncthing_conflicts.remove(&path);
                                }
                            }
                            changed.push(path);
                        }
                    }
                }
                CoreEvent::ContentChanged(paths) => edited.extend(paths.into_iter().map(PathBuf::from)),
                CoreEvent::LinksChanged => links_changed = true,
                CoreEvent::NoteHistoryChanged(changed) => {
                    history_changed |= self.tabs.active().path() == Some(Path::new(&changed.path));
                }
                CoreEvent::NotesRelocated(relocation) => {
                    for moved in &relocation.moves {
                        renamed_notes.push((moved.from.clone(), moved.to.clone()));
                        self.follow_move(root, Path::new(&moved.from), Path::new(&moved.to));
                        changed.push(PathBuf::from(&moved.from));
                        changed.push(PathBuf::from(&moved.to));
                    }
                    deleted_notes.extend(relocation.removed.iter().cloned());
                    let removed: Vec<PathBuf> = relocation.removed.iter().map(PathBuf::from).collect();
                    title |= self.close_missing_tabs(root, &removed);
                    changed.extend(removed);
                }
            }
        }
        for request in mcp_confirmations {
            if !self.mcp_confirmations.iter().any(|pending| pending.id == request.id) {
                self.mcp_confirmations.push_back(request);
            }
        }
        if mcp_journal_changed {
            self.refresh_section(root, crate::ui::settings::schema::Section::Mcp);
        }
        self.present_mcp_confirmation(root);
        self.present_vault_trust(root);
        if settings_file_changed {
            self.reload_plugin_settings_if_changed(root);
        }
        if plugins_changed {
            self.schedule_plugin_reload();
        }
        if profile_changed {
            self.reload_vault_profile(root);
        }
        if rescan || !changed.is_empty() || !edited.is_empty() {
            let touched: Vec<PathBuf> = changed.iter().chain(&edited).cloned().collect();
            if let Some(embeds) = &self.embeds {
                embeds.forget_paths(&touched);
            }
            if let Some(note) = self.note.as_mut().filter(|n| rescan || touched.iter().any(|p| n.is(p)))
                && let Some(text) = note.reload()
            {
                self.set_text(root, text);
            }
            self.reload_away(&touched, rescan);
            self.reload_held(&touched, rescan);
        }
        if rescan {
            self.tree.reload(root);
            let vault: Vec<PathBuf> = self.tree.root().map(Path::to_path_buf).into_iter().collect();
            title |= self.close_missing_tabs(root, &vault);
        } else if !changed.is_empty() {
            self.tree.paths_changed(root, &changed);
            title |= self.close_missing_tabs(root, &changed);
        }
        if decor_changed {
            self.tree.reload_decor(root);
        }
        for navigation in navigations {
            title |= match navigation {
                Navigation::Note { path, disposition } => {
                    let path = PathBuf::from(path);
                    let scope = self.workspace.root.folder().map(aquilum_core::search::paths::canonical_path);
                    if scope.as_ref().is_some_and(|scope| !path.starts_with(scope)) {
                        continue;
                    }
                    self.open_in(root, path, matches!(disposition, Disposition::NewTab))
                }
                Navigation::Workspace { path } => self.switch_workspace(root, PathBuf::from(path)).title,
            };
        }
        if links_changed {
            if let Some(embeds) = &self.embeds {
                embeds.forget_queries();
            }
            self.refresh_home();
            self.graph_links_changed();
            self.search_index_changed();
            if self.panel_mode() != crate::links::Mode::History {
                self.request_panel(root);
            }
        }
        if history_changed {
            self.refresh_history(root);
        }
        if !renamed_notes.is_empty() {
            self.update_canvases_for_moves(root, &renamed_notes);
        }
        let open_plugin_file = self
            .active_preview_scene()
            .or_else(|| self.plugin_view_file.clone());
        let open_canvas = open_plugin_file.as_ref().is_some_and(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("canvas"))
        });
        let open_base_changed = open_plugin_file.as_ref().is_some_and(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("base"))
                && changed
                    .iter()
                    .chain(&edited)
                    .any(|touched| aquilum_core::search::paths::same_path(touched, path))
        });
        if (open_canvas && (rescan || !changed.is_empty() || !edited.is_empty()))
            || open_base_changed
        {
            self.reload_plugin_view(root);
        }
        if self.plugin_tab_active() && (rescan || !changed.is_empty() || !edited.is_empty()) {
            self.refresh_plugin_tab(root);
        }
        for (from, to) in renamed_notes {
            self.emit_plugin_event_from(
                root,
                milly_api::EventKind::NoteRenamed,
                Some(to),
                Some(from),
            );
        }
        for path in created_notes {
            self.emit_plugin_event(root, milly_api::EventKind::NoteCreated, Some(path));
        }
        for path in deleted_notes {
            self.emit_plugin_event(root, milly_api::EventKind::NoteDeleted, Some(path));
        }
        self.flush_plugin_event_actions(root, None);
        self.refresh_event_views(root);
        if rescan {
            self.scan_syncthing_conflicts();
        } else if !conflict_candidates.is_empty() {
            self.notice_syncthing_conflict_paths(&conflict_candidates);
        }
        self.sync_notices(root);
        outcome.title |= title;
        outcome
    }

    /// Show the next dangerous MCP call for approval once the current popup
    /// allows it: either as a standalone danger confirmation or inside the
    /// already open Settings dialog.
    pub(in crate::app) fn present_mcp_confirmation(&mut self, root: &mut RenderRoot) {
        let Some(request) = self.mcp_confirmations.front().cloned() else { return };
        let settings_ready = matches!(&self.popup, Some(Popup::Settings { dialog, .. }) if dialog.confirm.is_none());
        let free = self.popup.is_none();
        if !settings_ready && !free {
            return;
        }
        self.mcp_confirmations.pop_front();
        if !request.changes.is_empty() {
            let (layer, ids, review) = crate::ui::dialog::mcp_diff_dialog(&request);
            if free {
                self.show_layer(
                    root,
                    layer,
                    masonry::kurbo::Point::ORIGIN,
                    move |_| Popup::Confirm(ids, super::confirm::Confirmed::McpConfirmation(review)),
                );
            } else {
                let layer_id = layer.id();
                root.add_layer(layer, masonry::kurbo::Point::ORIGIN);
                root.focus_on(Some(layer_id));
                if let Some(Popup::Settings { dialog, .. }) = &mut self.popup {
                    dialog.confirm = Some((
                        ids,
                        crate::ui::settings::schema::ConfirmKind::McpConfirmation(review),
                    ));
                }
            }
            return;
        }
        let title = t("settings.mcp.confirmTitle");
        let description = crate::ui::dialog::mcp_confirmation_description(&request);
        let cancel = t("common.cancel");
        let allow = t("settings.mcp.confirmAllow");
        if free {
            self.ask_danger(
                root,
                super::confirm::Confirmed::McpConfirmation(crate::ui::dialog::McpReview::binary(request.id)),
                &title,
                &description,
                &cancel,
                &allow,
            );
        } else {
            let confirm = super::confirm::add_confirm_dialog(root, &title, &description, &cancel, &allow);
            if let Some(Popup::Settings { dialog, .. }) = &mut self.popup {
                dialog.confirm = Some((
                    confirm,
                    crate::ui::settings::schema::ConfirmKind::McpConfirmation(
                        crate::ui::dialog::McpReview::binary(request.id),
                    ),
                ));
            }
        }
    }
}

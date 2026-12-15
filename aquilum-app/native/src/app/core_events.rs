use super::*;

impl App {
    pub fn on_core_events(&mut self, root: &mut RenderRoot) -> bool {
        let mut title = false;
        while let Ok(picked) = self.picked_rx.try_recv() {
            title |= self.on_picked(root, picked);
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
        let mut created_notes: Vec<String> = Vec::new();
        let mut deleted_notes: Vec<String> = Vec::new();
        let mut renamed_notes: Vec<(String, String)> = Vec::new();
        let mut changed = Vec::new();
        let mut edited: Vec<PathBuf> = Vec::new();
        let mut rescan = false;
        let mut navigations = Vec::new();
        for event in self.workspace.drain_events() {
            match event {
                CoreEvent::Navigate(navigation) => navigations.push(navigation),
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
                        } else if scoped
                            && (crate::vault_profile::VaultProfile::is_path(&path)
                                || crate::plugin_lock::PluginLock::is_path(&path)
                                || crate::vault_theme::VaultTheme::is_path(&path))
                        {
                            profile_changed = true;
                        } else {
                            // Structural watcher events for markdown notes are
                            // creates or deletes; content edits arrive as
                            // ContentChanged instead (W7.59).
                            if scoped && aquilum_core::search::paths::is_markdown(&path) {
                                if path.exists() {
                                    created_notes.push(path.display().to_string());
                                } else {
                                    deleted_notes.push(path.display().to_string());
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
        }
        if rescan {
            self.tree.reload(root);
            let vault: Vec<PathBuf> = self.tree.root().map(Path::to_path_buf).into_iter().collect();
            title |= self.close_missing_tabs(root, &vault);
        } else if !changed.is_empty() {
            self.tree.paths_changed(root, &changed);
            title |= self.close_missing_tabs(root, &changed);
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
        self.sync_notices(root);
        title
    }
}

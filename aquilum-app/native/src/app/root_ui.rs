use super::*;
use crate::interface::Side;

/// Which window's appearance the shared theme/font/language globals currently hold.
static APPEARANCE_OWNER: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn appearance_owner() -> u64 {
    APPEARANCE_OWNER.load(std::sync::atomic::Ordering::Relaxed)
}

impl App {
    /// Process-wide theme/font/language state is shared by all windows, so the
    /// window that painted last owns it. On focus, re-apply this window's
    /// appearance if another window took the globals over.
    pub fn activate_appearance(&mut self, root: &mut RenderRoot) {
        if appearance_owner() == self.appearance_owner {
            return;
        }
        self.restyle(root, true, None);
    }

    pub fn root_widget(&mut self, system_dark: bool) -> NewWidget<dyn Widget> {
        self.system_dark = system_dark;
        Slot::appear(Slot::new(self.build_ui()), ui::widgets::NORMAL).with_tag(ROOT_TAG).erased()
    }

    pub fn system_theme_changed(&mut self, root: &mut RenderRoot, dark: bool) {
        if self.system_dark == dark { return; }
        self.system_dark = dark;
        if self.vault_theme.is_some() {
            return;
        }
        let config = self.workspace.core.settings.get_config();
        let theme = self
            .vault_profile
            .appearance
            .theme
            .as_deref()
            .unwrap_or(&config.ui.theme);
        if !matches!(theme, "light" | "dark" | "night" | "paper" | "dusk") {
            self.restyle(root, false, None);
        }
    }

    pub(in crate::app) fn visible_panels(&self) -> (bool, bool) {
        let screen = self.interface.screen();
        if screen.compact {
            return (screen.drawer == Some(Side::Sidebar), screen.drawer == Some(Side::Panel));
        }
        let focus = self.interface.focus_mode();
        self.fitting(self.interface.sidebar_open() && !focus, self.interface.right_open() && !focus)
    }

    pub(in crate::app) fn replace_root(&mut self, root: &mut RenderRoot) {
        if self.settings_only {
            let widget = self.build_ui();
            root.set_default_properties(Arc::new(theme::default_properties()));
            root.edit_widget_with_tag(ROOT_TAG, |mut slot| Slot::set_child(&mut slot, widget));
            self.reload_settings(root);
            return;
        }
        let reading = self.reader.is_some();
        self.close_reader(root);
        self.stop_disabled_plugin_features(root);
        let feed_closed = !self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID) && self.tabs.has_feed() && self.tabs.close_feed();
        if feed_closed {
            self.feed_back = None;
        }
        self.plugin_tab_page = None;
        let plugin_tabs_closed = self.close_disabled_plugin_tabs();
        let spot = self.dictation_spot(root);
        let widget = self.build_ui();
        root.set_default_properties(Arc::new(theme::default_properties()));
        root.edit_widget_with_tag(ROOT_TAG, |mut slot| Slot::set_child(&mut slot, widget));
        self.place_dictation(root, spot);
        self.render_panel(root);
        self.update.bar = None;
        self.notices.invalidate();
        self.show_update_bar(root);
        if reading || feed_closed || plugin_tabs_closed {
            self.show_active(root);
        }
    }

    pub(in crate::app) fn restyle(&mut self, root: &mut RenderRoot, fonts: bool, primary: Option<&str>) {
        self.apply_appearance(primary);
        root.restyle(Arc::new(theme::default_properties()), fonts);
    }

    fn apply_appearance(&mut self, primary: Option<&str>) {
        APPEARANCE_OWNER.store(self.appearance_owner, std::sync::atomic::Ordering::Relaxed);
        let config = self.workspace.core.settings.get_config();
        self.density = crate::ui::theme::Density::from_setting(&config.ui.density);
        let profile = &self.vault_profile.appearance;
        let theme = profile.theme.as_deref().unwrap_or(&config.ui.theme);
        let accent = primary
            .or(profile.accent.as_deref())
            .unwrap_or(&config.ui.primary_color);
        let contrast = &config.ui.contrast;
        let night = crate::vault_theme::apply_theme(
            self.vault_theme.as_ref(),
            theme,
            self.system_dark,
            accent,
            contrast,
            &self.vault_snippets,
        );
        crate::render::night::apply(night, &config.ui.night);
        crate::ui::motion::apply(config.ui.animations, &config.ui.motion);
        crate::ui::editor::set_appearance_from_settings(&config.editor);
        crate::spellcheck::set_exceptions(config.editor.spellcheck_exceptions.iter().cloned());
        i18n::set_language(&config.ui.language);
        theme::set_ui_font(UiFont {
            family: config.ui.font.font_family.clone(),
            size: config.ui.font.font_size_base as f32,
            weight: config.ui.font.font_weight as f32,
        });
        theme::set_editor_font(theme::EditorFont {
            family: config.editor.font.font_family.clone(),
            size: config.editor.font.font_size_base as f32,
            weight: [400.0, 450.0, 500.0, 550.0, 600.0]
                .into_iter()
                .min_by(|a: &f32, b: &f32| (a - config.editor.font.font_weight as f32).abs().total_cmp(&(b - config.editor.font.font_weight as f32).abs()))
                .unwrap_or(400.0),
            line_height: config.editor.line_height,
            max_width_ch: config.editor.max_width_ch,
        });
        *self.appearance.borrow_mut() = Some((theme::current(), theme::is_dark()));
    }

    /// This window's resolved theme for scoped dispatch on the host.
    pub fn appearance_scope(&self) -> crate::ui::theme::ScopedTheme {
        self.appearance.borrow().clone()
    }

    fn build_ui(&mut self) -> NewWidget<dyn Widget> {
        self.apply_appearance(None);
        if self.settings_only {
            return NewWidget::new(masonry::widgets::SizedBox::empty())
                .with_class(ui::style::CANVAS)
                .erased();
        }
        let workspace_name = self
            .tree
            .root()
            .and_then(Path::file_name)
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        let tabs = self.tab_widgets();
        let tab_title = self.tabs.active().label();
        let note = self.note_widget();
        let graph = self.graph_widget();
        let feed = self.feed_widget();
        let plugin_tab = self.plugin_tab_widget();
        let preview = Some(self.preview_page_widget());
        let feed_enabled = self.plugin_enabled(crate::plugins::DAILY_PLUGIN_ID);
        let feed_active = self.feed_active();
        let dictation = self.dictation_controls(self.page() == ui::Page::Note);
        self.view_buttons.clear();
        self.ribbon_buttons.clear();
        let ribbon = self.ribbon_widget();
        let statusbar = self.slot_views(milly_api::Slot::Statusbar);
        let overlay = self.slot_views(milly_api::Slot::Overlay);
        let target = self.visible_panels();
        let from = self.shown.replace(target).unwrap_or(target);
        let parts = ui::RootParts {
            workspace_name: &workspace_name,
            note,
            sidebar_open: target.0,
            sidebar_from: from.0,
            sidebar_width: self.panel_width(Side::Sidebar),
            panel_width: self.panel_width(Side::Panel),
            focus_mode: self.interface.focus_mode(),
            home: self.home.is_some(),
            tabs,
            active_tab: self.tabs.active_index(),
            tab_title: &tab_title,
            page: self.page(),
            vault_error: self.vault_error.as_deref(),
            panel_open: target.1,
            panel_from: from.1,
            panel_mode: self.panel_mode(),
            panel_modes: self.panel_modes(),
            has_analysis: !self.panel_methods().is_empty(),
            graph,
            feed,
            plugin_tab,
            preview,
            feed_enabled,
            feed_active,
            dictation,
            ribbon,
            statusbar,
            overlay,
            screen: self.interface.screen(),
        };
        let (widget, chrome) = ui::root(self.tree.widget(), parts);
        self.chrome = Some(chrome);
        widget.erased()
    }

    /// Title-bar buttons for commands declared with `ribbon = true` (W7.59).
    /// Clicking a button runs the command directly.
    fn ribbon_widget(&mut self) -> masonry::core::NewWidget<dyn masonry::core::Widget> {
        use masonry::core::NewWidget;
        use masonry::properties::types::CrossAxisAlignment;
        use masonry::widgets::Flex;
        let commands: Vec<(String, String)> = self
            .plugin_host
            .commands()
            .list()
            .iter()
            .filter(|spec| spec.ribbon)
            .map(|spec| (spec.id.as_str().to_owned(), spec.title.clone()))
            .collect();
        if commands.is_empty() {
            return NewWidget::new(masonry::widgets::SizedBox::empty()).erased();
        }
        let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
        for (id, title) in commands {
            let button = NewWidget::new(crate::ui::widgets::TextButton::new(
                &title,
                crate::ui::widgets::Variant::Link,
            ));
            self.ribbon_buttons.push((button.id(), id));
            row = row.with_fixed(button);
        }
        NewWidget::new(row).erased()
    }

    /// A row of the views a plugin registered in `slot`, or an empty widget.
    fn slot_views(&mut self, slot: milly_api::Slot) -> masonry::core::NewWidget<dyn masonry::core::Widget> {
        let views: Vec<milly_api::View> = self
            .plugin_host
            .view_registry()
            .for_slot(slot)
            .cloned()
            .collect();
        if views.is_empty() {
            return masonry::core::NewWidget::new(masonry::widgets::SizedBox::empty()).erased();
        }
        let mut row = masonry::widgets::Flex::row()
            .cross_axis_alignment(masonry::properties::types::CrossAxisAlignment::Center);
        for view in &views {
            row = row.with_fixed(self.view_body_widget(view.id.as_str(), &view.body));
        }
        masonry::core::NewWidget::new(row).erased()
    }

    /// Build a native widget for one declarative view body and record button hits
    /// so the app can route a click as a `ViewEvent`.
    fn view_body_widget(&mut self, view_id: &str, body: &milly_api::ViewBody) -> masonry::core::NewWidget<dyn masonry::core::Widget> {
        use masonry::core::NewWidget;
        use masonry::properties::types::CrossAxisAlignment;
        use masonry::widgets::Flex;
        use milly_api::ViewBody;
        match body {
            ViewBody::Text(text) => NewWidget::new(
                crate::ui::widgets::Label::new(text, |t| t.text_secondary).scale(crate::ui::widgets::Scale::Small),
            )
            .erased(),
            ViewBody::Button { id, label } => {
                let button = NewWidget::new(crate::ui::widgets::TextButton::new(label, crate::ui::widgets::Variant::Link));
                self.view_buttons.push((button.id(), view_id.to_owned(), id.clone()));
                button.erased()
            }
            ViewBody::Row(items) => {
                let mut row = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
                for item in items {
                    row = row.with_fixed(self.view_body_widget(view_id, item));
                }
                NewWidget::new(row).erased()
            }
        }
    }
}

use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};

use super::{App, Outcome, Popup};
use crate::ui::dialog::DialogAnswer;
use crate::ui::menu::MenuChoice;
use crate::ui::settings::Pane;
use crate::ui::viewer::ViewerClosed;
use crate::ui::widgets::Pressed;

impl Popup {
    fn cancel(&self) -> (WidgetId, ErasedAction) {
        let dialog = |layer: WidgetId| (layer, Box::new(DialogAnswer::Cancel) as ErasedAction);
        let menu = |layer: WidgetId| (layer, Box::new(MenuChoice::Dismissed) as ErasedAction);
        match self {
            Popup::FileMenu { layer, .. } | Popup::Menu { layer, .. } | Popup::SortMenu { layer, .. } | Popup::TabsMenu { layer, .. } | Popup::WindowsMenu { layer, .. } => menu(*layer),
            Popup::Settings { menu: Some(open), .. } => menu(open.layer),
            Popup::Settings { dialog: settings, .. } => match &settings.confirm {
                Some((confirm, _)) => dialog(confirm.layer),
                None if settings.pane() == Pane::Detail => (settings.back, Box::new(Pressed)),
                None if settings.pane() == Pane::List && settings.searching() => (settings.search_clear.id(), Box::new(Pressed)),
                None => dialog(settings.layer),
            },
            Popup::Confirm(ids, _) => dialog(ids.layer),
            Popup::Info(ids, _) => dialog(ids.layer),
            Popup::WhatsNew(ids) => dialog(ids.layer),
            Popup::Extensions(ids) => dialog(ids.layer),
            Popup::Workspaces(state) => state.cancel(),
            Popup::OpenVault(state) => (state.layer, Box::new(DialogAnswer::Cancel)),
            Popup::Search(state) => dialog(state.layer),
            Popup::Files(state) => dialog(state.layer),
            Popup::Palette(state) => dialog(state.layer),
            Popup::Replace(state) => dialog(state.layer),
            Popup::Templates(state) => dialog(state.layer),
            Popup::Viewer { layer } => (*layer, Box::new(ViewerClosed)),
            Popup::PluginView { layer } => (*layer, Box::new(crate::ui::plugin_view::PluginViewAction::Closed)),
            Popup::HighlightPicker { layer, .. } => (*layer, Box::new(crate::ui::settings::controls::Picked::Closed(String::new()))),
            Popup::Caption(state) => state.cancel(),
        }
    }
}

impl App {
    pub(in crate::app) fn back(&mut self, root: &mut RenderRoot) -> Outcome {
        if let Some(Popup::HighlightPicker { layer, editor }) = self.popup.take_if(|popup| matches!(popup, Popup::HighlightPicker { .. })) {
            root.remove_layer(layer);
            if root.has_widget(editor) {
                root.edit_widget(editor, |mut w| crate::ui::editor::TextEditor::cancel_highlight_preview(&mut w.downcast()));
            }
            root.focus_on(Some(editor));
            return Outcome::default();
        }
        if self.editor_menu.is_some() {
            self.close_editor_menu(root);
            return Outcome::default();
        }
        if let Some((layer, action)) = self.popup.as_ref().map(Popup::cancel) {
            if action.downcast_ref::<MenuChoice>().is_some() {
                root.remove_layer(layer);
            }
            return self.on_action(root, layer, action);
        }
        if self.interface.screen().drawer.is_some() {
            self.set_drawer(root, None);
        } else if self.renaming_tab.is_some() {
            self.cancel_tab_rename(root);
        } else if self.find.is_some() {
            self.close_find(root);
        } else if self.tabs.active().book().is_some() || self.tabs.active().is_preview() {
            return self.close_active_tab(root);
        } else {
            let outcome = self.navigate(root, -1);
            if !outcome.title {
                crate::system::leave();
            }
            return outcome;
        }
        Outcome::default()
    }
}

use masonry::app::RenderRoot;
use masonry::core::{WidgetId, WidgetRef};

use super::{App, Popup};

/// Modal layers that keep keyboard focus inside their own controls. Menus,
/// color pickers and other transient popups are not trapped: they handle
/// their own arrow/Tab dismissal.
fn modal_layer(popup: &Popup) -> Option<WidgetId> {
    match popup {
        Popup::Settings { dialog, menu } => {
            if let Some((confirm, _)) = &dialog.confirm {
                Some(confirm.layer)
            } else if menu.is_some() {
                None
            } else {
                Some(dialog.layer)
            }
        }
        Popup::Confirm(ids, _) => Some(ids.layer),
        Popup::Info(ids, _) => Some(ids.layer),
        Popup::WhatsNew(ids) => Some(ids.layer),
        Popup::Extensions(ids) => Some(
            ids.confirm
                .as_ref()
                .map_or(ids.layer, |(confirm, _)| confirm.layer),
        ),
        Popup::Workspaces(state) => state.modal_layer(),
        Popup::OpenVault(state) => Some(state.layer),
        Popup::Caption(state) => Some(state.layer()),
        Popup::Search(state) => Some(state.layer),
        Popup::Files(state) => Some(state.layer),
        Popup::Palette(state) => Some(state.layer),
        Popup::Replace(state) => Some(state.layer),
        Popup::Templates(state) => Some(state.layer),
        Popup::Viewer { layer } | Popup::PluginView { layer } => Some(*layer),
        Popup::FileMenu { .. }
        | Popup::Menu { .. }
        | Popup::SortMenu { .. }
        | Popup::TabsMenu { .. }
        | Popup::WindowsMenu { .. }
        | Popup::HighlightPicker { .. } => None,
    }
}

fn collect_focusable(widget: WidgetRef<'_, dyn masonry::core::Widget>, out: &mut Vec<WidgetId>) {
    let ctx = widget.ctx();
    if ctx.is_stashed() {
        return;
    }
    if ctx.accepts_focus() && !ctx.is_disabled() {
        out.push(widget.id());
    }
    for child in widget.children() {
        collect_focusable(child, out);
    }
}

impl App {
    /// Keep Tab / Shift+Tab inside the topmost modal dialog instead of
    /// reaching controls in the window behind it. Returns `true` when the key
    /// was consumed.
    pub(crate) fn trap_modal_tab(&self, root: &mut RenderRoot, forward: bool) -> bool {
        let Some(popup) = self.popup.as_ref().and_then(modal_layer) else {
            return false;
        };
        let Some(layer) = root.get_widget(popup) else {
            return false;
        };
        let mut targets = Vec::new();
        for child in layer.children() {
            collect_focusable(child, &mut targets);
        }
        let current = root.focused_widget();
        if targets.is_empty() {
            if current != Some(popup) {
                root.focus_on(Some(popup));
            }
            return true;
        }
        let next = match current.and_then(|id| targets.iter().position(|target| *target == id)) {
            Some(index) if forward => (index + 1) % targets.len(),
            Some(index) => (index + targets.len() - 1) % targets.len(),
            None if forward => 0,
            None => targets.len() - 1,
        };
        root.focus_on(Some(targets[next]));
        true
    }
}

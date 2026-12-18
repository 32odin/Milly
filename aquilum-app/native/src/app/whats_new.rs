use masonry::app::RenderRoot;
use masonry::core::{ErasedAction, WidgetId};
use masonry::kurbo::Point;

use super::{App, Popup};
use crate::i18n::t;
use crate::ui::dialog::DialogAnswer;
use crate::ui::whats_new::{self, WhatsNewIds};

impl App {
    pub(in crate::app) fn open_whats_new(&mut self, root: &mut RenderRoot) {
        let (layer, ids) = whats_new::dialog(&whats_new::latest_title(), &whats_new::latest_markdown(), &t("whatsNew.done"));
        self.show_layer(root, layer, Point::ORIGIN, |_| Popup::WhatsNew(ids));
    }

    pub(in crate::app) fn on_whats_new(&mut self, root: &mut RenderRoot, dialog: WhatsNewIds, id: WidgetId, action: &ErasedAction) {
        let Some(answer) = dialog.answer(id, action) else {
            self.popup = Some(Popup::WhatsNew(dialog));
            return;
        };
        if answer == DialogAnswer::Cancel || answer == DialogAnswer::Confirm {
            crate::ui::dialog::close(root, dialog.layer);
        }
    }
}

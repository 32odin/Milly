use masonry::app::RenderRoot;

use super::App;
use crate::interface::{OnboardingStep, Side};
use crate::ui::widgets::Slot;

impl App {
    fn refresh_onboarding(&mut self, root: &mut RenderRoot) {
        let Some(empty_page) = self.chrome.as_ref().map(|chrome| chrome.empty_page) else { return };
        let progress = (!self.interface.onboarding_done()).then_some(self.interface.onboarding_steps());
        let (view, ids) = crate::ui::new_tab::new_tab_view(progress);
        empty_page.edit(root, |mut slot| Slot::set_child(&mut slot, view));
        if let Some(chrome) = &mut self.chrome {
            chrome.create_note = ids.create;
            chrome.open_file = ids.open;
            chrome.onboarding = ids.onboarding;
        }
    }

    pub(super) fn record_onboarding(&mut self, root: &mut RenderRoot, step: OnboardingStep) {
        if self.interface.mark_onboarding(step) {
            self.refresh_onboarding(root);
        }
    }

    pub(super) fn hide_onboarding(&mut self, root: &mut RenderRoot) {
        if self.interface.finish_onboarding() {
            self.refresh_onboarding(root);
        }
    }

    pub(super) fn open_onboarding_tags(&mut self, root: &mut RenderRoot) {
        if self.compact() {
            self.set_drawer(root, Some(Side::Panel));
        } else {
            self.interface.set_right_open(true);
            if !self.panel_visible() {
                self.interface.set_sidebar_open(false);
            }
        }
        self.interface.set_panel_mode("tags");
        self.record_onboarding(root, OnboardingStep::Tags);
        self.apply_panels(root, true);
        self.request_panel(root);
    }
}

use std::ops::Range;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use masonry::app::RenderRoot;
use masonry::core::WidgetId;

mod away;
mod controls;
#[cfg(test)]
pub(super) use controls::Control;
pub(super) mod text;

use super::{App, Popup};
use crate::dictation::{AudioDevices, Chosen, Level, Notice, Phase, Progress, Source};
use crate::ui::editor::TextEditor;
use crate::ui::handle::Handle;
use crate::ui::settings::schema::{DictationState, Section};
use crate::ui::dictation::Signal;
use aquilum_core::speech::Update;

/// Диктовка идёт в заметку `target` и останавливается только кнопкой «Стоп»:
/// с другой заметки на экране фразы дописываются в неё в фоне (`away`).
#[derive(Default)]
pub(super) struct Spoken {
    target: Option<PathBuf>,
    attached: Option<WidgetId>,
    pub(super) returning: Option<Range<usize>>,
    away: Option<away::Away>,
    phase: Phase,
    pub(super) error: Option<String>,
    drafts: [String; 2],
    levels: Vec<Level>,
    signal: Option<Handle<Signal>>,
    controls: Vec<(WidgetId, controls::Control)>,
    clock: (Duration, Option<Instant>),
    progress: Progress,
    pub(super) devices: AudioDevices,
}

impl Spoken {
    pub(super) fn track_download(&mut self, progress: Progress) {
        self.progress = progress;
    }

    pub(super) fn active(&self) -> bool {
        self.phase != Phase::Off
    }

    pub(super) fn paused(&self) -> bool {
        self.phase == Phase::Paused
    }

    fn time(&mut self, phase: Phase) {
        let (run, since) = &mut self.clock;
        match phase {
            Phase::Listening => {
                since.get_or_insert_with(Instant::now);
            }
            Phase::Loading | Phase::Paused => {
                if let Some(start) = since.take() {
                    *run += start.elapsed();
                }
            }
            Phase::Off => self.clock = Default::default(),
        }
    }

    #[cfg(test)]
    pub(super) fn control(&self, which: Control) -> Option<WidgetId> {
        self.controls.iter().find(|(_, control)| *control == which).map(|(id, _)| *id)
    }

    #[cfg(any(target_os = "android", test))]
    pub(super) fn target(&self) -> Option<PathBuf> {
        self.target.clone()
    }
}

impl App {
    /// Stop dictation and clear its UI when the Speech plugin is disabled.
    pub(in crate::app) fn disable_dictation(&mut self, root: &mut RenderRoot) {
        if !self.spoken.active() && self.spoken.target.is_none() && self.spoken.away.is_none() {
            return;
        }
        let shown = self.dictation_editor().is_some();
        if let Some(editor) = self.dictation_editor() {
            editor.edit(root, |mut widget| TextEditor::end_dictation(&mut widget));
        }
        self.dictation.close();
        self.spoken.phase = Phase::Off;
        self.spoken.error = None;
        self.spoken.levels.clear();
        self.spoken.time(Phase::Off);
        self.release_dictation();
        self.refresh_dictation_controls(root);
        self.show_dictation_error(root);
        if shown {
            self.adopt_body(root);
            if let Some(note) = &mut self.note {
                note.edit();
            }
        }
    }

    pub(crate) fn finish_dictation(&mut self, root: &mut RenderRoot) {
        if self.spoken.target.is_none() { return; }
        let shown = self.dictation_editor().is_some();
        self.dictation.close();
        self.on_dictation(root);
        if shown {
            self.adopt_body(root);
            if let Some(note) = &mut self.note { note.edit(); }
        }
        self.persist();
    }

    pub(super) fn toggle_dictation(&mut self, root: &mut RenderRoot, by: &str) {
        if !self.plugin_enabled("milly.speech") {
            return;
        }
        if self.spoken.phase != Phase::Off {
            report!("диктовка: «Стоп» — {by}");
            self.dictation.stop();
            return;
        }
        if !self.dictation.ready() {
            self.show_settings(root, Section::Dictation);
            return;
        }
        let Some(editor) = self.note_ids.as_ref().map(|ids| ids.body).filter(|_| self.note.is_some()) else { return };
        root.focus_on(Some(editor.id()));
        self.spoken.error = None;
        self.show_dictation_error(root);
        self.attach_dictation(root, editor);
        self.start_dictation(root);
    }

    pub(super) fn attach_dictation(&mut self, root: &mut RenderRoot, editor: Handle<TextEditor>) {
        self.spoken.drafts = Default::default();
        self.spoken.target = self.note.as_ref().map(|note| note.path.clone());
        let place = editor.get(root).map(|widget| widget.inner().input_place());
        self.place_dictation(root, place.map(|place| self.hidden + place.start..self.hidden + place.end));
    }

    pub(super) fn place_dictation(&mut self, root: &mut RenderRoot, place: Option<Range<usize>>) {
        let (Some(place), Some(editor)) = (place, self.note_ids.as_ref().map(|ids| ids.body)) else { return };
        self.spoken.attached = Some(editor.id());
        let place = place.start.saturating_sub(self.hidden)..place.end.saturating_sub(self.hidden);
        editor.edit(root, |mut widget| TextEditor::dictate_at(&mut widget, place));
    }

    pub(super) fn dictation_spot(&self, root: &RenderRoot) -> Option<Range<usize>> {
        let place = self.dictation_editor().filter(|_| self.spoken.active())?.get(root)?.inner().dictation_place()?;
        Some(self.hidden + place.start..self.hidden + place.end)
    }

    fn start_dictation(&mut self, root: &mut RenderRoot) {
        if !self.plugin_enabled("milly.speech") {
            return;
        }
        let source = self.workspace.core.settings.get_config().dictation.source;
        let name = self.note.as_ref().and_then(|note| note.path.file_stem()?.to_str()).unwrap_or_default();
        let terms = self.spoken.away.as_ref().map_or_else(|| text::terms(name, &self.text), away::Away::terms);
        self.dictation.start(Source::chosen(&source), self.chosen_devices(), terms);
        self.on_dictation(root);
    }

    pub(in crate::app) fn resume_dictation(&mut self, root: &mut RenderRoot) {
        self.start_dictation(root);
    }

    pub(super) fn chosen_devices(&self) -> Chosen {
        let config = self.workspace.core.settings.get_config().dictation;
        Chosen { microphone: config.microphone, playback: config.playback }
    }

    pub(super) fn dictation_state(&self) -> DictationState {
        DictationState {
            english: crate::i18n::current_language().speech_english,
            installed: self.dictation.installed(),
            progress: self.dictation.progress(),
            disk: self.dictation.disk(),
            devices: self.dictation.audio_devices(),
        }
    }

    fn dictation_editor(&self) -> Option<Handle<TextEditor>> {
        let body = self.note_ids.as_ref()?.body;
        (Some(body.id()) == self.spoken.attached).then_some(body)
    }

    pub(super) fn on_dictation(&mut self, root: &mut RenderRoot) {
        let heard = self.dictation.take();
        let editor = self.dictation_editor();
        // ADR-0018: let plugins observe partial/final results. The host still
        // inserts the text below, so subscribers must not (that would duplicate).
        for (_, update) in &heard.updates {
            let (text, is_final) = match update {
                Update::Draft(text) => (text.clone(), false),
                Update::Final(text) => (text.clone(), true),
            };
            self.plugin_host.speech_queue().emit(&milly_api::SpeechEvent { text, is_final });
        }
        let finals = heard.updates.iter().any(|update| matches!(update, (_, Update::Final(_))));
        if finals && editor.is_none() && self.spoken.away.is_none() {
            self.reopen_dictation_note();
        }
        match (editor, &mut self.spoken.away) {
            (Some(editor), _) => {
                editor.edit(root, |mut widget| {
                    for (source, update) in heard.updates {
                        text::write(&mut widget, &mut self.spoken.drafts, source, update);
                    }
                });
            }
            (None, Some(away)) => away.hear(heard.updates),
            (None, None) => {}
        }
        if let Some(notice) = heard.notice {
            match notice {
                Notice::Show(text) => self.spoken.error = Some(text),
                Notice::Hide(text) => { self.spoken.error.take_if(|shown| *shown == text); }
            }
            self.show_dictation_error(root);
        }
        let failed = heard.error.is_some();
        if failed {
            self.spoken.error = heard.error;
        }
        let shape = |levels: &[Level]| levels.iter().map(|level| (level.source, level.lost, level.devices.clone())).collect::<Vec<_>>();
        let reshaped = shape(&heard.levels) != shape(&self.spoken.levels);
        self.spoken.levels = heard.levels;
        if heard.phase != self.spoken.phase || failed {
            self.spoken.phase = heard.phase;
            self.spoken.time(heard.phase);
            crate::system::keep_screen_on(heard.phase != Phase::Off);
            if heard.phase == Phase::Off {
                if let Some(editor) = editor { editor.edit(root, |mut widget| TextEditor::end_dictation(&mut widget)); }
                self.release_dictation();
            }
            self.refresh_dictation_controls(root);
            self.show_dictation_error(root);
        } else if reshaped {
            self.refresh_dictation_controls(root);
        } else if let Some(signal) = self.spoken.signal {
            let level = |source| self.spoken.levels.iter().find(|level| level.source == source).map_or(0, |level| level.value);
            let (voice, sound) = (level(Source::Microphone), level(Source::System));
            signal.edit(root, |mut widget| Signal::hear(&mut widget, voice, sound));
        }
        let (progress, devices) = (self.dictation.progress(), self.dictation.audio_devices());
        if matches!(progress, Progress::Running { .. }) != matches!(self.spoken.progress, Progress::Running { .. }) {
            self.refresh_dictation_controls(root);
        }
        if progress != self.spoken.progress || devices != self.spoken.devices {
            (self.spoken.progress, self.spoken.devices) = (progress, devices);
            self.refresh_section(root, Section::Dictation);
        }
    }
}

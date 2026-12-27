use std::cell::Cell;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, Widget, WidgetId};
use masonry::kurbo::Axis;
use masonry::layout::{Length, UnitPoint};
use masonry::properties::types::{CrossAxisAlignment, MainAxisAlignment};
use masonry::properties::{Gap, Padding};
use masonry::widgets::{ChildAlignment, Flex, SizedBox, ZStack};

use super::column::EditorColumn;
use super::counter::{Counter, counter_text};
use super::focus_nav::{self, FocusNav, FocusNavState, OutlineHeading};
use super::metadata::metadata_widget;
use super::title::TitleField;
use crate::i18n::t;
use crate::ui::editor::{FocusScope, Mode, TextEditor};
use crate::ui::handle::Handle;
use crate::ui::icons;
use crate::ui::keymap::Command;
use crate::ui::scroll::ScrollArea;
use crate::ui::style;
use crate::ui::theme;
use crate::ui::tokens::{number, size};
use crate::ui::widgets::{BAR_HEIGHT, Capsule, Caption, FloatingDock, IconButton, Rule, Slot};

pub struct NoteView<'a> {
    pub file_name: &'a str,
    pub title: &'a str,
    pub body: crop::Rope,
    pub metadata: Option<bool>,
    pub can_back: bool,
    pub can_forward: bool,
    pub focus_mode: bool,
    pub focus_nav: FocusNavState,
    pub headings: Vec<OutlineHeading>,
    pub compact: bool,
    pub wide: bool,
    pub source: bool,
    pub reading: bool,
    pub transferable: bool,
    pub progress: bool,
    pub words: Option<usize>,
    pub chars: usize,
    pub reading_minutes: Option<usize>,
    pub counter: bool,
    pub counter_lift: f64,
    pub inline_title: bool,
    pub hero: crate::ui::book::HeroView,
    pub resolver: Option<std::sync::Arc<dyn crate::ui::editor::resolve::Resolver>>,
    pub smart: crate::ui::editor::Smart,
    pub focus_scope: FocusScope,
    pub vim: Option<milly_editor::vim::VimConfig>,
    pub wake: std::sync::Arc<dyn Fn() + Send + Sync>,
}

pub struct NoteIds {
    pub back: WidgetId,
    pub forward: WidgetId,
    pub top: Handle<Slot>,
    pub bar: Bar,
    pub focus_hidden: Vec<Handle<Slot>>,
    pub search: WidgetId,
    pub conflict_slot: Handle<Slot>,
    pub error_slot: Handle<Slot>,
    pub title_box: Handle<TitleField>,
    #[cfg(test)]
    pub title_slot: Handle<Slot>,
    pub title: Handle<TextEditor>,
    pub metadata: Handle<Slot>,
    pub body: Handle<crate::ui::editor::TextEditor>,
    pub hero: (Handle<crate::ui::book::Hero>, crate::ui::book::HeroIds),
    pub hero_slot: Handle<Slot>,
    pub spacer: Handle<SizedBox>,
    pub wrapper: Handle<Flex>,
    pub column: Handle<EditorColumn>,
    pub scroll: Handle<ScrollArea<Flex>>,
    pub find: Handle<Slot>,
    pub counter: Option<Handle<Counter>>,
    pub capsule: NoteCapsule,
    pub focus_nav: FocusNav,
}

pub struct NoteCapsule {
    #[cfg(test)]
    pub bar: Handle<Capsule>,
    #[cfg(test)]
    pub desktop_bar: Handle<Capsule>,
    pub dock: Handle<FloatingDock>,
    pub shown: Handle<Slot>,
    pub toolbar: Handle<Slot>,
    pub actions: Handle<Slot>,
    pub live: WidgetId,
    pub source: WidgetId,
    pub reading: WidgetId,
    pub desktop_live: WidgetId,
    pub desktop_source: WidgetId,
    pub desktop_reading: WidgetId,
    pub desktop_focus: WidgetId,
    pub search: WidgetId,
    pub bold: WidgetId,
    pub italic: WidgetId,
    pub link: WidgetId,
    pub image: WidgetId,
    pub transfer: WidgetId,
    pub transfer_shown: Handle<Slot>,
    pub transferable: Cell<bool>,
    desktop: Cell<bool>,
    hidden: Cell<bool>,
}

impl NoteCapsule {
    pub fn set_mode(&self, root: &mut RenderRoot, mode: Mode) {
        for (id, active) in [
            (self.live, mode == Mode::Live),
            (self.source, mode == Mode::Source),
            (self.reading, mode == Mode::Reading),
            (self.desktop_live, mode == Mode::Live),
            (self.desktop_source, mode == Mode::Source),
            (self.desktop_reading, mode == Mode::Reading),
        ] {
            root.edit_widget(id, |mut widget| {
                if let Some(mut button) = widget.try_downcast::<IconButton>() {
                    IconButton::set_pressed(&mut button, active);
                }
            });
        }
        let show_actions = !self.desktop.get() && mode != Mode::Reading;
        self.actions.edit(root, |mut slot| Slot::set_shown(&mut slot, show_actions));
    }

    pub fn set_layout(&self, root: &mut RenderRoot, compact: bool, mode: Mode) {
        let desktop = !compact && !crate::ui::platform::Platform::CURRENT.is_mobile();
        self.desktop.set(desktop);
        let shown = !desktop && !self.hidden.get();
        self.shown.edit(root, |mut slot| Slot::set_shown(&mut slot, shown));
        self.toolbar.edit(root, |mut slot| Slot::set_shown(&mut slot, desktop));
        self.transfer_shown
            .edit(root, |mut slot| Slot::set_shown(&mut slot, !desktop && self.transferable.get()));
        self.set_mode(root, mode);
    }

    pub fn set_hidden(&self, root: &mut RenderRoot, hidden: bool) {
        self.hidden.set(hidden);
        let shown = !self.desktop.get() && !hidden;
        self.shown.edit(root, |mut slot| Slot::set_shown(&mut slot, shown));
    }

    pub fn set_focus(&self, root: &mut RenderRoot, focus: bool) {
        root.edit_widget(self.desktop_focus, |mut widget| {
            if let Some(mut button) = widget.try_downcast::<IconButton>() {
                IconButton::set_pressed(&mut button, focus);
            }
        });
    }

    pub fn set_lift(&self, root: &mut RenderRoot, lift: f64) {
        self.dock.edit(root, |mut dock| FloatingDock::set_lift(&mut dock, lift));
    }
}

fn mode_label(mode: Mode) -> String {
    t(match mode {
        Mode::Live => "editor.liveMode",
        Mode::Source => "editor.sourceMode",
        Mode::Reading => "editor.readingMode",
    })
}

fn mode_buttons(mode: Mode, small: bool) -> (NewWidget<Flex>, WidgetId, WidgetId, WidgetId) {
    let button = |icon, label: String, pressed: bool, keys: Option<Command>| {
        let mut button = IconButton::mode(icon, label, pressed);
        if let Some(command) = keys {
            button = button.keys(command);
        }
        let button = if small { button.small() } else { button };
        NewWidget::new(button)
    };
    let live = button(icons::SQUARE_PEN, t("editor.liveMode"), mode == Mode::Live, Some(Command::ToggleSource));
    let source = button(icons::CODE_XML, t("editor.sourceMode"), mode == Mode::Source, Some(Command::ToggleSource));
    let reading = button(icons::BOOK_OPEN, t("editor.readingMode"), mode == Mode::Reading, Some(Command::ToggleReading));
    let ids = (live.id(), source.id(), reading.id());
    let row = NewWidget::new(
        Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(live)
            .with_fixed(source)
            .with_fixed(reading),
    );
    (row, ids.0, ids.1, ids.2)
}

fn capsule_divider() -> NewWidget<SizedBox> {
    NewWidget::new(
        SizedBox::new(Rule::new(Axis::Vertical, || theme::current().capsule_divider))
            .height(Length::px(size::CAPSULE_DIVIDER_HEIGHT)),
    )
    .with_props(PropertySet::new().with(Padding {
        left: Length::px(size::SPACE_4),
        right: Length::px(size::SPACE_4),
        top: Length::ZERO,
        bottom: Length::ZERO,
    }))
}

fn note_capsule(
    mode: Mode,
    desktop: bool,
    focus: bool,
    transferable: bool,
) -> (NewWidget<Slot>, NewWidget<Slot>, NoteCapsule) {
    let (modes, live_id, source_id, reading_id) = mode_buttons(mode, false);
    let (desktop_modes, desktop_live_id, desktop_source_id, desktop_reading_id) = mode_buttons(mode, true);
    let transfer = NewWidget::new(IconButton::new(icons::FOLDER_INPUT, t("editor.addToVault")));
    let transfer_id = transfer.id();
    let transfer_slot = Slot::shown(transfer, !desktop && transferable);
    let transfer_shown = Handle::of(&transfer_slot);

    let search = NewWidget::new(IconButton::new(icons::SEARCH, t("editor.findInNote")).keys(Command::FindInNote));
    let search_id = search.id();
    let bold = NewWidget::new(IconButton::new(icons::BOLD, t("settings.shortcuts.bold")));
    let italic = NewWidget::new(IconButton::new(icons::ITALIC, t("settings.shortcuts.italic")));
    let link = NewWidget::new(IconButton::new(icons::BRACKETS, t("editor.insertLink")));
    let image = NewWidget::new(IconButton::new(icons::IMAGE, t("editor.uploadImage")));
    let (bold_id, italic_id, link_id, image_id) = (bold.id(), italic.id(), link.id(), image.id());
    let actions = Flex::row()
        .cross_axis_alignment(CrossAxisAlignment::Center)
        .with_fixed(capsule_divider())
        .with_fixed(bold)
        .with_fixed(italic)
        .with_fixed(link)
        .with_fixed(image);
    let actions = Slot::shown(NewWidget::new(actions), !desktop && mode != Mode::Reading);
    let actions_handle = Handle::of(&actions);

    let capsule = NewWidget::new(
        Capsule::new()
            .with(modes)
            .with(search)
            .with(transfer_slot)
            .with(actions),
    );
    #[cfg(test)]
    let bar = Handle::of(&capsule);
    let dock = FloatingDock::bottom_center(capsule);
    let dock_handle = Handle::of(&dock);
    let bottom = Slot::shown(dock, !desktop);
    let shown_handle = Handle::of(&bottom);

    let focus_button = NewWidget::new(
        IconButton::mode(icons::MAXIMIZE, t("editor.focusMode"), focus)
            .keys(Command::FocusMode)
            .small(),
    );
    let desktop_focus = focus_button.id();
    let desktop_capsule = NewWidget::new(
        Capsule::new()
            .flat()
            .with(desktop_modes)
            .with(capsule_divider())
            .with(focus_button),
    );
    #[cfg(test)]
    let desktop_bar = Handle::of(&desktop_capsule);
    let desktop_slot = Slot::shown(desktop_capsule, desktop);
    let toolbar_handle = Handle::of(&desktop_slot);

    let ids = NoteCapsule {
        #[cfg(test)]
        bar,
        #[cfg(test)]
        desktop_bar,
        dock: dock_handle,
        shown: shown_handle,
        toolbar: toolbar_handle,
        actions: actions_handle,
        live: live_id,
        source: source_id,
        reading: reading_id,
        desktop_live: desktop_live_id,
        desktop_source: desktop_source_id,
        desktop_reading: desktop_reading_id,
        desktop_focus,
        search: search_id,
        bold: bold_id,
        italic: italic_id,
        link: link_id,
        image: image_id,
        transfer: transfer_id,
        transfer_shown,
        transferable: Cell::new(transferable),
        desktop: Cell::new(desktop),
        hidden: Cell::new(false),
    };
    (bottom, desktop_slot, ids)
}

pub struct HeroParts {
    pub widget: NewWidget<dyn Widget>,
    pub hero: (Handle<crate::ui::book::Hero>, crate::ui::book::HeroIds),
    pub top: f64,
    pub inset: f64,
}

pub struct Bar {
    pub focus: Option<WidgetId>,
    pub focus_button: Option<Handle<IconButton>>,
    pub focus_shown: Option<Handle<Slot>>,
    pub name: Handle<Caption>,
    pub name_shown: Handle<Slot>,
    progress: Option<Handle<Caption>>,
    progress_shown: Option<Handle<Slot>>,
    save: Option<Handle<Caption>>,
    save_shown: Option<Handle<Slot>>,
    saving: Cell<bool>,
    save_hidden: Cell<bool>,
    mode: Option<Handle<Caption>>,
    mode_shown: Option<Handle<Slot>>,
    pub more: WidgetId,
}

impl Bar {
    pub fn set_focus(&self, root: &mut RenderRoot, focus: bool, compact: bool) {
        if let Some(button) = &self.focus_button {
            button.edit(root, |mut b| IconButton::set_pressed(&mut b, focus));
        }
        if let Some(shown) = &self.focus_shown {
            shown.edit(root, |mut v| Slot::set_shown(&mut v, !compact));
        }
        self.name_shown.edit(root, |mut v| Slot::set_shown(&mut v, !focus && !compact));
        if let Some(progress) = &self.progress_shown {
            progress.edit(root, |mut v| Slot::set_shown(&mut v, !focus && !compact));
        }
        self.save_hidden.set(focus || compact);
        if let Some(save) = &self.save_shown {
            save.edit(root, |mut v| Slot::set_shown(&mut v, !focus && !compact && self.saving.get()));
        }
        if let Some(mode) = &self.mode_shown {
            mode.edit(root, |mut v| Slot::set_shown(&mut v, compact && !focus));
        }
    }

    pub fn set_progress(&self, root: &mut RenderRoot, text: &str) {
        if let Some(progress) = &self.progress {
            progress.edit(root, |mut caption| Caption::set_text(&mut caption, text));
        }
    }

    pub fn set_mode(&self, root: &mut RenderRoot, mode: Mode) {
        if let Some(caption) = &self.mode {
            let text = mode_label(mode);
            caption.edit(root, |mut caption| Caption::set_text(&mut caption, &text));
        }
    }

    pub fn set_save(&self, root: &mut RenderRoot, saving: bool) {
        if self.saving.replace(saving) == saving {
            return;
        }
        if let Some(save) = &self.save_shown {
            let shown = saving && !self.save_hidden.get();
            save.edit(root, |mut v| Slot::set_shown(&mut v, shown));
        }
    }

    #[cfg(test)]
    pub fn progress_text(&self, root: &RenderRoot) -> Option<String> {
        Some(self.progress.as_ref()?.get(root)?.inner().text().to_owned())
    }

    #[cfg(test)]
    pub fn save_text(&self, root: &RenderRoot) -> Option<String> {
        if !self.save_shown.as_ref()?.get(root)?.inner().is_shown() {
            return None;
        }
        Some(self.save.as_ref()?.get(root)?.inner().text().to_owned())
    }

    #[cfg(test)]
    pub fn mode_text(&self, root: &RenderRoot) -> Option<String> {
        if !self.mode_shown.as_ref()?.get(root)?.inner().is_shown() {
            return None;
        }
        Some(self.mode.as_ref()?.get(root)?.inner().text().to_owned())
    }
}

fn caption_slot(text: Option<&str>, shown: bool) -> (Option<Handle<Caption>>, Option<NewWidget<Slot>>, Option<Handle<Slot>>) {
    let Some(text) = text else { return (None, None, None) };
    let caption = NewWidget::new(Caption::new(text));
    let handle = Handle::of(&caption);
    let slot = Slot::shown(caption, shown);
    let shown = Handle::of(&slot);
    (Some(handle), Some(slot), Some(shown))
}

#[allow(clippy::too_many_arguments)]
pub fn bar(left: Option<NewWidget<Slot>>, name: &str, search: Option<NewWidget<Slot>>, modes: Option<NewWidget<Slot>>, actions: &str, progress: Option<&str>, mode: Option<&str>, focus_mode: bool, compact: bool) -> (NewWidget<SizedBox>, Bar) {
    let focus = if modes.is_none() {
        let button = NewWidget::new(
            IconButton::mode(icons::MAXIMIZE, t("editor.focusMode"), focus_mode).keys(Command::FocusMode),
        );
        let id = button.id();
        let handle = Handle::of(&button);
        let slot = Slot::shown(button, !compact);
        let shown = Handle::of(&slot);
        Some((id, handle, shown, slot))
    } else {
        None
    };
    let (focus_id, focus_button, focus_shown, focus) = match focus {
        Some((id, button, shown, slot)) => (Some(id), Some(button), Some(shown), Some(slot)),
        None => (None, None, None, None),
    };
    let more_button = NewWidget::new(IconButton::new(icons::MORE_HORIZONTAL, actions.to_owned()));
    let more_id = more_button.id();
    let more = Slot::shown(more_button, !compact);
    let caption = NewWidget::new(Caption::new(name));
    let name = Handle::of(&caption);
    let caption = Slot::shown(caption, !focus_mode && !compact);
    let name_shown = Handle::of(&caption);
    let mut right = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center);
    if let Some(focus) = focus {
        right = right.with_fixed(focus);
    }
    let shown = !focus_mode && !compact;
    let (mode_handle, mode_slot, mode_shown) = caption_slot(mode, compact && !focus_mode);
    if let Some(slot) = mode_slot {
        right = right.with_fixed(slot);
    }
    let (save_handle, save_slot, save_shown) = caption_slot(Some(&t("editor.saving")), false);
    if let Some(slot) = save_slot {
        right = right.with_fixed(slot);
    }
    let (progress_handle, progress_slot, progress_shown) = caption_slot(progress, shown);
    if let Some(slot) = progress_slot {
        right = right.with_fixed(slot);
    }
    if let Some(search) = search {
        right = right.with_fixed(search);
    }
    if let Some(modes) = modes {
        right = right.with_fixed(modes);
    }
    let right = right.with_fixed(more);
    let right = NewWidget::new(right).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4))));
    let mut toolbar = Flex::row().main_axis_alignment(MainAxisAlignment::SpaceBetween).cross_axis_alignment(CrossAxisAlignment::Center);
    if let Some(left) = left {
        toolbar = toolbar.with_fixed(left);
    }
    let toolbar = toolbar.with(caption, 1.0).with_fixed(right);
    let toolbar = NewWidget::new(SizedBox::new(NewWidget::new(toolbar)).height(Length::px(BAR_HEIGHT)))
        .with_props(PropertySet::new().with(Padding::all(Length::px(size::SPACE_4))).with(Gap::new(Length::px(size::SPACE_8))))
        .with_class(style::EDITOR);
    (
        toolbar,
        Bar {
            focus: focus_id,
            focus_button,
            focus_shown,
            name,
            name_shown,
            progress: progress_handle,
            progress_shown,
            save: save_handle,
            save_shown,
            saving: Cell::new(false),
            save_hidden: Cell::new(focus_mode || compact),
            mode: mode_handle,
            mode_shown,
            more: more_id,
        },
    )
}

pub fn hero_parts(view: crate::ui::book::HeroView) -> HeroParts {
    let bare = view.cover.is_none() && view.book.is_none();
    let (hero, ids) = crate::ui::book::hero(view);
    let (top, inset) = if bare { (size::EDITOR_PADDING_Y, 0.0) } else { (size::SPACE_24, size::EDITOR_PADDING_X * 2.0) };
    HeroParts { hero: (Handle::of(&hero), ids), widget: hero.erased(), top, inset }
}

pub fn page(view: NoteView<'_>) -> (NewWidget<Flex>, NoteIds) {
    let mode = if view.source { Mode::Source } else if view.reading { Mode::Reading } else { Mode::Live };
    let map_text = if view.focus_nav.focus { view.body.to_string() } else { String::new() };
    let parts = hero_parts(view.hero);
    let editor_width = Arc::new(AtomicU64::new(0));
    let mobile = view.compact || crate::ui::platform::Platform::CURRENT.is_mobile();
    let desktop = !mobile;
    let (capsule, desktop_modes, capsule_ids) =
        note_capsule(mode, desktop, view.focus_mode, view.transferable);
    let back = NewWidget::new(IconButton::new(icons::ARROW_LEFT, t("editor.back")).keys(Command::Back)).disabled(!view.can_back);
    let forward = NewWidget::new(IconButton::new(icons::ARROW_RIGHT, t("editor.forward")).keys(Command::Forward)).disabled(!view.can_forward);
    let (back_id, forward_id) = (back.id(), forward.id());
    let search = NewWidget::new(IconButton::new(icons::SEARCH, t("editor.findInNote")).keys(Command::FindInNote));
    let search_id = search.id();
    let search = Slot::shown(search, !view.focus_mode && desktop);
    let left = Flex::row().cross_axis_alignment(CrossAxisAlignment::Center).with_fixed(back).with_fixed(forward);
    let left = Slot::shown(NewWidget::new(left).with_props(PropertySet::new().with(Gap::new(Length::px(size::SPACE_4)))), !view.focus_mode);
    let focus_hidden = vec![Handle::of(&left), Handle::of(&search)];
    let (toolbar, bar) = self::bar(Some(left), view.file_name, Some(search), Some(desktop_modes), &t("editor.noteActions"), view.progress.then_some("0%"), Some(&mode_label(mode)), view.focus_mode, mobile);
    let top_slot = Slot::shown(toolbar.erased(), true);
    let top_handle = Handle::of(&top_slot);

    let conflict_slot = Slot::fit(NewWidget::new(SizedBox::empty()).erased());
    let conflict_slot_handle = Handle::of(&conflict_slot);
    let error_slot = Slot::fit(NewWidget::new(SizedBox::empty()).erased());
    let error_slot_handle = Handle::of(&error_slot);

    let title_editor = TextEditor::single_line(view.title).wrapping().styled(style::editor_title);
    let title_editor = if view.reading { title_editor.readonly() } else { title_editor };
    let title_area = NewWidget::new(title_editor).with_class(style::EDITOR_TEXT);
    let title = Handle::of(&title_area);
    let title_field = TitleField::new(title_area, view.title.is_empty());
    let title_box = Handle::of(&title_field);
    let title_slot = Slot::shown(title_field, view.inline_title);
    #[cfg(test)]
    let title_slot_handle = Handle::of(&title_slot);

    let metadata = Slot::fit(metadata_widget(view.metadata));
    let metadata_handle = Handle::of(&metadata);

    let body_area = crate::ui::editor::TextEditor::windowed(view.body)
        .styled(if view.reading { style::reading_text } else { style::editor_text })
        .markdown()
        .report_edits()
        .past_end(size::EDITOR_PADDING_Y + size::EDITOR_SCROLL_PAST_END)
        .with_resolver(view.resolver.clone())
        .with_wake(std::sync::Arc::clone(&view.wake))
        .with_smart(view.smart)
        .with_focus_scope(view.focus_scope);
    let body_area = if let Some(vim) = view.vim { body_area.with_vim(vim) } else { body_area };
    let body_area = if view.source {
        body_area.source()
    } else if view.reading {
        body_area.readonly()
    } else {
        body_area
    };
    let body_area = NewWidget::new(body_area).with_class(style::EDITOR_TEXT);
    let body = Handle::of(&body_area);

    let content = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(conflict_slot)
        .with_fixed(error_slot)
        .with_fixed(title_slot)
        .with_fixed(metadata)
        .with(body_area, 1.0);
    let hero = parts.hero;
    let hero_slot = Slot::fit(parts.widget);
    let hero_slot_handle = Handle::of(&hero_slot);
    let spacer = NewWidget::new(SizedBox::empty().height(Length::px(parts.top)));
    let spacer_handle = Handle::of(&spacer);
    let column = EditorColumn::new_shared(NewWidget::new(content), parts.inset, view.wide, view.reading, Arc::clone(&editor_width));
    let column_handle = Handle::of(&column);
    let (pad_left, pad_right) = if view.compact {
        (size::SPACE_12, size::SPACE_4)
    } else {
        (size::EDITOR_PADDING_X, size::EDITOR_PADDING_X)
    };
    let wrapper = NewWidget::new(Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(spacer).with(column, 1.0))
        .with_props(PropertySet::new().with(Padding {
            left: Length::px(pad_left),
            right: Length::px(pad_right),
            top: Length::ZERO,
            bottom: Length::ZERO,
        }));
    let wrapper_handle = Handle::of(&wrapper);
    let scroller = Flex::column().cross_axis_alignment(CrossAxisAlignment::Stretch).with_fixed(hero_slot).with(wrapper, 1.0);
    let scroller = NewWidget::new(scroller);
    let scroll = NewWidget::new(
        ScrollArea::new(scroller)
            .fill(true)
            .announcing()
            .read_past(number::EDITOR_SCROLL_PAST_END_RATIO),
    );
    let scroll_handle = Handle::of(&scroll);
    let (focus_nav_layer, focus_nav) = focus_nav::FocusNavLayer::new(
        view.headings,
        map_text,
        Some(0),
        0.0,
        1.0,
        editor_width,
        view.focus_nav,
    );
    let focus_nav_slot = Slot::new(focus_nav_layer.erased());
    let mut stack = ZStack::new()
        .with(scroll, ChildAlignment::ParentAligned)
        .with(focus_nav_slot, ChildAlignment::ParentAligned)
        .with(capsule, UnitPoint::BOTTOM);
    let counter = match (view.counter, view.words) {
        (true, Some(words)) => {
            let text = counter_text(words, view.chars, view.reading_minutes);
            let widget = Counter::new_widget(&text, view.compact, view.counter_lift);
            let handle = Handle::of(&widget);
            stack = stack.with(widget, UnitPoint::BOTTOM_RIGHT);
            Some(handle)
        }
        _ => None,
    };
    let stack = NewWidget::new(stack);
    let find = Slot::fit(NewWidget::new(SizedBox::empty()).erased());
    let find_handle = Handle::of(&find);
    let page = Flex::column()
        .cross_axis_alignment(CrossAxisAlignment::Stretch)
        .with_fixed(top_slot)
        .with_fixed(find)
        .with(stack, 1.0);
    let page = NewWidget::new(page).with_class(style::EDITOR);
    let ids = NoteIds {
        back: back_id,
        forward: forward_id,
        top: top_handle,
        bar,
        focus_hidden,
        search: search_id,
        conflict_slot: conflict_slot_handle,
        error_slot: error_slot_handle,
        title_box,
        #[cfg(test)]
        title_slot: title_slot_handle,
        title,
        metadata: metadata_handle,
        body,
        hero,
        hero_slot: hero_slot_handle,
        spacer: spacer_handle,
        wrapper: wrapper_handle,
        column: column_handle,
        scroll: scroll_handle,
        find: find_handle,
        counter,
        capsule: capsule_ids,
        focus_nav,
    };
    (page, ids)
}

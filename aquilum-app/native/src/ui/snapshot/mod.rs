mod gallery;
mod rebuild;
mod rescale;
mod visual;

pub(crate) use visual::VisualRegression;

use std::path::Path;
use std::sync::Arc;

use masonry::app::{RenderRoot, RenderRootOptions, WindowSizePolicy};
use masonry::core::{NewWidget, Widget};
use masonry::dpi::PhysicalSize;

use super::file_tree::FileTree;
use super::titlebar::TabButton;
use super::{Chrome, RootParts, note, root, theme};
use crate::render::Renderer;

const W: u32 = 1000;
const H: u32 = 600;

fn parts(text: &str) -> RootParts<'_> {
    let tabs = vec![
        TabButton::new(uuid::Uuid::new_v4(), "Заметка", true, false, true, None).erased(),
        TabButton::new(uuid::Uuid::new_v4(), "Уход от Tauri", false, false, true, None).erased(),
    ];
    RootParts {
        workspace_name: "knowledge base",
        note: note::page(note::NoteView {
            file_name: "Заметка.md",
            title: "Заметка",
            body: crop::Rope::from(text),
            metadata: Some(false),
            can_back: true,
            can_forward: false,
            focus_mode: false,
            focus_nav: Default::default(),
            headings: Vec::new(),
            compact: false,
            wide: false,
            source: false,
            reading: false,
            transferable: false,
            progress: true,
            words: None,
            chars: 0,
            reading_minutes: None,
            counter: true,
            counter_lift: 0.0,
            inline_title: true,
            hero: crate::ui::book::HeroView { cover: None, position: 50.0, book: None, viewport: f64::from(H), compact: false },
            resolver: None,
            smart: Default::default(),
            focus_scope: crate::ui::editor::FocusScope::Off,
            vim: None,
            wake: std::sync::Arc::new(|| {}),
        })
        .0
        .erased(),
        sidebar_open: true,
        sidebar_from: true,
        sidebar_width: crate::ui::tokens::size::SIDEBAR_WIDTH + crate::ui::tokens::size::BORDER_1,
        panel_width: crate::ui::tokens::size::BACKLINKS_WIDTH,
        tabs,
        active_tab: 0,
        tab_title: "Заметка",
        graph: None,
        feed: None,
        plugin_tab: None,
        preview: None,
        feed_enabled: true,
        feed_active: false,
        dictation: masonry::core::NewWidget::new(masonry::widgets::SizedBox::empty()).erased(),
        page: crate::ui::Page::Note,
        vault_error: None,
        focus_mode: false,
        home: true,
        panel_open: true,
        panel_from: true,
        panel_mode: crate::links::Mode::Backlinks,
        panel_modes: crate::links::Mode::visible(&aquilum_core::settings::models::AppConfig::default()),
        has_analysis: true,
        ribbon: masonry::core::NewWidget::new(masonry::widgets::SizedBox::empty()).erased(),
        statusbar: masonry::core::NewWidget::new(masonry::widgets::SizedBox::empty()).erased(),
        overlay: masonry::core::NewWidget::new(masonry::widgets::SizedBox::empty()).erased(),
        screen: crate::interface::Screen::default(),
    }
}

fn options(size_scale: f64, scale_factor: f64) -> RenderRootOptions {
    RenderRootOptions {
        default_properties: Arc::new(theme::default_properties()),
        use_system_fonts: false,
        size_policy: WindowSizePolicy::User,
        size: PhysicalSize::new((f64::from(W) * size_scale) as u32, (f64::from(H) * size_scale) as u32),
        scale_factor,
        test_font: Some(theme::bundled_fonts()[0].data.clone()),
    }
}

fn open(widget: NewWidget<dyn Widget>, size_scale: f64, scale_factor: f64) -> RenderRoot {
    let mut root = RenderRoot::new(widget, |_| {}, options(size_scale, scale_factor));
    theme::register_fonts(&mut root);
    root
}

fn open_parts(vault: Option<&Path>, data: &Path, parts: RootParts<'_>) -> (RenderRoot, Chrome) {
    let mut tree = FileTree::new(crate::workspace::Root::vault_opt(vault.map(Path::to_path_buf)), data, std::sync::Arc::new(|| {}));
    let (widget, chrome) = root(tree.widget(), parts);
    (open(widget.erased(), 1.0, 1.0), chrome)
}

fn shell(vault: &Path, data: &Path) -> (RenderRoot, FileTree) {
    shell_with(vault, data, 1.0, 1.0)
}

fn shell_with(vault: &Path, data: &Path, size_scale: f64, scale_factor: f64) -> (RenderRoot, FileTree) {
    let mut tree = FileTree::new(crate::workspace::Root::vault_opt(Some(vault.to_path_buf())), data, std::sync::Arc::new(|| {}));
    let (widget, _) = root(tree.widget(), parts("# Заметка\n\nТекст заметки."));
    (open(widget.erased(), size_scale, scale_factor), tree)
}

fn capture(root: &mut RenderRoot) -> Vec<u8> {
    // Finish modal/menu intros so layer captures show the settled dialog.
    root.handle_window_event(masonry::core::WindowEvent::AnimFrame(std::time::Duration::from_secs(1)));
    let (layers, _) = root.redraw();
    let mut renderer = Renderer::new(0);
    let size = root.size();
    let scale = f64::from(size.width) / f64::from(W);
    renderer.render(&layers, size.width as u16, size.height as u16, scale, theme::background()).expect("render snapshot");
    renderer.png()
}

struct Clock;

impl Drop for Clock {
    fn drop(&mut self) {
        crate::render::live::freeze(None);
    }
}

/// Render the full design-system gallery and pass every PNG to `sink`.
pub(crate) fn render_gallery(sink: &dyn Fn(&str, &[u8])) {
    let _theme = theme::test_lock();
    crate::render::live::freeze(Some(0.0));
    let _clock = Clock;
    gallery::render(sink);
}

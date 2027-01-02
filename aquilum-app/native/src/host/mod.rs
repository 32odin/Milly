use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use masonry::app::{RenderRoot, RenderRootOptions, RenderRootSignal, WindowSizePolicy};
use masonry::core::keyboard::{Code, Key, KeyState, KeyboardEvent, Location, Modifiers, NamedKey};
use masonry::core::{
    Ime as MasonryIme, PointerButton, PointerButtonEvent, PointerEvent, PointerId, PointerInfo,
    PointerScrollEvent, PointerState, PointerType, PointerUpdate, ScrollDelta, TextEvent,
    WindowEvent as MasonryWindowEvent,
};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalPosition, LogicalSize, Position, Size};
use winit::event::{ElementState, Ime, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::run_on_demand::EventLoopExtRunOnDemand;
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{self as wk, ModifiersState, PhysicalKey};
use winit::cursor::CursorIcon;
use winit::window::{ResizeDirection, Window, WindowAttributes, WindowId};

use crate::Args;
use crate::a11y::{self, Accessibility};
use crate::app::{App, Outcome, WindowCommand};
use crate::window_state::WindowState;
use crate::workspace::Workspace;
use crate::metrics::Metrics;
use crate::render::Renderer;
use crate::ui;

mod create;
mod crash;
mod edges;
mod events;
mod frame;
mod ime;
mod keyboard;
mod launch;
mod manager;
#[cfg(target_os = "linux")]
mod linux;
mod pointer;
mod replay;
mod signals;
mod state;
mod theme;
mod touch;
mod window;
mod window_events;

pub(crate) use crash::report;
pub use launch::run;
use crash::install_crash_log;
#[cfg(target_os = "windows")]
pub(crate) use window::hwnd;
use window::{cloak, focus, present, set_background, window_icon};

pub(crate) const PRIMARY_MOUSE: PointerInfo = PointerInfo {
    pointer_id: Some(PointerId::PRIMARY),
    persistent_device_id: None,
    pointer_type: PointerType::Mouse,
};

pub(crate) const TOUCH: PointerInfo = PointerInfo {
    pointer_id: Some(PointerId::PRIMARY),
    persistent_device_id: None,
    pointer_type: PointerType::Touch,
};

const RESIZE_BORDER: f64 = 6.0;

struct Host {
    args: Args,
    wake: Arc<dyn Fn() + Send + Sync>,
    started: Instant,
    data_dir: std::path::PathBuf,
    core: Arc<aquilum_core::Core>,
    hub: Arc<crate::workspace::EventHub>,
    directory: Arc<crate::window_directory::WindowDirectory>,
    windows: std::collections::HashMap<WindowId, WindowHost>,
    pending: Option<WindowHost>,
    next_window: u32,
    settings_window: Option<WindowId>,
    finished: bool,
}

/// Everything that belongs to one OS window and one vault. `Host` owns a map of
/// these, one per OS window (ADR-0026: one window = one vault).
struct WindowHost {
    args: Args,
    wake: Arc<dyn Fn() + Send + Sync>,
    started: Instant,
    metrics: Metrics,
    app: App,
    window: Option<std::rc::Rc<dyn Window>>,
    output: Option<crate::output::Output>,
    root: Option<RenderRoot>,
    signals: Rc<RefCell<Vec<RenderRootSignal>>>,
    renderer: Renderer,
    modifiers: Modifiers,
    pointer: PointerState,
    moved: bool,
    ime_enabled: bool,
    ime_area: Option<(LogicalPosition<f64>, LogicalSize<f64>)>,
    last_anim: Option<Instant>,
    last_vblank: Option<Instant>,
    anim_pending: bool,
    redraw_pending: bool,
    full_next: bool,
    touchpad: Option<crate::touchpad::Touchpad>,
    vsync: crate::vsync::Vsync,
    accessibility: Option<Accessibility>,
    window_state: WindowState,
    #[cfg(not(feature = "installed"))]
    replay: Option<crate::replay::Replay>,
    #[cfg(feature = "memory-probe")]
    probe: Option<crate::memory_probe::Probe>,
    cursor: CursorIcon,
    resize_edge: Option<ResizeDirection>,
    background: Option<masonry::peniko::Color>,
    shown: bool,
    occluded: bool,
    minimized: bool,
    /// Closed after this event batch; the host removes it and keeps other windows.
    closing: bool,
    /// Another window to focus after this event batch.
    focus_target: Option<String>,
    /// The whole process must quit (menu Exit), not just this window.
    quit: bool,
    /// Open this folder as a new window after the event batch.
    spawn: Option<std::path::PathBuf>,
    #[cfg(target_os = "android")]
    viewing: bool,
    layers: Option<masonry::app::VisualLayerPlan>,
    live_at: Option<Instant>,
    drop_at: winit::dpi::LogicalPosition<f64>,
    click: Option<(PointerButton, Instant, winit::dpi::PhysicalPosition<f64>, u8)>,
    wheel: pointer::Wheel,
    touch: touch::Touch,
    ime_text: Option<winit::window::ImeSurroundingText>,
    system_theme: theme::SystemTheme,
}

impl WindowHost {
    /// Handle this window with its own theme/font/language globals in effect.
    fn scoped<R>(&mut self, body: impl FnOnce(&mut Self) -> R) -> R {
        match self.app.appearance_scope() {
            Some((theme, dark)) => ui::theme::with_scope(theme, dark, || body(self)),
            None => body(self),
        }
    }

    /// Blank window state around one `App`; `create_window` builds the OS window later.
    #[allow(clippy::too_many_arguments)]
    fn new(app: App, args: Args, wake: Arc<dyn Fn() + Send + Sync>, started: Instant, metrics: Metrics, window_state: WindowState, threads: u16) -> Self {
        WindowHost {
            args,
            wake: Arc::clone(&wake),
            started,
            metrics,
            app,
            vsync: crate::vsync::Vsync::new(Arc::clone(&wake)),
            system_theme: theme::SystemTheme::new(Arc::clone(&wake)),
            window: None,
            output: None,
            root: None,
            signals: Rc::default(),
            renderer: Renderer::new(threads),
            modifiers: Modifiers::empty(),
            pointer: PointerState::default(),
            moved: false,
            ime_enabled: false,
            ime_area: None,
            last_anim: None,
            last_vblank: None,
            anim_pending: false,
            redraw_pending: false,
            full_next: true,
            touchpad: None,
            accessibility: None,
            window_state,
            #[cfg(not(feature = "installed"))]
            replay: None,
            #[cfg(feature = "memory-probe")]
            probe: None,
            cursor: CursorIcon::Default,
            resize_edge: None,
            background: None,
            shown: false,
            occluded: false,
            minimized: false,
            closing: false,
            focus_target: None,
            quit: false,
            spawn: None,
            #[cfg(target_os = "android")]
            viewing: false,
            layers: None,
            live_at: None,
            drop_at: winit::dpi::LogicalPosition::new(0.0, 0.0),
            click: None,
            wheel: pointer::Wheel::Idle,
            touch: touch::Touch::default(),
            ime_text: None,
        }
    }
}

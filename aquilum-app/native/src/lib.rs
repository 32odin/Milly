macro_rules! report {
    ($($arg:tt)*) => {
        $crate::host::report(&format!($($arg)*))
    };
}

mod a11y;
#[cfg(target_os = "android")]
mod android;
mod args;
mod autostart;
mod app;
mod clipboard;
mod cover;
mod graph;
mod reader;
mod video;
mod dates;
mod dictation;
mod disk;
mod file_ops;
mod transfer;
mod fling;
mod frontmatter;
mod i18n;
mod images;
mod instance;
mod interface;
mod links;
mod history;
#[cfg(target_os = "macos")]
mod macos_open;
#[cfg(any(target_os = "android", test))]
mod ime_sync;
mod host;
mod metrics;
mod native_dialog;
#[cfg(feature = "memory-probe")]
mod memory_probe;

#[cfg(feature = "memory-probe")]
#[global_allocator]
static ALLOCATOR: memory_probe::Counting = memory_probe::Counting;
mod navigation;
mod note;
mod output;
mod plugin_catalog;
mod plugin_cache;
mod plugin_github;
mod plugin_lock;
#[cfg(test)]
mod plugin_package;
mod plugin_settings;
mod plugin_update;
mod paths;
mod patterns;
mod pdf;
mod placeholders;
mod plugins;
mod rank;
mod rope;
mod secrets;
mod text_measure;
#[cfg(any(test, feature = "memory-probe"))]
mod stats;
mod render;
#[cfg(not(feature = "installed"))]
mod replay;
mod session;
mod spellcheck;
#[cfg(test)]
mod spellcheck_tests;
mod state_file;
mod system;
mod tabs;
#[cfg(target_os = "windows")]
mod touchpad;
#[cfg(not(target_os = "windows"))]
mod touchpad {
    pub struct Touchpad;

    impl Touchpad {
        pub fn attach(_: &dyn winit::window::Window) -> Option<Self> {
            None
        }

        pub fn active(&self) -> bool {
            false
        }

        pub fn update(&self, _: std::time::Instant, _: f64) -> (f32, f32, f32) {
            (0.0, 0.0, 1.0)
        }
    }
}
#[cfg(test)]
mod test_dir;
mod vault_files;
mod vault_profile;
mod vault_theme;
mod vsync;
mod ui;
mod updater;
mod uri_scheme;
mod window_directory;
mod window_state;
mod workspace;
#[cfg(any(target_os = "android", test))]
mod external_api;

#[cfg(target_os = "android")]
pub use android::{documents::deliver as android_document, ime::action as android_ime_action, ime::image as android_ime_image, ime::open_document as android_open_document, ime::quick_note as android_quick_note, ime::received as android_ime_state, ime::share as android_share, ime::started as android_sharing, link as android_link, main as android_main, microphone::deliver as android_microphone};
#[cfg(target_os = "android")]
pub use external_api::call as external_api_call;
#[cfg(target_os = "android")]
pub use ime_sync::{ImeState, Message as ImeMessage};
#[cfg(target_os = "android")]
pub use winit::platform::android::activity::AndroidApp;
pub use args::Args;

fn start_workers() {
    let _ = rayon::ThreadPoolBuilder::new().num_threads(aquilum_core::threads::count(aquilum_core::threads::Work::Parallel)).build_global();
}

#[cfg(not(target_os = "android"))]
pub fn desktop_main() {
    #[cfg(target_os = "windows")]
    unsafe {
        #[link(name = "winmm")]
        unsafe extern "system" {
            fn timeBeginPeriod(uPeriod: u32) -> u32;
        }
        let _ = timeBeginPeriod(1);
    }
    let mcp_stdio = std::env::args().any(|argument| argument == "--mcp-stdio");
    let result = args::parse().and_then(|args| {
        if args.mcp_stdio {
            let data_dir = crate::paths::app_data_dir(args.profile.as_deref(), args.data_dir.as_deref())?;
            std::process::exit(aquilum_core::mcp::run_stdio_bridge_at(&data_dir));
        }
        start_workers();
        let event_loop = winit::event_loop::EventLoop::new().map_err(|e| {
            crate::i18n::t_with("error.eventLoopFailed", &[("message", &e.to_string())])
        })?;
        host::run(args, event_loop)
    });
    if let Err(err) = &result {
        report!("{err}");
        if mcp_stdio {
            eprintln!("{err}");
        } else {
            native_dialog::alert(err);
        }
    }
    spellcheck::release_backend();
    std::process::exit(i32::from(result.is_err()));
}

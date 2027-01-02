use super::*;

pub fn run(mut args: Args, mut event_loop: EventLoop) -> Result<(), String> {
    #[cfg(not(feature = "installed"))]
    if args.trace_frames.is_some() {
        aq_trace::start();
    }
    #[cfg(not(feature = "installed"))]
    let replay = args.replay.clone().map(|(kind, out)| crate::replay::Replay::new(kind, out));
    let executable = std::env::current_exe().ok();
    let portable = executable
        .as_deref()
        .and_then(aquilum_core::paths::portable_data_dir)
        .is_some();
    crate::paths::set_portable(portable);
    let data_dir = crate::paths::app_data_dir(args.profile.as_deref(), args.data_dir.as_deref())?;
    let proxy = event_loop.create_proxy();
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || proxy.wake_up());
    #[cfg(target_os = "macos")]
    crate::macos_open::install(Arc::clone(&wake));
    let shown = Arc::clone(&wake);
    let request = crate::instance::Request {
        vault: args.vault.clone(),
        open: args.open.clone(),
        capture: args.capture.clone(),
    };
    let _lock = match crate::instance::acquire(&data_dir, move || shown(), request) {
        crate::instance::Instance::First(lock) => lock,
        crate::instance::Instance::Running => return Ok(()),
        crate::instance::Instance::Failed(error) => return Err(error),
    };
    crate::autostart::repoint();
    crate::uri_scheme::register();
    #[cfg(target_os = "android")]
    crate::android::ime::set_wake(Arc::clone(&wake));
    let workspace = Workspace::open(&data_dir, args.vault.as_deref(), args.open.first().map(|path| path.as_path()), Arc::clone(&wake))?;
    if let Some(capture) = args.capture.take() {
        match workspace.root.folder() {
            Some(root) => match aquilum_core::capture::create(
                &workspace.core,
                root,
                &capture,
                aquilum_core::search::note_date::now(),
            ) {
                Ok(path) => {
                    args.vault = Some(root.to_path_buf());
                    args.open = vec![path];
                }
                Err(error) => report!("Захват не сохранён: {error}"),
            },
            None => report!("Захват не сохранён: нет открытого хранилища"),
        }
    }
    install_crash_log(workspace.data_dir.join(aquilum_core::log::FILE));
    let window_state = WindowState::load(&workspace.data_dir, args.size.is_none());
    let started = Instant::now();
    let threads = args.threads;
    let metrics = Metrics::new(threads, args.metrics.clone());
    // The host owns the shared core: closing one of several windows must not close it.
    let core = Arc::clone(&workspace.core);
    let hub = Arc::clone(&workspace.hub);
    let mut window_workspace = workspace;
    window_workspace.owns_core = false;
    let directory = crate::window_directory::shared();
    let mut app = App::new(window_workspace, args.text.clone(), crate::session::DEFAULT_WINDOW_ID);
    app.set_settings_delegate(true);
    app.attach_window_directory(Arc::clone(&directory));
    app.set_profile(args.profile.clone());
    let mut first = WindowHost::new(app, args.clone(), Arc::clone(&wake), started, metrics, window_state, threads);
    #[cfg(not(feature = "installed"))]
    {
        first.replay = replay;
    }
    #[cfg(feature = "memory-probe")]
    {
        first.probe = args.memory_probe.clone().map(|out| crate::memory_probe::Probe::new(out, args.probe_notes.clone()));
    }
    let host = Host {
        args,
        wake,
        started,
        data_dir,
        core,
        hub,
        directory,
        windows: std::collections::HashMap::new(),
        pending: Some(first),
        next_window: 2,
        settings_window: None,
        finished: false,
    };
    event_loop.run_app_on_demand(host).map_err(|e| {
        crate::i18n::t_with("error.eventLoopFailed", &[("message", &e.to_string())])
    })
}

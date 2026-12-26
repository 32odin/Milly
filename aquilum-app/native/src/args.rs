use std::path::PathBuf;

use winit::dpi::PhysicalSize;

#[cfg(not(feature = "installed"))]
use crate::replay;

#[derive(Clone)]
pub struct Args {
    pub vault: Option<PathBuf>,
    pub data_dir: Option<PathBuf>,
    pub profile: Option<String>,
    pub mcp_stdio: bool,
    pub size: Option<PhysicalSize<u32>>,
    pub text: String,
    pub threads: u16,
    pub metrics: Option<PathBuf>,
    #[cfg(not(feature = "installed"))]
    pub trace: bool,
    #[cfg(not(feature = "installed"))]
    pub paint_flashing: bool,
    pub restore: bool,
    pub keep_position: bool,
    pub focus: bool,
    #[cfg(not(feature = "installed"))]
    pub replay: Option<(replay::Kind, PathBuf)>,
    pub open: Vec<PathBuf>,
    pub capture: Option<aquilum_core::capture::Capture>,
    #[cfg(not(feature = "installed"))]
    pub trace_frames: Option<PathBuf>,
    #[cfg(feature = "memory-probe")]
    pub memory_probe: Option<PathBuf>,
    #[cfg(feature = "memory-probe")]
    pub probe_notes: Vec<PathBuf>,
}

pub fn defaults() -> Args {
    Args {
        vault: None,
        data_dir: None,
        profile: None,
        mcp_stdio: false,
        size: None,
        text: String::new(),
        threads: aquilum_core::threads::count(aquilum_core::threads::Work::Frame) as u16,
        metrics: None,
        #[cfg(not(feature = "installed"))]
        trace: false,
        #[cfg(not(feature = "installed"))]
        paint_flashing: false,
        focus: false,
        restore: true,
        keep_position: false,
        #[cfg(not(feature = "installed"))]
        replay: None,
        open: Vec::new(),
        capture: None,
        #[cfg(not(feature = "installed"))]
        trace_frames: None,
        #[cfg(feature = "memory-probe")]
        memory_probe: None,
        #[cfg(feature = "memory-probe")]
        probe_notes: Vec::new(),
    }
}

#[cfg(not(target_os = "android"))]
pub fn parse() -> Result<Args, String> {
    parse_from(std::env::args().skip(1))
}

#[cfg(not(target_os = "android"))]
pub fn parse_from<I: IntoIterator<Item = String>>(arguments: I) -> Result<Args, String> {
    let mut args = defaults();
    let mut it = arguments.into_iter();
    while let Some(flag) = it.next() {
        let mut value = || {
            it.next()
                .ok_or_else(|| crate::i18n::t_with("error.missingValue", &[("flag", &flag)]))
        };
        match flag.as_str() {
            "--vault" => args.vault = Some(value()?.into()),
            "--data-dir" => args.data_dir = Some(value()?.into()),
            "--profile" => {
                let profile = value()?;
                aquilum_core::paths::validate_profile(&profile).map_err(|reason| {
                    crate::i18n::t_with("error.invalidProfile", &[("reason", &reason)])
                })?;
                args.profile = Some(profile);
            }
            "--mcp-stdio" => args.mcp_stdio = true,
            "--size" => {
                let v = value()?;
                let (w, h) = v
                .split_once('x')
                .ok_or_else(|| crate::i18n::t("error.invalidSize"))?;
                let parse = |s: &str| s.parse::<u32>().map_err(|e| format!("--size: {e}"));
                args.size = Some(PhysicalSize::new(parse(w)?, parse(h)?));
            }
            "--file" => {
                let path = value()?;
                args.text = std::fs::read_to_string(&path).map_err(|e| format!("--file {path}: {e}"))?;
                args.restore = false;
            }
            "--threads" => args.threads = value()?.parse().map_err(|e| format!("--threads: {e}"))?,
            "--metrics" => args.metrics = Some(value()?.into()),
            #[cfg(not(feature = "installed"))]
            "--trace" => args.trace = true,
            #[cfg(not(feature = "installed"))]
            "--paint-flashing" => args.paint_flashing = true,
            "--focus" => args.focus = true,
            "--keep-position" => args.keep_position = true,
            #[cfg(not(feature = "installed"))]
            "--trace-frames" => args.trace_frames = Some(value()?.into()),
            #[cfg(feature = "memory-probe")]
            "--memory-probe" => args.memory_probe = Some(value()?.into()),
            #[cfg(feature = "memory-probe")]
            "--probe-note" => args.probe_notes.push(value()?.into()),
            "--open" => args.open.push(value()?.into()),
            #[cfg(not(feature = "installed"))]
            "--replay-scroll" => args.replay = Some((replay::Kind::Scroll, value()?.into())),
            #[cfg(not(feature = "installed"))]
            "--replay-fling" => args.replay = Some((replay::Kind::Fling, value()?.into())),
            #[cfg(not(feature = "installed"))]
            "--replay-graph" => args.replay = Some((replay::Kind::Graph, value()?.into())),
            #[cfg(not(feature = "installed"))]
            "--replay-focus" => args.replay = Some((replay::Kind::Focus, value()?.into())),
            other => match aquilum_core::capture::parse_uri(&other) {
                Ok(Some(capture)) => args.capture = Some(capture),
                Ok(None) => match note_argument(&other)? {
                    Some(path) => args.open.push(path),
                    None => {
                        return Err(crate::i18n::t_with(
                            "error.unknownArgument",
                            &[("argument", other)],
                        ));
                    }
                },
                Err(error) => return Err(error),
            },
        }
    }
    if args.data_dir.is_some() && args.profile.is_some() {
        return Err(crate::i18n::t("error.profileWithDataDir"));
    }
    Ok(args)
}

/// Turn a desktop file-open argument into a path. File managers may pass a
/// plain path or a `file://` URL (Linux `%U`, macOS open events).
#[cfg(not(target_os = "android"))]
fn note_argument(raw: &str) -> Result<Option<PathBuf>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    if let Some(path) = file_uri_path(trimmed, cfg!(windows)) {
        return Ok(Some(path));
    }
    if trimmed.get(..7).is_some_and(|prefix| prefix.eq_ignore_ascii_case("file://")) {
        return Err(format!("invalid file URI: {raw}"));
    }
    if trimmed.starts_with('-') || trimmed.contains("://") {
        return Ok(None);
    }
    Ok(Some(PathBuf::from(trimmed)))
}

#[cfg(not(target_os = "android"))]
fn file_uri_path(raw: &str, windows: bool) -> Option<PathBuf> {
    if !raw.get(..7).is_some_and(|prefix| prefix.eq_ignore_ascii_case("file://")) {
        return None;
    }
    let mut rest = &raw[7..];
    if let Some(after) = rest.strip_prefix("localhost") {
        rest = after;
    }
    let decoded = crate::paths::percent_decode(rest);
    if decoded.is_empty() {
        return None;
    }
    if windows {
        if let Some(path) = decoded.strip_prefix('/') {
            let bytes = path.as_bytes();
            if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
                return Some(PathBuf::from(path));
            }
        }
        if !decoded.starts_with('/') {
            return Some(PathBuf::from(format!("\\\\{}", decoded.replace('/', "\\"))));
        }
    }
    Some(PathBuf::from(decoded))
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;

    #[test]
    fn capture_uri_is_accepted_as_an_argument() {
        let args = parse_from([
            "--vault".to_owned(),
            "vault".to_owned(),
            "milly://capture?url=https%3A%2F%2Fexample.test&title=Post".to_owned(),
        ])
        .unwrap();
        let capture = args.capture.expect("capture argument");
        assert_eq!(capture.url.as_deref(), Some("https://example.test"));
        assert_eq!(capture.title.as_deref(), Some("Post"));

        let Err(error) = parse_from(["milly://other?x=1".to_owned()]) else {
            panic!("unsupported Milly URI must fail");
        };
        assert!(error.contains("unsupported Milly URI"), "{error}");
        let Err(error) = parse_from(["--unknown".to_owned()]) else {
            panic!("unknown argument must fail");
        };
        assert!(!error.is_empty());
    }

    #[test]
    fn file_arguments_and_file_uris_open_notes_from_the_desktop() {
        let args = parse_from([
            "C:\\notes\\Первая.md".to_owned(),
            "--open".to_owned(),
            "second.md".to_owned(),
        ])
        .unwrap();
        assert_eq!(
            args.open,
            [PathBuf::from("C:\\notes\\Первая.md"), PathBuf::from("second.md")]
        );

        let args = parse_from(["file:///home/user/%D0%97%D0%B0%D0%BC%D0%B5%D1%82%D0%BA%D0%B0.md".to_owned()]).unwrap();
        assert_eq!(args.open, [PathBuf::from("/home/user/Заметка.md")]);
        assert_eq!(
            file_uri_path("file:///C:/Users/Test/My%20Note.md", true),
            Some(PathBuf::from("C:/Users/Test/My Note.md"))
        );
        assert_eq!(
            file_uri_path("file://server/share/My%20Note.md", true),
            Some(PathBuf::from(r"\\server\share\My Note.md"))
        );
        assert_eq!(
            file_uri_path("file:///home/user/My%20Note.md", false),
            Some(PathBuf::from("/home/user/My Note.md"))
        );
        assert!(parse_from(["https://example.test/note.md".to_owned()]).is_err());
        assert!(parse_from(["file://".to_owned()]).is_err());
    }

    #[test]
    fn profile_argument_validates_names_and_conflicts_with_data_dir() {
        let args = parse_from(["--profile".to_owned(), "Работа 2".to_owned()]).unwrap();
        assert_eq!(args.profile.as_deref(), Some("Работа 2"));
        assert!(!args.mcp_stdio);

        let args = parse_from(["--profile".to_owned(), "beta".to_owned(), "--mcp-stdio".to_owned()]).unwrap();
        assert_eq!(args.profile.as_deref(), Some("beta"));
        assert!(args.mcp_stdio);

        for bad in ["../beta", "a/b", "CON", "beta.", " beta"] {
            let Err(error) = parse_from(["--profile".to_owned(), bad.to_owned()]) else {
                panic!("profile {bad:?} must fail");
            };
            assert!(error.contains("--profile"), "{error}");
        }
        let Err(error) = parse_from([
            "--data-dir".to_owned(),
            "data".to_owned(),
            "--profile".to_owned(),
            "beta".to_owned(),
        ]) else {
            panic!("--data-dir and --profile must conflict");
        };
        assert!(!error.is_empty());
    }
}

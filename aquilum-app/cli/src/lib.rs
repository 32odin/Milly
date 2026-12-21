//! Companion CLI for Milly. Basic operations run headless on the core, so
//! search, append, export and plugin inspection do not need a running window.

use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use aquilum_core::search::analyzer::frontmatter;
use aquilum_core::search::paths::canonical_workspace;
use aquilum_core::search::wiki::target::notes_titled;
use aquilum_core::{Core, CoreEvent, EventSink};
use serde_json::{Value, json};

const APP_ID: &str = "dev.milly.app";

const BUILTINS: [(&str, &str); 12] = [
    ("milly.core", "Core"),
    ("milly.daily-notes", "Daily notes"),
    ("milly.hello", "Hello"),
    ("milly.mermaid", "Mermaid"),
    ("milly.math", "Math"),
    ("milly.bases", "Bases"),
    ("milly.dataview", "Dataview"),
    ("milly.speech", "Speech"),
    ("milly.books", "Books"),
    ("milly.canvas", "Canvas"),
    ("milly.vim", "Vim mode"),
    ("milly.git", "Git"),
];

const DEFAULT_OFF: &[&str] = &["milly.speech", "milly.vim", "milly.git"];

#[derive(Default)]
struct Events;

impl EventSink for Events {
    fn emit(&self, event: CoreEvent) {
        if let CoreEvent::Settle(done) = event {
            let _ = done.send(());
        }
    }
}

struct Session {
    core: Arc<Core>,
    root: PathBuf,
    workspace: String,
}

impl Drop for Session {
    fn drop(&mut self) {
        self.core.shutdown();
    }
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX))
        .unwrap_or(0)
}

fn open_session(data_dir: Option<&Path>, vault: Option<&Path>) -> Result<Session, String> {
    let data = aquilum_core::paths::resolve_data_dir(
        APP_ID,
        data_dir,
        std::env::current_exe().ok().as_deref(),
    )
    .ok_or_else(|| "cannot resolve the Milly data directory; pass --data-dir".to_owned())?;
    fs::create_dir_all(&data).map_err(|error| format!("{}: {error}", data.display()))?;
    let events: Arc<dyn EventSink> = Arc::new(Events);
    let core = Core::open(&data, events);
    let root = match vault {
        Some(path) => {
            let text = path.to_string_lossy();
            canonical_workspace(&text).map_err(|error| error.to_string())?
        }
        None => {
            let known = core
                .ui_state
                .list_workspaces()
                .map_err(|error| format!("{error:?}"))?;
            let discovered = known
                .into_iter()
                .map(|workspace| PathBuf::from(workspace.path))
                .find(|path| path.is_dir())
                .ok_or_else(|| {
                    "no vault selected; pass --vault <path> or open one in Milly first".to_owned()
                })?;
            let text = discovered.to_string_lossy();
            canonical_workspace(&text).map_err(|error| error.to_string())?
        }
    };
    if !root.is_dir() {
        return Err(format!("vault is not a folder: {}", root.display()));
    }
    let workspace = root.to_string_lossy().into_owned();
    core.ui_state
        .resolve_workspace(&workspace, now_ms())
        .map_err(|error| format!("{error:?}"))?;
    Ok(Session {
        core,
        root,
        workspace,
    })
}

#[derive(Default)]
struct Global {
    data_dir: Option<PathBuf>,
    vault: Option<PathBuf>,
    app: Option<PathBuf>,
    json: bool,
}

fn peel_globals(args: &mut Vec<String>) -> Result<Global, String> {
    let mut global = Global::default();
    let mut rest = Vec::new();
    let tokens = std::mem::take(args);
    let mut iter = tokens.into_iter();
    while let Some(token) = iter.next() {
        let mut value = |flag: &str| {
            iter.next()
                .ok_or_else(|| format!("missing value for {flag}"))
        };
        match token.as_str() {
            "--data-dir" => global.data_dir = Some(value("--data-dir")?.into()),
            "--vault" => global.vault = Some(value("--vault")?.into()),
            "--app" => global.app = Some(value("--app")?.into()),
            "--json" => global.json = true,
            "--" => {
                rest.push(token);
                rest.extend(iter.by_ref());
                break;
            }
            _ => rest.push(token),
        }
    }
    *args = rest;
    Ok(global)
}

fn usage() -> String {
    [
        "milly-cli — companion CLI for Milly",
        "",
        "Usage: milly-cli [--data-dir <dir>] [--vault <dir>] [--json] <command> [options]",
        "",
        "Commands:",
        "  search <query...> [--folder <dir>] [--limit <n>]",
        "  append <note> [text...] --yes        (text also reads from stdin)",
        "  export <note> [--format html|docx] [--out <path>]",
        "  open <note> [--app <milly-binary>]",
        "  plugin list",
        "  semantic status",
        "  semantic model install <model.json> | semantic model remove",
        "  semantic index [--rebuild]",
        "  semantic remove",
        "  semantic search <query...> [--hybrid] [--limit <n>]",
        "",
        "Global options:",
        "  --data-dir <dir>   Milly data directory (default: platform app data)",
        "  --vault <dir>      vault root (default: MILLY_VAULT or last opened vault)",
        "  --app <path>       Milly app binary for `open` (default: MILLY_APP or sibling milly)",
        "  --json             print machine-readable JSON where supported",
        "",
        "Vault flag values can also come from MILLY_VAULT; use `--` before text that",
        "starts with a dash.",
    ]
    .join("\n")
}

/// Runs one CLI invocation against the given streams.
pub fn execute(
    args: Vec<String>,
    input: &mut dyn Read,
    output: &mut dyn Write,
) -> Result<(), String> {
    let mut args = args;
    let mut global = peel_globals(&mut args)?;
    if global.vault.is_none() {
        global.vault = std::env::var_os("MILLY_VAULT")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
    }
    if global.app.is_none() {
        global.app = std::env::var_os("MILLY_APP")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from);
    }
    let Some(command) = args.first().cloned() else {
        writeln!(output, "{}", usage()).map_err(|error| error.to_string())?;
        return Ok(());
    };
    let rest = &args[1..];
    match command.as_str() {
        "help" | "--help" | "-h" => {
            writeln!(output, "{}", usage()).map_err(|error| error.to_string())?;
            Ok(())
        }
        "search" => search(&global, rest, output),
        "append" => append(&global, rest, input, output),
        "export" => export(&global, rest, output),
        "open" => open(&global, rest, output),
        "plugin" => plugin(&global, rest, output),
        "semantic" => semantic(&global, rest, output),
        other => Err(format!("unknown command <{other}>; run `milly-cli help`")),
    }
}

fn search(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let mut query = Vec::new();
    let mut folder: Option<String> = None;
    let mut limit: Option<u64> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--folder" => {
                i += 1;
                folder = Some(
                    rest.get(i)
                        .ok_or_else(|| "missing value for --folder".to_owned())?
                        .clone(),
                );
            }
            "--limit" => {
                i += 1;
                let value = rest
                    .get(i)
                    .ok_or_else(|| "missing value for --limit".to_owned())?;
                limit = Some(
                    value
                        .parse::<u64>()
                        .map_err(|_| format!("invalid --limit value <{value}>"))?,
                );
            }
            "--" => {
                query.extend(rest[i + 1..].iter().cloned());
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown search option <{flag}>"));
            }
            value => query.push(value.to_owned()),
        }
        i += 1;
    }
    let query = query.join(" ");
    if query.trim().is_empty() {
        return Err("search needs a query".to_owned());
    }
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    session
        .core
        .search
        .prepare(&session.workspace)
        .map_err(|error| error.to_string())?;
    wait_indexed(&session.core, &session.workspace)?;
    let mut arguments = json!({ "workspace": session.workspace, "query": query });
    if let Some(folder) = folder {
        arguments["folder"] = json!(folder);
    }
    if let Some(limit) = limit {
        arguments["limit"] = json!(limit);
    }
    let value = aquilum_core::mcp::invoke(&session.core, "search_notes", &arguments)?;
    if global.json {
        write_json(output, &value)
    } else {
        render_search(&value, output)
    }
}

fn wait_indexed(core: &Core, workspace: &str) -> Result<(), String> {
    let deadline = Instant::now() + Duration::from_secs(60);
    loop {
        let status = core.search.status(Some(workspace));
        if !status.updating {
            if let Some(error) = status.error {
                return Err(format!("search index failed: {error}"));
            }
            return Ok(());
        }
        if Instant::now() >= deadline {
            return Err("search index is still building; try again later".to_owned());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn render_search(value: &Value, output: &mut dyn Write) -> Result<(), String> {
    let results = value
        .get("results")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or_default();
    if results.is_empty() {
        writeln!(output, "No notes found.").map_err(|error| error.to_string())?;
        return Ok(());
    }
    for result in results {
        let path = result.get("path").and_then(Value::as_str).unwrap_or("");
        let heading = result
            .get("heading")
            .and_then(Value::as_str)
            .filter(|heading| !heading.is_empty());
        match heading {
            Some(heading) => writeln!(output, "{path} — {heading}"),
            None => writeln!(output, "{path}"),
        }
        .map_err(|error| error.to_string())?;
        if let Some(snippet) = result
            .get("snippet")
            .and_then(Value::as_str)
            .filter(|snippet| !snippet.trim().is_empty())
        {
            for line in snippet.lines() {
                writeln!(output, "  {}", line.trim_end()).map_err(|error| error.to_string())?;
            }
        }
    }
    Ok(())
}

fn append(
    global: &Global,
    rest: &[String],
    input: &mut dyn Read,
    output: &mut dyn Write,
) -> Result<(), String> {
    let mut note: Option<String> = None;
    let mut text = Vec::new();
    let mut confirmed = false;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--yes" | "-y" => confirmed = true,
            "--" => {
                text.extend(rest[i + 1..].iter().cloned());
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown append option <{flag}>"));
            }
            value => match &note {
                None => note = Some(value.to_owned()),
                Some(_) => text.push(value.to_owned()),
            },
        }
        i += 1;
    }
    let note = note.ok_or_else(|| "append needs a note name or path".to_owned())?;
    if !confirmed {
        return Err(
            "append changes the note; re-run with --yes to confirm (or pipe text and pass --yes)"
                .to_owned(),
        );
    }
    let content = if text.is_empty() {
        let mut buffer = String::new();
        input
            .read_to_string(&mut buffer)
            .map_err(|error| error.to_string())?;
        buffer
    } else {
        text.join(" ")
    };
    if content.is_empty() {
        return Err("append needs text as arguments or on stdin".to_owned());
    }
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let value = aquilum_core::mcp::invoke_confirmed(
        &session.core,
        "update_note",
        &json!({
            "workspace": session.workspace,
            "note": note,
            "mode": "append",
            "content": content,
            "open": false,
        }),
    )?;
    if global.json {
        write_json(output, &value)
    } else {
        let path = value.get("path").and_then(Value::as_str).unwrap_or("");
        let changed = value
            .get("changed")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        writeln!(
            output,
            "{}",
            if changed {
                format!("appended to {path}")
            } else {
                format!("no change in {path}")
            }
        )
        .map_err(|error| error.to_string())
    }
}

fn export_colors() -> milly_export::Colors {
    milly_export::Colors {
        bg: "#ffffff".into(),
        fg: "#1f2328".into(),
        link: "#0969da".into(),
        border: "#d0d7de".into(),
        highlight_default: "#fff3a3".into(),
        highlight_red: "#ffb3b3".into(),
        highlight_orange: "#ffd1a3".into(),
        highlight_yellow: "#fff3a3".into(),
        highlight_blue: "#b3d9ff".into(),
        highlight_green: "#b3f0c2".into(),
        highlight_purple: "#e2c2ff".into(),
    }
}

enum ExportFormat {
    Html,
    Docx,
}

impl ExportFormat {
    fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Html => "html",
            ExportFormat::Docx => "docx",
        }
    }

    fn parse(value: &str) -> Result<Self, String> {
        match value.trim().to_ascii_lowercase().as_str() {
            "html" => Ok(ExportFormat::Html),
            "docx" => Ok(ExportFormat::Docx),
            other => Err(format!(
                "unsupported export format <{other}>; use html or docx"
            )),
        }
    }
}

fn export(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let mut note: Option<String> = None;
    let mut format: Option<ExportFormat> = None;
    let mut out: Option<PathBuf> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--format" | "-f" => {
                i += 1;
                let value = rest
                    .get(i)
                    .ok_or_else(|| "missing value for --format".to_owned())?;
                format = Some(ExportFormat::parse(value)?);
            }
            "--out" | "-o" => {
                i += 1;
                let value = rest
                    .get(i)
                    .ok_or_else(|| "missing value for --out".to_owned())?;
                out = Some(PathBuf::from(value));
            }
            "--" => {
                if let Some(value) = rest.get(i + 1) {
                    note = Some(value.clone());
                }
                if rest.len() > i + 2 {
                    return Err("export accepts only one note".to_owned());
                }
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown export option <{flag}>"));
            }
            value => {
                if note.replace(value.to_owned()).is_some() {
                    return Err("export accepts only one note".to_owned());
                }
            }
        }
        i += 1;
    }
    let note = note.ok_or_else(|| "export needs a note name or path".to_owned())?;
    let format = match format {
        Some(format) => format,
        None => match out
            .as_deref()
            .and_then(Path::extension)
            .and_then(|ext| ext.to_str())
        {
            Some(ext) if ext.eq_ignore_ascii_case("docx") => ExportFormat::Docx,
            _ => ExportFormat::Html,
        },
    };
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let config = session.core.settings.get_config();
    milly_i18n::set_language(&config.ui.language);
    let path = resolve_note(&session.root, &note)?;
    let written = export_note(&session.root, &path, &format, out)?;
    if global.json {
        write_json(
            output,
            &json!({
                "note": relative_slash(&session.root, &path),
                "path": written.to_string_lossy(),
                "format": format.extension(),
            }),
        )
    } else {
        writeln!(output, "wrote {}", written.display()).map_err(|error| error.to_string())
    }
}

fn export_note(
    root: &Path,
    note: &Path,
    format: &ExportFormat,
    out: Option<PathBuf>,
) -> Result<PathBuf, String> {
    let raw = fs::read_to_string(note).map_err(|error| format!("{}: {error}", note.display()))?;
    let body = frontmatter::body(&raw);
    let title = note
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
        .unwrap_or_default();
    let out = out.unwrap_or_else(|| note.with_extension(format.extension()));
    let caption = |number: usize, text: &str| {
        milly_i18n::t_with(
            "editor.figureCaption",
            &[("number", &number.to_string()), ("caption", text)],
        )
    };
    let reference =
        |number: usize| milly_i18n::t_with("editor.figureRef", &[("number", &number.to_string())]);
    let figures = milly_i18n::t("editor.figureList");
    let labels = milly_export::Labels {
        caption: &caption,
        reference: &reference,
        figures: &figures,
    };
    let bytes = match format {
        ExportFormat::Html => {
            milly_export::html(&title, body, &export_colors(), note, Some(root), &labels)?
        }
        ExportFormat::Docx => milly_export::docx(&title, body, note, Some(root), &labels)?,
    };
    if let Some(parent) = out.parent().filter(|parent| !parent.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|error| format!("{}: {error}", parent.display()))?;
    }
    fs::write(&out, bytes).map_err(|error| format!("{}: {error}", out.display()))?;
    Ok(out)
}

fn resolve_note(root: &Path, input: &str) -> Result<PathBuf, String> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err("empty note name".to_owned());
    }
    let direct = if Path::new(trimmed).is_absolute() {
        let path = aquilum_core::search::paths::with_markdown_extension(PathBuf::from(trimmed));
        if !path.starts_with(root) {
            return Err(format!("note is outside the vault: {trimmed}"));
        }
        path
    } else {
        let relative = aquilum_core::search::paths::relative_components(trimmed)
            .ok_or_else(|| format!("note must stay inside the vault: {trimmed}"))?;
        aquilum_core::search::paths::with_markdown_extension(root.join(relative))
    };
    if direct.is_file() {
        return Ok(direct);
    }
    let mut matches = notes_titled(root, trimmed);
    match matches.len() {
        0 => Err(format!("note not found: {trimmed}")),
        1 => Ok(matches.remove(0)),
        _ => Err(format!(
            "several notes share the title <{trimmed}>: {}",
            matches
                .iter()
                .map(|path| relative_slash(root, path))
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

fn relative_slash(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

fn locate_app(explicit: Option<&Path>, current_exe: Option<&Path>) -> Result<PathBuf, String> {
    if let Some(path) = explicit {
        return if path.is_file() {
            Ok(path.to_path_buf())
        } else {
            Err(format!("Milly app binary not found: {}", path.display()))
        };
    }
    if let Some(parent) = current_exe.and_then(Path::parent) {
        #[cfg(windows)]
        let names = ["milly.exe", "Milly.exe"];
        #[cfg(not(windows))]
        let names = ["milly", "Milly"];
        for name in names {
            let candidate = parent.join(name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    Err("Milly app binary not found; pass --app <path> or set MILLY_APP".to_owned())
}

fn open_command(app: &Path, vault: &Path, note: &Path, data_dir: Option<&Path>) -> Command {
    let mut command = Command::new(app);
    command
        .arg("--vault")
        .arg(vault)
        .arg("--open")
        .arg(note)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    if let Some(data_dir) = data_dir {
        command.arg("--data-dir").arg(data_dir);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0000_0008);
    }
    command
}

fn open(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let mut note: Option<String> = None;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--" => {
                if let Some(value) = rest.get(i + 1) {
                    note = Some(value.clone());
                }
                if rest.len() > i + 2 {
                    return Err("open accepts only one note".to_owned());
                }
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown open option <{flag}>"));
            }
            value => {
                if note.replace(value.to_owned()).is_some() {
                    return Err("open accepts only one note".to_owned());
                }
            }
        }
        i += 1;
    }
    let note = note.ok_or_else(|| "open needs a note name or path".to_owned())?;
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let path = resolve_note(&session.root, &note)?;
    let app = locate_app(
        global.app.as_deref(),
        std::env::current_exe().ok().as_deref(),
    )?;
    let mut command = open_command(&app, &session.root, &path, global.data_dir.as_deref());
    command
        .spawn()
        .map_err(|error| format!("could not start {}: {error}", app.display()))?;
    if global.json {
        write_json(
            output,
            &json!({
                "note": relative_slash(&session.root, &path),
                "app": app.to_string_lossy(),
            }),
        )
    } else {
        writeln!(
            output,
            "opening {} in Milly",
            relative_slash(&session.root, &path)
        )
        .map_err(|error| error.to_string())
    }
}

#[derive(Default)]
struct Profile {
    enabled: Vec<String>,
    disabled: Vec<String>,
    safe_mode: bool,
}

impl Profile {
    fn allows(&self, id: &str, builtin: bool) -> bool {
        if self.disabled.iter().any(|known| known == id) {
            return false;
        }
        let listed = self.enabled.iter().any(|known| known == id);
        let restricted = (self.safe_mode && !builtin) || !self.enabled.is_empty();
        if restricted {
            listed
        } else {
            !builtin || !DEFAULT_OFF.contains(&id)
        }
    }
}

fn read_profile(root: &Path) -> Result<Profile, String> {
    let path = root.join(".milly").join("vault.toml");
    if !path.exists() {
        return Ok(Profile::default());
    }
    let text = fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
    let value: toml::Table = text
        .parse()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let Some(plugins) = value.get("plugins").and_then(toml::Value::as_table) else {
        return Ok(Profile::default());
    };
    let strings = |key: &str| {
        plugins
            .get(key)
            .and_then(toml::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(toml::Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(Profile {
        enabled: strings("enabled"),
        disabled: strings("disabled"),
        safe_mode: plugins
            .get("safe_mode")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false),
    })
}

struct PluginInfo {
    id: String,
    name: String,
    version: String,
    source: &'static str,
    enabled: bool,
}

fn collect_plugins(root: &Path) -> Result<Vec<PluginInfo>, String> {
    let profile = read_profile(root)?;
    let mut plugins = Vec::new();
    for (id, name) in BUILTINS {
        plugins.push(PluginInfo {
            id: id.to_owned(),
            name: name.to_owned(),
            version: env!("CARGO_PKG_VERSION").to_owned(),
            source: "builtin",
            enabled: profile.allows(id, true),
        });
    }
    let folder = root.join(".milly").join("plugins");
    if let Ok(entries) = fs::read_dir(&folder) {
        for entry in entries.flatten() {
            if !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            let manifest = entry.path().join("manifest.toml");
            let Ok(text) = fs::read_to_string(&manifest) else {
                continue;
            };
            let Ok(value) = text.parse::<toml::Table>() else {
                continue;
            };
            let folder_name = entry.file_name().to_string_lossy().into_owned();
            let id = value
                .get("id")
                .and_then(toml::Value::as_str)
                .unwrap_or(&folder_name)
                .to_owned();
            let name = value
                .get("name")
                .and_then(toml::Value::as_str)
                .unwrap_or(&id)
                .to_owned();
            let version = value
                .get("version")
                .and_then(toml::Value::as_str)
                .unwrap_or("")
                .to_owned();
            let enabled = profile.allows(&id, false);
            plugins.push(PluginInfo {
                id,
                name,
                version,
                source: "vault",
                enabled,
            });
        }
    }
    plugins.sort_by(|left, right| left.id.cmp(&right.id));
    Ok(plugins)
}

fn plugin(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let action = rest.first().map(String::as_str).unwrap_or("list");
    match action {
        "list" => {}
        "help" | "--help" | "-h" => {
            writeln!(output, "{}", usage()).map_err(|error| error.to_string())?;
            return Ok(());
        }
        other => {
            return Err(format!(
                "unknown plugin action <{other}>; use `plugin list`"
            ));
        }
    }
    if rest.len() > 1 {
        return Err("plugin list takes no positional arguments".to_owned());
    }
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let plugins = collect_plugins(&session.root)?;
    if global.json {
        let items: Vec<Value> = plugins
            .iter()
            .map(|plugin| {
                json!({
                    "id": plugin.id,
                    "name": plugin.name,
                    "version": plugin.version,
                    "source": plugin.source,
                    "enabled": plugin.enabled,
                })
            })
            .collect();
        write_json(output, &Value::Array(items))
    } else {
        for plugin in &plugins {
            let state = if plugin.enabled { "on " } else { "off" };
            let version = if plugin.version.is_empty() {
                String::new()
            } else {
                format!(" {}", plugin.version)
            };
            writeln!(
                output,
                "{state}  {}  {}{version}  ({})",
                plugin.id, plugin.name, plugin.source
            )
            .map_err(|error| error.to_string())?;
        }
        Ok(())
    }
}

fn semantic(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let action = rest.first().map(String::as_str).ok_or_else(|| {
        "semantic needs an action: status, model, index, remove or search".to_owned()
    })?;
    let tail = &rest[1..];
    match action {
        "status" => semantic_status(global, tail, output),
        "model" => semantic_model(global, tail, output),
        "index" => semantic_index(global, tail, output),
        "remove" => {
            if !tail.is_empty() {
                return Err("semantic remove takes no arguments".into());
            }
            let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
            let removed = aquilum_core::semantic::remove_index(session.core.data_dir())?;
            if global.json {
                write_json(output, &json!({ "removed": removed }))
            } else {
                writeln!(
                    output,
                    "{}",
                    if removed {
                        "semantic index removed"
                    } else {
                        "no semantic index to remove"
                    }
                )
                .map_err(|error| error.to_string())
            }
        }
        "search" => semantic_search(global, tail, output),
        other => Err(format!(
            "unknown semantic action <{other}>; use status, model, index, remove or search"
        )),
    }
}

fn semantic_status(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    if !rest.is_empty() {
        return Err("semantic status takes no arguments".into());
    }
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let status = aquilum_core::semantic::status(session.core.data_dir());
    if global.json {
        let value = serde_json::to_value(&status).map_err(|error| error.to_string())?;
        return write_json(output, &value);
    }
    match &status.model {
        Some(model) => writeln!(
            output,
            "model: {} ({} dims, {} tokens, {} bytes)",
            model.name, model.dimensions, model.tokens, model.bytes
        ),
        None => writeln!(
            output,
            "model: not installed (put a model pack at {})",
            aquilum_core::semantic::model_path(session.core.data_dir()).display()
        ),
    }
    .map_err(|error| error.to_string())?;
    match &status.index {
        Some(index) => writeln!(
            output,
            "index: {} chunks from {} notes, file {} bytes, memory {} bytes",
            index.chunks, index.documents, index.file_bytes, index.memory_bytes
        ),
        None => writeln!(output, "index: not built (run `semantic index --rebuild`)"),
    }
    .map_err(|error| error.to_string())
}

fn semantic_model(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let action = rest
        .first()
        .map(String::as_str)
        .ok_or_else(|| "semantic model needs install <path> or remove".to_owned())?;
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    match action {
        "install" => {
            let source = rest
                .get(1)
                .ok_or_else(|| "semantic model install needs a JSON model path".to_owned())?;
            if rest.len() > 2 {
                return Err("semantic model install accepts one model path".into());
            }
            let info =
                aquilum_core::semantic::install_model(session.core.data_dir(), Path::new(source))?;
            if global.json {
                let value = serde_json::to_value(&info).map_err(|error| error.to_string())?;
                write_json(output, &value)
            } else {
                writeln!(
                    output,
                    "installed semantic model {} ({} dims, {} tokens, {} bytes)",
                    info.name, info.dimensions, info.tokens, info.bytes
                )
                .map_err(|error| error.to_string())
            }
        }
        "remove" => {
            if rest.len() > 1 {
                return Err("semantic model remove takes no arguments".into());
            }
            let removed = aquilum_core::semantic::remove_model(session.core.data_dir())?;
            if global.json {
                write_json(output, &json!({ "removed": removed }))
            } else {
                writeln!(
                    output,
                    "{}",
                    if removed {
                        "semantic model removed"
                    } else {
                        "no semantic model to remove"
                    }
                )
                .map_err(|error| error.to_string())
            }
        }
        other => Err(format!(
            "unknown semantic model action <{other}>; use install or remove"
        )),
    }
}

fn semantic_index(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let mut rebuild = false;
    for flag in rest {
        match flag.as_str() {
            "--rebuild" => rebuild = true,
            other => return Err(format!("unknown semantic index option <{other}>")),
        }
    }
    let _ = rebuild;
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let data_dir = session.core.data_dir();
    let Some(model) = aquilum_core::semantic::load_model(data_dir)? else {
        return Err(format!(
            "semantic model is not installed; put a JSON model pack at {} or run `semantic model install <file>`",
            aquilum_core::semantic::model_path(data_dir).display()
        ));
    };
    let stats = aquilum_core::semantic::rebuild_index(data_dir, &session.root, &model)?;
    if global.json {
        let value = serde_json::to_value(&stats).map_err(|error| error.to_string())?;
        write_json(output, &value)
    } else {
        writeln!(
            output,
            "indexed {} chunks from {} notes (file {} bytes, memory {} bytes)",
            stats.chunks, stats.documents, stats.file_bytes, stats.memory_bytes
        )
        .map_err(|error| error.to_string())
    }
}

fn semantic_search(global: &Global, rest: &[String], output: &mut dyn Write) -> Result<(), String> {
    let mut query = Vec::new();
    let mut hybrid = false;
    let mut limit = 10usize;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--hybrid" => hybrid = true,
            "--limit" => {
                i += 1;
                let value = rest
                    .get(i)
                    .ok_or_else(|| "missing value for --limit".to_owned())?;
                limit = value
                    .parse::<usize>()
                    .map_err(|_| format!("invalid --limit value <{value}>"))?
                    .clamp(1, 50);
            }
            "--" => {
                query.extend(rest[i + 1..].iter().cloned());
                break;
            }
            flag if flag.starts_with('-') => {
                return Err(format!("unknown semantic search option <{flag}>"));
            }
            value => query.push(value.to_owned()),
        }
        i += 1;
    }
    let query = query.join(" ");
    if query.trim().is_empty() {
        return Err("semantic search needs a query".into());
    }
    let session = open_session(global.data_dir.as_deref(), global.vault.as_deref())?;
    let hits = aquilum_core::semantic::search(session.core.data_dir(), &query, limit)?;
    if hybrid {
        session
            .core
            .search
            .prepare(&session.workspace)
            .map_err(|error| error.to_string())?;
        wait_indexed(&session.core, &session.workspace)?;
        let value = aquilum_core::mcp::invoke(
            &session.core,
            "search_notes",
            &json!({ "workspace": session.workspace, "query": query, "limit": limit }),
        )?;
        let lexical: Vec<aquilum_core::semantic::LexicalHit> = value
            .get("results")
            .and_then(Value::as_array)
            .map(|results| {
                results
                    .iter()
                    .filter_map(|result| {
                        Some(aquilum_core::semantic::LexicalHit {
                            path: result.get("path")?.as_str()?.to_owned(),
                            title: result
                                .get("title")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            snippet: result
                                .get("snippet")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let fused = aquilum_core::semantic::hybrid(&hits, &lexical, limit);
        if global.json {
            let value = serde_json::to_value(&fused).map_err(|error| error.to_string())?;
            return write_json(output, &value);
        }
        if fused.is_empty() {
            writeln!(output, "No semantic matches.").map_err(|error| error.to_string())?;
            return Ok(());
        }
        for hit in fused {
            let location = hit
                .line
                .map_or_else(|| hit.path.clone(), |line| format!("{}:{line}", hit.path));
            let sources = match (hit.semantic, hit.lexical) {
                (true, true) => "semantic+fts",
                (true, false) => "semantic",
                _ => "fts",
            };
            write_semantic_hit(
                output,
                &location,
                sources,
                hit.score,
                hit.heading.as_deref(),
                &hit.excerpt,
            )?;
        }
        return Ok(());
    }
    if global.json {
        let value = serde_json::to_value(&hits).map_err(|error| error.to_string())?;
        return write_json(output, &value);
    }
    if hits.is_empty() {
        writeln!(output, "No semantic matches.").map_err(|error| error.to_string())?;
        return Ok(());
    }
    for hit in hits {
        let location = format!("{}:{}", hit.path, hit.line);
        write_semantic_hit(
            output,
            &location,
            "semantic",
            f64::from(hit.score),
            hit.heading.as_deref(),
            &hit.excerpt,
        )?;
    }
    Ok(())
}

fn write_semantic_hit(
    output: &mut dyn Write,
    location: &str,
    source: &str,
    score: f64,
    heading: Option<&str>,
    excerpt: &str,
) -> Result<(), String> {
    writeln!(output, "{location} [{source} {score:.2}]").map_err(|error| error.to_string())?;
    if let Some(heading) = heading {
        writeln!(output, "  {heading}").map_err(|error| error.to_string())?;
    }
    if !excerpt.trim().is_empty() {
        writeln!(output, "  {}", excerpt.trim()).map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn write_json(output: &mut dyn Write, value: &Value) -> Result<(), String> {
    let text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    writeln!(output, "{text}").map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let vault = directory.path().join("vault");
        let data = directory.path().join("data");
        fs::create_dir_all(&vault).unwrap();
        fs::create_dir_all(&data).unwrap();
        (directory, vault, data)
    }

    fn run(args: &[&str], input: &str) -> Result<String, String> {
        let mut output = Vec::new();
        let mut stdin = Cursor::new(input.as_bytes().to_vec());
        execute(
            args.iter().map(|value| (*value).to_owned()).collect(),
            &mut stdin,
            &mut output,
        )?;
        Ok(String::from_utf8(output).unwrap())
    }

    #[test]
    fn globals_are_peeled_from_anywhere_and_double_dash_keeps_text() {
        let mut args = vec![
            "search".to_owned(),
            "--vault".to_owned(),
            "v".to_owned(),
            "needle".to_owned(),
            "--json".to_owned(),
        ];
        let global = peel_globals(&mut args).unwrap();
        assert_eq!(global.vault.as_deref(), Some(Path::new("v")));
        assert!(global.json);
        assert_eq!(args, ["search", "needle"]);

        let mut args = vec![
            "append".to_owned(),
            "n".to_owned(),
            "--".to_owned(),
            "--json".to_owned(),
            "--yes".to_owned(),
        ];
        let global = peel_globals(&mut args).unwrap();
        assert!(!global.json);
        assert_eq!(args, ["append", "n", "--", "--json", "--yes"]);
    }

    #[test]
    fn search_returns_paths_and_snippets_or_json() {
        let (_dir, vault, data) = fixture();
        fs::write(vault.join("Alpha.md"), "# Alpha\n\nneedle in the body\n").unwrap();
        fs::write(vault.join("Beta.md"), "other text\n").unwrap();
        let root = vault.to_string_lossy().into_owned();
        let store = data.to_string_lossy().into_owned();
        let text = run(
            &["--vault", &root, "--data-dir", &store, "search", "needle"],
            "",
        )
        .unwrap();
        assert!(text.contains("Alpha.md"), "{text}");
        assert!(text.contains("needle in the body"), "{text}");

        let json = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "search",
                "needle",
                "--json",
            ],
            "",
        )
        .unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value["results"][0]["path"], "Alpha.md");
        assert!(
            value["results"][0]["snippet"]
                .as_str()
                .is_some_and(|snippet| snippet.contains("needle in the body"))
        );
    }

    #[test]
    fn semantic_model_index_search_hybrid_and_remove() {
        let (_dir, vault, data) = fixture();
        fs::write(
            vault.join("Code.md"),
            "# Rust\n\nRust search needle in the code.\n",
        )
        .unwrap();
        fs::write(
            vault.join("Garden.md"),
            "# Garden\n\nGil tea in the garden.\n",
        )
        .unwrap();
        let model = vault.join("model.json");
        fs::write(
            &model,
            r#"{"name":"fixture","dimensions":4,"vectors":{"rust":[1,0,0,0],"search":[0.8,0.2,0,0],"gil":[0,1,0,0],"tea":[0,0,1,0],"garden":[0,0,0,1]}}"#,
        )
        .unwrap();
        let root = vault.to_string_lossy().into_owned();
        let store = data.to_string_lossy().into_owned();
        let model_path = model.to_string_lossy().into_owned();
        let text = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "semantic",
                "model",
                "install",
                &model_path,
            ],
            "",
        )
        .unwrap();
        assert!(text.contains("installed semantic model fixture"), "{text}");
        let text = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "semantic",
                "index",
                "--rebuild",
            ],
            "",
        )
        .unwrap();
        assert!(text.contains("indexed"), "{text}");
        let json = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "--json",
                "semantic",
                "search",
                "rust",
                "search",
            ],
            "",
        )
        .unwrap();
        let hits: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(hits[0]["path"], "Code.md");
        assert_eq!(hits[0]["line"], 3);
        assert!(hits[0]["excerpt"].as_str().unwrap().contains("Rust search"));
        let text = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "semantic",
                "search",
                "rust",
                "search",
                "--hybrid",
            ],
            "",
        )
        .unwrap();
        assert!(text.contains("Code.md:3 [semantic"), "{text}");
        let json = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "--json",
                "semantic",
                "search",
                "rust",
                "--hybrid",
            ],
            "",
        )
        .unwrap();
        let fused: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(fused[0]["path"], "Code.md");
        assert_eq!(fused[0]["semantic"], true);
        let status = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "--json",
                "semantic",
                "status",
            ],
            "",
        )
        .unwrap();
        let value: Value = serde_json::from_str(&status).unwrap();
        assert_eq!(value["model"]["dimensions"], 4);
        assert_eq!(value["index"]["documents"], 2);
        assert!(value["index"]["memoryBytes"].as_u64().unwrap() > 0);
        run(
            &["--vault", &root, "--data-dir", &store, "semantic", "remove"],
            "",
        )
        .unwrap();
        let error = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "semantic",
                "search",
                "rust",
            ],
            "",
        )
        .unwrap_err();
        assert!(error.contains("index is missing"), "{error}");
    }

    #[test]
    fn append_requires_yes_and_supports_args_or_stdin() {
        let (_dir, vault, data) = fixture();
        let note = vault.join("Note.md");
        fs::write(&note, "start\n").unwrap();
        let root = vault.to_string_lossy().into_owned();
        let store = data.to_string_lossy().into_owned();
        let error = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "append",
                "Note",
                "body",
            ],
            "",
        )
        .unwrap_err();
        assert!(error.contains("--yes"), "{error}");
        assert_eq!(fs::read_to_string(&note).unwrap(), "start\n");

        let output = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "append",
                "Note",
                "--yes",
                "body",
            ],
            "",
        )
        .unwrap();
        assert!(output.contains("appended to Note.md"), "{output}");
        assert_eq!(fs::read_to_string(&note).unwrap(), "start\n\nbody");

        run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "append",
                "Note",
                "--yes",
            ],
            "from stdin",
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(&note).unwrap(),
            "start\n\nbody\n\nfrom stdin"
        );
    }

    #[test]
    fn export_strips_frontmatter_and_writes_html_and_docx() {
        let (_dir, vault, data) = fixture();
        let note = vault.join("Story.md");
        fs::write(
            &note,
            "---\ntitle: hidden\n---\n# Heading\n\nBody text with *emphasis*.\n",
        )
        .unwrap();
        let root = vault.to_string_lossy().into_owned();
        let store = data.to_string_lossy().into_owned();
        let html = vault.join("out/story.html");
        let out = html.to_string_lossy().into_owned();
        let output = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "export",
                "Story",
                "--out",
                &out,
            ],
            "",
        )
        .unwrap();
        assert!(output.contains("wrote"), "{output}");
        let text = fs::read_to_string(&html).unwrap();
        assert!(text.contains("<h1"), "html should render heading: {text}");
        assert!(text.contains("Body text with"), "{text}");
        assert!(!text.contains("hidden"), "frontmatter is not exported");

        let docx = vault.join("Story.docx");
        let docx_out = docx.to_string_lossy().into_owned();
        run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "export",
                "Story",
                "--out",
                &docx_out,
            ],
            "",
        )
        .unwrap();
        let bytes = fs::read(&docx).unwrap();
        assert_eq!(&bytes[..2], b"PK", "docx is a zip archive");
    }

    #[test]
    fn note_resolution_handles_paths_titles_and_vault_escapes() {
        let (_dir, vault, _data) = fixture();
        fs::create_dir_all(vault.join("notes")).unwrap();
        fs::write(vault.join("notes/Plan.md"), "a").unwrap();
        assert_eq!(
            resolve_note(&vault, "notes/Plan").unwrap(),
            vault.join("notes/Plan.md")
        );
        assert_eq!(
            resolve_note(&vault, "plan").unwrap(),
            vault.join("notes/Plan.md")
        );
        assert!(resolve_note(&vault, "../outside").is_err());
        assert!(resolve_note(&vault, "missing").is_err());
    }

    #[test]
    fn plugin_list_reflects_the_vault_profile_and_packs() {
        let (_dir, vault, data) = fixture();
        fs::create_dir_all(vault.join(".milly/plugins/demo.pack")).unwrap();
        fs::write(
            vault.join(".milly/plugins/demo.pack/manifest.toml"),
            "id = \"demo.pack\"\nname = \"Demo pack\"\nversion = \"1.2.3\"\n",
        )
        .unwrap();
        fs::write(
            vault.join(".milly/vault.toml"),
            "[plugins]\nsafe_mode = true\nenabled = [\"milly.bases\", \"demo.pack\"]\ndisabled = [\"milly.canvas\"]\n",
        )
        .unwrap();
        let root = vault.to_string_lossy().into_owned();
        let store = data.to_string_lossy().into_owned();
        let json = run(
            &[
                "--vault",
                &root,
                "--data-dir",
                &store,
                "--json",
                "plugin",
                "list",
            ],
            "",
        )
        .unwrap();
        let value: Value = serde_json::from_str(&json).unwrap();
        let find = |id: &str| {
            value
                .as_array()
                .unwrap()
                .iter()
                .find(|plugin| plugin["id"] == id)
                .unwrap()
        };
        assert_eq!(find("milly.bases")["enabled"], true);
        assert_eq!(find("milly.canvas")["enabled"], false);
        assert_eq!(find("milly.speech")["enabled"], false);
        assert_eq!(find("demo.pack")["enabled"], true);
        assert_eq!(find("demo.pack")["name"], "Demo pack");
        assert_eq!(find("demo.pack")["version"], "1.2.3");
        assert_eq!(find("demo.pack")["source"], "vault");

        let text = run(
            &["--vault", &root, "--data-dir", &store, "plugin", "list"],
            "",
        )
        .unwrap();
        assert!(text.contains("on   milly.bases"), "{text}");
        assert!(text.contains("off  milly.canvas"), "{text}");
        assert!(text.contains("on   demo.pack"), "{text}");
    }

    #[test]
    fn open_locates_the_app_and_builds_the_window_arguments() {
        let (_dir, vault, data) = fixture();
        let fake = vault.join("milly.exe");
        fs::write(&fake, b"").unwrap();
        assert_eq!(locate_app(Some(&fake), None).unwrap(), fake);
        assert!(locate_app(Some(&vault.join("missing")), None).is_err());

        let sibling = data.join("milly.exe");
        fs::write(&sibling, b"").unwrap();
        let exe = data.join("milly-cli.exe");
        assert_eq!(locate_app(None, Some(&exe)).unwrap(), sibling);

        let note = vault.join("A.md");
        let command = open_command(&fake, &vault, &note, Some(&data));
        let args: Vec<String> = command
            .get_args()
            .map(|arg| arg.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            args,
            [
                "--vault",
                &vault.to_string_lossy(),
                "--open",
                &note.to_string_lossy(),
                "--data-dir",
                &data.to_string_lossy(),
            ]
        );
    }
}

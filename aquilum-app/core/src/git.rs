//! Local Git operations for the optional Git panel (E6).
//!
//! All commands run the user's `git` executable against the vault root, never
//! through a shell. Operations run only when explicitly requested by the user
//! or a plugin command; every call is recorded in a device-local JSONL journal.

use std::fs::OpenOptions;
use std::io::{Read, Write};
use std::path::{Component, Path};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusEntry {
    pub code: String,
    pub path: String,
    pub original: Option<String>,
}

impl StatusEntry {
    pub fn is_conflict(&self) -> bool {
        self.code.contains('U') || matches!(self.code.as_str(), "DD" | "AA")
    }

    pub fn staged(&self) -> bool {
        self.code
            .chars()
            .next()
            .is_some_and(|code| code != ' ' && code != '?')
    }

    pub fn unstaged(&self) -> bool {
        self.code.chars().nth(1).is_some_and(|code| code != ' ')
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Status {
    pub branch: String,
    pub entries: Vec<StatusEntry>,
}

impl Status {
    pub fn conflicts(&self) -> Vec<String> {
        self.entries
            .iter()
            .filter(|entry| entry.is_conflict())
            .map(|entry| entry.path.clone())
            .collect()
    }

    pub fn summary(&self) -> String {
        let mut lines = Vec::new();
        if !self.branch.is_empty() {
            lines.push(format!("On branch {}", self.branch));
        }
        if self.entries.is_empty() {
            lines.push("Working tree clean.".to_owned());
        } else {
            lines.push(format!("{} changed path(s):", self.entries.len()));
            for entry in &self.entries {
                lines.push(format!("  {} {}", entry.code, entry.path));
            }
        }
        lines.join("\n")
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Commit {
    pub hash: String,
    pub short: String,
    pub author: String,
    pub date: String,
    pub subject: String,
}

impl Commit {
    pub fn line(&self) -> String {
        format!(
            "{} {} ({}) {}",
            self.short, self.date, self.author, self.subject
        )
    }
}

/// Device-local audit trail for every Git operation. One JSON object per line.
#[derive(Clone, Debug)]
pub struct Journal {
    path: std::path::PathBuf,
}

#[derive(Serialize, Deserialize)]
struct JournalLine {
    at: u64,
    op: String,
    root: String,
    ok: bool,
    detail: String,
}

impl Journal {
    pub fn new(data_dir: &Path) -> Journal {
        Journal {
            path: data_dir.join("git-journal.jsonl"),
        }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn record(&self, op: &str, root: &Path, result: &Result<String, String>) {
        let (ok, detail) = match result {
            Ok(output) => (
                true,
                output
                    .lines()
                    .next()
                    .unwrap_or("ok")
                    .chars()
                    .take(240)
                    .collect(),
            ),
            Err(error) => (false, error.chars().take(240).collect()),
        };
        let line = JournalLine {
            at: now_ms(),
            op: op.to_owned(),
            root: root.display().to_string(),
            ok,
            detail,
        };
        let Ok(mut json) = serde_json::to_string(&line) else {
            return;
        };
        json.push('\n');
        if let Some(parent) = self.path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
        {
            let _ = file.write_all(json.as_bytes());
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_millis() as u64)
        .unwrap_or(0)
}

/// Local read/stage/commit operations should return quickly.
const LOCAL_TIMEOUT: Duration = Duration::from_secs(15);
/// Network pull/push still gets a clear bound without blocking indefinitely.
const SYNC_TIMEOUT: Duration = Duration::from_secs(60);
const MAX_OUTPUT_BYTES: usize = 2 * 1024 * 1024;

fn run(root: &Path, args: &[&str], timeout: Duration) -> Result<String, String> {
    let child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        // Callers match git's messages, so they must not be translated.
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| format!("git is not available: {error}"))?;
    let (status, stdout, stderr, exceeded) = wait_with_timeout(child, timeout, MAX_OUTPUT_BYTES)?;
    if exceeded {
        return Err(format!(
            "git output exceeded {} KiB",
            MAX_OUTPUT_BYTES / 1024
        ));
    }
    let stdout = String::from_utf8_lossy(&stdout).into_owned();
    let stderr = String::from_utf8_lossy(&stderr).into_owned();
    if status.success() {
        Ok(stdout)
    } else {
        let message = if stderr.trim().is_empty() {
            stdout
        } else {
            stderr
        };
        Err(message.trim().to_owned())
    }
}

fn read_limited(mut reader: impl Read, limit: usize) -> (Vec<u8>, bool) {
    let mut kept = Vec::new();
    let mut exceeded = false;
    let mut buffer = [0_u8; 8192];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => {
                if kept.len() + read > limit {
                    exceeded = true;
                    let room = limit.saturating_sub(kept.len());
                    kept.extend_from_slice(&buffer[..room.min(read)]);
                } else {
                    kept.extend_from_slice(&buffer[..read]);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(_) => break,
        }
    }
    (kept, exceeded)
}

type Capture = std::sync::mpsc::Receiver<(Vec<u8>, bool)>;

fn spawn_reader(pipe: impl Read + Send + 'static, limit: usize, name: &'static str) -> Result<Capture, String> {
    let (sender, receiver) = std::sync::mpsc::channel();
    crate::threads::spawn(name, move || {
        let result = read_limited(pipe, limit);
        let _ = sender.send(result);
    })
    .map_err(|error| format!("{name}: {error}"))?;
    Ok(receiver)
}

fn stop(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

fn received(capture: Option<Capture>, timeout: Duration) -> Result<(Vec<u8>, bool), String> {
    match capture {
        Some(receiver) => receiver
            .recv_timeout(timeout)
            .map_err(|_| format!("git output readers did not finish within {}ms", timeout.as_millis())),
        None => Ok((Vec::new(), false)),
    }
}

fn wait_with_timeout(
    mut child: Child,
    timeout: Duration,
    limit: usize,
) -> Result<(ExitStatus, Vec<u8>, Vec<u8>, bool), String> {
    let stdout = match child.stdout.take() {
        Some(pipe) => match spawn_reader(pipe, limit, "git-stdout") {
            Ok(capture) => Some(capture),
            Err(error) => {
                stop(&mut child);
                return Err(error);
            }
        },
        None => None,
    };
    let stderr = match child.stderr.take() {
        Some(pipe) => match spawn_reader(pipe, limit, "git-stderr") {
            Ok(capture) => Some(capture),
            Err(error) => {
                stop(&mut child);
                return Err(error);
            }
        },
        None => None,
    };
    let deadline = Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            Ok(None) => {
                stop(&mut child);
                return Err(format!("git timed out after {}s", timeout.as_secs()));
            }
            Err(error) => {
                stop(&mut child);
                return Err(format!("git wait failed: {error}"));
            }
        }
    };
    let remaining = deadline.saturating_duration_since(Instant::now());
    let (stdout, stdout_exceeded) = received(stdout, remaining)?;
    let remaining = deadline.saturating_duration_since(Instant::now());
    let (stderr, stderr_exceeded) = received(stderr, remaining)?;
    Ok((status, stdout, stderr, stdout_exceeded || stderr_exceeded))
}

pub fn normalize_relative(path: &str) -> Result<String, String> {
    let path = path.trim();
    if path.is_empty() {
        return Err("empty path".into());
    }
    let candidate = Path::new(path);
    if candidate.is_absolute()
        || candidate.components().any(|part| {
            matches!(
                part,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            )
        })
    {
        return Err(format!("path escapes the repository: {path}"));
    }
    let normalized = candidate
        .components()
        .filter_map(|part| match part {
            Component::Normal(value) => Some(value.to_string_lossy().into_owned()),
            Component::CurDir => None,
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("/");
    if normalized.is_empty() {
        return Err(format!("invalid path: {path}"));
    }
    Ok(normalized)
}

/// Parse `git status --porcelain=v1 -z --branch` output.
pub fn parse_status(output: &str) -> Status {
    let mut records = output.split('\0');
    let mut status = Status::default();
    let mut pending: Option<StatusEntry> = None;
    for record in records.by_ref() {
        if record.is_empty() {
            continue;
        }
        if let Some(entry) = &mut pending {
            entry.original = Some(record.to_owned());
            status.entries.push(pending.take().expect("pending entry"));
            continue;
        }
        if let Some(branch) = record.strip_prefix("## ") {
            status.branch = branch
                .split("...")
                .next()
                .unwrap_or(branch)
                .trim()
                .to_owned();
            continue;
        }
        let Some((code, path)) = record.split_at_checked(3) else {
            continue;
        };
        if !code.starts_with(' ')
            && !code.starts_with('?')
            && !code.starts_with('!')
            && code.len() < 2
        {
            continue;
        }
        let code = code.trim_end().to_owned();
        let entry = StatusEntry {
            code: code.clone(),
            path: path.to_owned(),
            original: None,
        };
        if code.ends_with('R') || code.ends_with('C') {
            pending = Some(entry);
        } else {
            status.entries.push(entry);
        }
    }
    if let Some(entry) = pending {
        status.entries.push(entry);
    }
    status
}

fn validate_root(root: &Path) -> Result<(), String> {
    if !root.is_dir() {
        return Err(format!("vault is not a folder: {}", root.display()));
    }
    Ok(())
}

pub fn status(root: &Path) -> Result<Status, String> {
    validate_root(root)?;
    let output = run(root, &["status", "--porcelain=v1", "-z", "--branch"], LOCAL_TIMEOUT)?;
    Ok(parse_status(&output))
}

pub fn diff(root: &Path, path: Option<&str>, staged: bool) -> Result<String, String> {
    validate_root(root)?;
    let mut args = vec!["--no-pager", "diff", "--no-color"];
    if staged {
        args.push("--cached");
    }
    args.push("--");
    let path = match path {
        Some(path) => Some(normalize_relative(path)?),
        None => None,
    };
    if let Some(path) = &path {
        args.push(path);
    }
    run(root, &args, LOCAL_TIMEOUT)
}

pub fn history(root: &Path, path: Option<&str>, limit: usize) -> Result<Vec<Commit>, String> {
    validate_root(root)?;
    let limit = limit.clamp(1, 100).to_string();
    let mut args = vec![
        "--no-pager",
        "log",
        "-n",
        &limit,
        "--date=short",
        "--pretty=format:%H%x1f%h%x1f%an%x1f%ad%x1f%s%x1e",
        "--",
    ];
    let path = match path {
        Some(path) => Some(normalize_relative(path)?),
        None => None,
    };
    if let Some(path) = &path {
        args.push(path);
    }
    let output = match run(root, &args, LOCAL_TIMEOUT) {
        Ok(output) => output,
        Err(error)
            if error.contains("does not have any commits")
                || error.contains("bad default revision")
                || error.contains("unknown revision") =>
        {
            return Ok(Vec::new());
        }
        Err(error) => return Err(error),
    };
    let mut commits = Vec::new();
    for record in output.split('\x1e') {
        let record = record.trim_matches('\n');
        if record.is_empty() {
            continue;
        }
        let fields: Vec<&str> = record.split('\x1f').collect();
        if fields.len() < 5 {
            continue;
        }
        commits.push(Commit {
            hash: fields[0].to_owned(),
            short: fields[1].to_owned(),
            author: fields[2].to_owned(),
            date: fields[3].to_owned(),
            subject: fields[4].to_owned(),
        });
    }
    Ok(commits)
}

pub fn conflicts(root: &Path) -> Result<Vec<String>, String> {
    Ok(status(root)?.conflicts())
}

pub fn stage(root: &Path, paths: &[String]) -> Result<String, String> {
    validate_root(root)?;
    if paths.is_empty() {
        return Err("no paths to stage".into());
    }
    let mut normalized = Vec::with_capacity(paths.len());
    for path in paths {
        normalized.push(normalize_relative(path)?);
    }
    let mut args = vec!["add", "--"];
    args.extend(normalized.iter().map(String::as_str));
    run(root, &args, LOCAL_TIMEOUT)?;
    Ok(format!("Staged: {}", normalized.join(", ")))
}

pub fn stage_all(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    run(root, &["add", "-A", "--"], LOCAL_TIMEOUT)?;
    Ok("Staged all changes".into())
}

pub fn commit(root: &Path, message: &str) -> Result<String, String> {
    validate_root(root)?;
    let message = message.trim();
    if message.is_empty() {
        return Err("commit message is empty".into());
    }
    if message.chars().count() > 2000 {
        return Err("commit message is too long".into());
    }
    // Commit only what the user has already staged; never auto-stage.
    run(root, &["commit", "-m", message], LOCAL_TIMEOUT)?;
    Ok(format!("Committed: {message}"))
}

pub fn pull(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    let output = run(root, &["pull", "--no-rebase", "--no-edit"], SYNC_TIMEOUT)?;
    Ok(if output.trim().is_empty() {
        "Pull finished".into()
    } else {
        output.trim().to_owned()
    })
}

pub fn push(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    let output = run(root, &["push"], SYNC_TIMEOUT)?;
    Ok(if output.trim().is_empty() {
        "Push finished".into()
    } else {
        output.trim().to_owned()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn git(root: &Path, args: &[&str]) -> bool {
        let Ok(status) = Command::new("git")
            .arg("-C")
            .arg(root)
            .args(args)
            .env("GIT_TERMINAL_PROMPT", "0")
            .status()
        else {
            return false;
        };
        status.success()
    }

    fn repo() -> Option<tempfile::TempDir> {
        let dir = tempfile::tempdir().ok()?;
        if !git(dir.path(), &["init", "-q"]) {
            return None;
        }
        let _ = git(dir.path(), &["config", "user.name", "Milly Test"]);
        let _ = git(
            dir.path(),
            &["config", "user.email", "milly@example.invalid"],
        );
        Some(dir)
    }

    #[test]
    fn read_limited_caps_output_and_reports_overflow() {
        let (kept, exceeded) = read_limited(std::io::Cursor::new(b"abcdefghij"), 4);
        assert_eq!(kept, b"abcd");
        assert!(exceeded);
        let (kept, exceeded) = read_limited(std::io::Cursor::new(b"abc"), 4);
        assert_eq!(kept, b"abc");
        assert!(!exceeded);
    }

    #[test]
    fn a_slow_git_like_child_is_killed_at_the_timeout() {
        #[cfg(windows)]
        let child = Command::new("cmd")
            .args(["/C", "ping -n 6 127.0.0.1 >nul"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        #[cfg(unix)]
        let child = Command::new("sh")
            .args(["-c", "sleep 5"])
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        #[cfg(not(any(unix, windows)))]
        let child: Result<std::process::Child, std::io::Error> =
            Err(std::io::Error::other("unsupported"));
        let Ok(child) = child else { return };
        let error = wait_with_timeout(child, Duration::from_millis(100), 1024).unwrap_err();
        assert!(error.contains("timed out"), "{error}");
    }

    #[test]
    fn parses_porcelain_status_and_rejects_escape_paths() {
        let status = parse_status("## main...origin/main [ahead 1]\0?? Inbox/Clip.md\0 M Note.md\0R  New.md\0Old.md\0UU Conflict.md\0");
        assert_eq!(status.branch, "main");
        assert_eq!(status.entries.len(), 4);
        assert!(status.entries[0].code.contains('?'));
        assert!(status.entries[2].original.as_deref() == Some("Old.md"));
        assert_eq!(status.conflicts(), ["Conflict.md"]);
        assert!(normalize_relative("Notes/a.md").is_ok());
        assert!(normalize_relative("../outside.md").is_err());
        assert!(normalize_relative("/tmp/x.md").is_err());
        assert!(normalize_relative("").is_err());
    }

    /// Fails on a system with a translated git when its messages are not forced
    /// to English.
    #[test]
    fn history_of_a_repository_without_commits_is_empty() {
        let Some(repo) = repo() else {
            eprintln!("skipping: git is not available");
            return;
        };
        assert_eq!(history(repo.path(), None, 10).unwrap(), Vec::new());
    }

    #[test]
    fn empty_message_does_not_commit() {
        let dir = tempfile::tempdir().unwrap();
        assert!(commit(dir.path(), "   ").is_err());
    }

    #[test]
    fn status_diff_history_stage_commit_and_journal_work() {
        let Some(dir) = repo() else { return };
        let root = dir.path();
        let journal = Journal::new(&tempfile::tempdir().unwrap().path().to_path_buf());
        let note = root.join("Note.md");
        std::fs::write(&note, "# Note\n\nfirst\n").unwrap();
        let status = status(root).unwrap();
        assert!(status.entries.iter().any(|entry| entry.path == "Note.md"));
        let result = stage(root, &["Note.md".into()]);
        assert!(result.is_ok(), "{result:?}");
        journal.record("stage", root, &result);
        let staged = diff(root, Some("Note.md"), true).unwrap();
        assert!(staged.contains("first"));
        assert!(history(root, None, 5).unwrap().is_empty());
        assert!(commit(root, "Initial note").is_ok());
        journal.record("commit", root, &Ok("Committed".into()));
        let log = history(root, Some("Note.md"), 5).unwrap();
        assert_eq!(log.len(), 1);
        assert_eq!(log[0].subject, "Initial note");
        std::fs::write(&note, "# Note\n\nsecond\n").unwrap();
        let changed = diff(root, Some("Note.md"), false).unwrap();
        assert!(changed.contains("second"));
        let text = std::fs::read_to_string(journal.path()).unwrap();
        assert!(text.contains("\"op\":\"stage\""));
        assert!(text.contains("\"op\":\"commit\""));
        let _ = stage_all(root);
    }
}

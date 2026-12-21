//! Local Git operations for the optional Git panel (E6).
//!
//! All commands run the user's `git` executable against the vault root, never
//! through a shell. Operations run only when explicitly requested by the user
//! or a plugin command; every call is recorded in a device-local JSONL journal.

use std::fs::OpenOptions;
use std::io::Write;
use std::path::{Component, Path};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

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

fn run(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|error| format!("git is not available: {error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    if output.status.success() {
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
    let output = run(root, &["status", "--porcelain=v1", "-z", "--branch"])?;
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
    run(root, &args)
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
    let output = match run(root, &args) {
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
    run(root, &args)?;
    Ok(format!("Staged: {}", normalized.join(", ")))
}

pub fn stage_all(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    run(root, &["add", "-A", "--"])?;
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
    run(root, &["commit", "-m", message])?;
    Ok(format!("Committed: {message}"))
}

pub fn pull(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    let output = run(root, &["pull", "--no-rebase", "--no-edit"])?;
    Ok(if output.trim().is_empty() {
        "Pull finished".into()
    } else {
        output.trim().to_owned()
    })
}

pub fn push(root: &Path) -> Result<String, String> {
    validate_root(root)?;
    let output = run(root, &["push"])?;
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

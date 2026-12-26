use aquilum_core::mcp::{McpJournalEntry, McpJournalStatus};

use super::*;

const JOURNAL_ROWS: usize = 50;

pub fn new_token() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub(super) fn snippets(config: &AppConfig, executable: &str, profile: Option<&str>) -> Vec<(&'static str, String, String)> {
    let mcp = &config.mcp;
    let url = format!("http://127.0.0.1:{}/mcp", mcp.port);
    let bearer = format!("Bearer {}", mcp.token);
    let gemini = serde_json::json!({
        "mcpServers": { "aquilum": { "httpUrl": url, "headers": { "Authorization": bearer } } }
    });
    let mut args = Vec::new();
    if let Some(profile) = profile.filter(|name| !name.is_empty()) {
        args.extend(["--profile", profile]);
    }
    args.push("--mcp-stdio");
    let args = serde_json::json!(args).to_string();
    vec![
        (
            "Claude Code",
            t("settings.mcp.claudeHint"),
            format!("claude mcp add --transport http aquilum {url} --header \"Authorization: {bearer}\""),
        ),
        (
            "Codex CLI",
            t("settings.mcp.codexHint"),
            format!(
                "[mcp_servers.aquilum]\ncommand = \"{}\"\nargs = {args}",
                executable.replace('\\', "\\\\")
            ),
        ),
        ("Gemini CLI", t("settings.mcp.geminiHint"), serde_json::to_string_pretty(&gemini).unwrap_or_default()),
    ]
}

fn clients() -> Vec<Row> {
    #[cfg(target_os = "android")]
    let clients = crate::android::api_clients();
    #[cfg(not(target_os = "android"))]
    let clients: Vec<(String, String)> = Vec::new();
    if clients.is_empty() {
        return vec![info(t("settings.mcp.noClients"), None, Control::Buttons(Vec::new()))];
    }
    clients.into_iter().map(|(package, label)| info(label, Some(package.clone()), Control::Buttons(vec![Button::new(t("settings.mcp.revoke"), Action::AppSettings(package))]))).collect()
}

fn allow_write(m: &McpSettings) -> Row {
    row(t("settings.mcp.allowWrite"), Some(t(if crate::system::DESKTOP { "settings.mcp.allowWriteHint" } else { "settings.mcp.appsWriteHint" })), Control::Switch(m.allow_write), |c, v| c.mcp.allow_write = flag(v))
}

fn confirm_writes(m: &McpSettings) -> Row {
    row(t("settings.mcp.confirmWrites"), Some(t("settings.mcp.confirmWritesHint")), Control::Switch(m.confirm_writes), |c, v| c.mcp.confirm_writes = flag(v))
}

fn journal_status(status: McpJournalStatus) -> (&'static str, Tone) {
    match status {
        McpJournalStatus::Pending => ("settings.mcp.journalStatus.pending", Tone::Secondary),
        McpJournalStatus::Ok => ("settings.mcp.journalStatus.ok", Tone::Success),
        McpJournalStatus::Failed => ("settings.mcp.journalStatus.failed", Tone::Danger),
        McpJournalStatus::Denied => ("settings.mcp.journalStatus.denied", Tone::Danger),
    }
}

fn journal_row(entry: &McpJournalEntry) -> Row {
    let when = crate::dates::date_time(entry.at_ms.max(0) as u64);
    let context = if entry.context.trim().is_empty() { t("settings.mcp.noContext") } else { entry.context.clone() };
    let files = if entry.files.is_empty() { t("settings.mcp.noFiles") } else { entry.files.join(", ") };
    let mut description = format!("{when} · {context} · {files}");
    if let Some(error) = entry.error.as_deref().filter(|error| !error.is_empty()) {
        description.push_str(" — ");
        description.push_str(error);
    }
    let (key, tone) = journal_status(entry.status);
    let control = if entry.can_rollback() {
        Control::Buttons(vec![Button::new(
            t("settings.mcp.journalRollback"),
            Action::McpRollback(entry.id),
        )
        .icon(ButtonIcon::Undo)])
    } else {
        Control::Note
    };
    let mut row = info(entry.tool.clone(), Some(description), control);
    row.tag = Some((t(key), tone));
    row
}

fn journal(ctx: &Context) -> Block {
    let total = ctx.mcp_journal.len();
    let mut rows: Vec<Row> = ctx.mcp_journal.iter().take(JOURNAL_ROWS).map(journal_row).collect();
    if total == 0 {
        rows.push(info(t("settings.mcp.journalEmpty"), None, Control::Note));
    } else {
        if total > JOURNAL_ROWS {
            rows.push(info(
                t_with("settings.mcp.journalMore", &[("shown", &JOURNAL_ROWS.to_string()), ("total", &total.to_string())]),
                None,
                Control::Note,
            ));
        }
        rows.push(info(
            t("settings.mcp.journalLocal"),
            Some(t_with("settings.mcp.journalEntries", &[("count", &total.to_string())])),
            Control::Buttons(vec![Button::new(t("settings.mcp.journalClear"), Action::McpJournalClear)]),
        ));
    }
    Block { title: t("settings.mcp.journal"), rows }
}

fn apps(m: &McpSettings, ctx: &Context) -> Vec<Block> {
    let switch = row(t("settings.mcp.apps"), Some(t("settings.mcp.appsHint")), Control::Switch(m.apps), |c, v| c.mcp.apps = flag(v));
    let access = Block { title: t("settings.mcp.appsSection"), rows: vec![switch, allow_write(m), confirm_writes(m)] };
    let mut blocks: Vec<Block> = std::iter::once(access).chain(m.apps.then(|| Block { title: t("settings.mcp.clients"), rows: clients() })).collect();
    blocks.push(journal(ctx));
    blocks
}

pub(super) fn mcp(config: &AppConfig, ctx: &Context) -> Vec<Block> {
    let m = &config.mcp;
    if !crate::system::DESKTOP {
        return apps(m, ctx);
    }
    let status = match &ctx.mcp {
        Some(McpStatus { error: Some(error), .. }) => Control::Status { text: error.clone(), tone: Tone::Danger },
        Some(McpStatus { running: true, port, .. }) => {
            Control::Status { text: t_with("settings.mcp.running", &[("port", &port.to_string())]), tone: Tone::Secondary }
        }
        _ if m.enabled => Control::Status { text: t("settings.mcp.starting"), tone: Tone::Muted },
        _ => Control::Status { text: t("settings.mcp.off"), tone: Tone::Muted },
    };
    let mut port = Number::new(f64::from(m.port), 1024.0, 65535.0, 1.0);
    port.commit = true;
    let mut blocks = vec![Block {
        title: t("settings.mcp.section"),
        rows: vec![
            row(t("settings.mcp.access"), Some(t("settings.mcp.accessHint")), Control::Switch(m.enabled), |c, v| {
                c.mcp.enabled = flag(v);
                if c.mcp.token.trim().is_empty() {
                    c.mcp.token = new_token();
                }
            }),
            info(t("settings.mcp.status"), None, status),
            row(t("settings.mcp.port"), Some(t("settings.mcp.portHint")), Control::Number(port), |c, v| c.mcp.port = number(v) as u16),
            row(
                t("settings.mcp.token"),
                Some(t("settings.mcp.tokenHint")),
                Control::Text { value: m.token.clone(), commit: true },
                |c, v| c.mcp.token = text(v),
            ),
            info(
                t("settings.mcp.newToken"),
                Some(t("settings.mcp.newTokenHint")),
                Control::Buttons(vec![Button::new(t("settings.mcp.generate"), Action::NewToken)]),
            ),
            allow_write(m),
            confirm_writes(m),
        ],
    }];
    if m.enabled && !m.token.is_empty() {
        let executable = ctx.mcp.as_ref().map_or(String::new(), |s| s.executable.clone());
        let rows = snippets(config, &executable, ctx.profile.as_deref())
            .into_iter()
            .enumerate()
            .map(|(i, (title, hint, code))| {
                let (label, icon) = if ctx.copied == Some(i) { ("settings.mcp.copied", ButtonIcon::Copied) } else { ("settings.mcp.copy", ButtonIcon::Copy) };
                let button = Button::new(t(label), Action::Copy(i, code.clone())).icon(icon);
                let mut row = info(title.to_owned(), Some(hint), Control::Buttons(vec![button]));
                row.code = Some(code);
                row
            })
            .collect();
        blocks.push(Block { title: t("settings.mcp.connection"), rows });
    }
    blocks.push(journal(ctx));
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codex_stdio_snippet_passes_the_named_profile() {
        let _lock = crate::i18n::locked("en");
        let config = AppConfig::default();
        let named = snippets(&config, "milly.exe", Some("beta"));
        assert!(named[1].2.contains(r#"args = ["--profile","beta","--mcp-stdio"]"#), "{}", named[1].2);
        let default = snippets(&config, "milly.exe", None);
        assert!(default[1].2.contains(r#"args = ["--mcp-stdio"]"#), "{}", default[1].2);
    }
}

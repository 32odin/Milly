# ADR-0072: Named profiles (`--profile`)

**Status:** Accepted (26.12.2026)
**Date:** 2026-12-26

## Context

Milly already supports several windows sharing one `Core` and one data directory
(ADR-0026). A second launch normally forwards `--vault`/`--open` to the first
process through `<data-dir>/instance.port`, so it cannot run an independent
profile side by side. Two truly separate copies were possible only with an
explicit `--data-dir` or a portable copy; that requires the caller to compute
and pass the whole directory and does not give the second copy a recognizable
name.

Users want, for example, stable and beta profiles (or work and personal
profiles) running at the same time with separate settings, vault lists, secrets,
instance IPC, MCP port/journal and window state.

## Decision

- Add an explicit `--profile <name>` flag to the desktop app and to
  `milly-cli`. The data directory is
  `<app-data>/profiles/<name>`, where `<app-data>` is the normal base resolved
  by `aquilum_core::paths::resolve_data_dir(app_id, None, executable)` — the
  platform app-data directory, or `data` beside a portable executable when the
  portable marker is present. The default profile without `--profile` keeps the
  existing `<app-data>` path and migrates legacy data unchanged.
- Profile names are validated as one safe folder component: Unicode is allowed,
  empty names, leading/trailing whitespace, `.` / `..`, trailing dot or space,
  path separators, control/Windows-forbidden characters, names over 64
  characters and Windows reserved device names (`CON`, `NUL`, `COM1`…`COM9`,
  `LPT1`…`LPT9`, including names with an extension) are rejected.
  `--data-dir` and `--profile` are mutually exclusive; `--data-dir` remains the
  exact custom-directory escape hatch.
- Every profile stores its own `instance.lock` / `instance.port`, `settings.json`
  (including `mcp.port`, token, `mcp-journal.json` and the updater state),
  UI state/session/search/history caches, secrets, sync records and window
  layout. A second launch with the same profile talks to that profile's process;
  launches with different profiles acquire different locks and run as separate
  processes.
- `--mcp-stdio` accepts `--profile` (or `--data-dir`) and reads the MCP port and
  token from that profile's `settings.json`. The generated Codex CLI snippet
  includes `--profile <name>` when the app runs with a named profile; HTTP
  snippets already show that profile's port and token.
- The profile name is shown as a suffix in the OS window title and the Windows
  menu / window directory label (`Milly (beta)`, `Notes (beta)`). There is no
  profile switcher UI in this slice: the profile is chosen at launch.
- System-level integrations (URI registration, startup entry) still target the
  installed app/default profile; named profiles are explicit launch targets.
  The installed binary and updater are shared, while each profile keeps its own
  app data.

## Consequences

- Stable and beta (or any two named profiles) can run side by side without a
  separate data-directory path; default users see no change.
- Profiles do not share vault history, settings, secrets, MCP journal or window
  state by design; a vault can still be opened from different profiles, with
  each profile keeping its own app-side index/history.
- If two profiles enable the MCP HTTP server, each needs a distinct port in its
  own Settings → MCP page; the profile settings make that independent.
- A named profile is one more directory under app data; removing a profile is
  removing its folder, and backups should include every profile folder that
  matters.

## Related

- [ADR-0026](ADR-0026-multi-window.md) — multiple windows sharing one profile.
- `docs/BACKLOG.md` §11 item 2, `docs/CLI.md`.

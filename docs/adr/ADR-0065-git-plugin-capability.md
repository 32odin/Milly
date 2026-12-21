# ADR-0065: Git capability and optional Git panel (API v14)

**Status:** Implemented
**Date:** 2026-12-21

## Context

E6 (`Git-панель`) needs status, diff, commit, file history, conflicts and
pull/push without giving Lua packs process execution (`os/io/require` are
disabled) and without touching the repository automatically. S4 safe mode
already separates declarative permissions and dangerous grants, and the plugin
host already gates host capabilities per manifest before a command runs.

## Decision

- `API_VERSION` becomes **14**. Older manifests (`api_version <= 14`) keep
  loading.
- `Permissions` gains `git: bool`, listed as a dangerous permission in
  `milly-plugin-system` so third-party safe-mode vaults require an explicit
  grant. Built-ins follow the existing vault-profile opt-in.
- `Host::git()` exposes `GitApi` with explicit methods: `status`, `diff`,
  `history`, `conflicts`, `stage`, `stage_all`, `commit`, `pull` and `push`.
  The host returns `None` when no vault is open; `KernelVault` checks the
  `git` permission on every call.
- `aquilum-core::git` owns the command wrapper: it runs the user's `git`
  executable with `-C <vault-root>`, never through a shell, validates relative
  paths, parses porcelain status/history, and never stages automatically
  before `commit`. Every operation appends one JSON line to the device-local
  `<app-data>/git-journal.jsonl` audit file, including failed calls.
- The compile-time built-in plugin `milly.git` is disabled by default
  (`DEFAULT_OFF`), declares `git = true` and `vault_read = true`, and registers
  explicit note-menu commands: `git.status` (scene panel with status,
  conflicts and recent commits), `git.diff`, `git.history`, `git.stage`,
  `git.stage_all`, `git.commit`, `git.pull`, `git.push`. Commit reads the
  required `git.message` plugin setting; nothing commits unless the user runs
  the command with a non-empty message and staged paths.
- Pull/push and other remote commands run only on explicit command invocation;
  the command wrapper sets `GIT_TERMINAL_PROMPT=0` and uses non-interactive
  git arguments, so credentials are never collected inside Milly.

## Consequences

- Lua packs still cannot run processes; only the built-in Rust plugin uses the
  host capability. Third-party plugins can request `git` only with the
  dangerous-permission confirmation flow.
- The repository stays user-owned: Milly never commits on save, never stages
  implicitly, and records an audit trail for every Git call.
- `docs/GIT.md` documents setup, the command panel, conflicts and the journal;
  tests cover core Git operations/parsing, permission denial/journaling in the
  kernel, the plugin manifest/scene, and the opt-in native command path.

## Related

- ADR-0030/0031/0034/0050 (plugin permissions, settings, placements and grants)
- `docs/GIT.md`, `docs/LUA-PLUGINS.md`, `docs/PLUGIN-CATALOG.md`
- `aquilum-app/plugins/git/src/lib.rs`, `aquilum-app/core/src/git.rs`

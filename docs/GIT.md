# Git panel

E6 adds an optional local Git panel as the built-in plugin `milly.git`. It is
disabled by default, like Vim mode and Speech. Enable it in
**Settings -> Plugins -> Built-in -> Git** for a vault that is a Git work tree.

## Commands

The commands appear in the note actions menu while the plugin is enabled:

| Command | Action |
| --- | --- |
| `Git: status panel` | Opens a scene panel with branch/status, conflicts and recent commits |
| `Git: diff active note` | Shows the unstaged diff for the active note |
| `Git: history of active note` | Shows recent commits touching the active note |
| `Git: stage active note` | Stages the active note (`git add -- <path>`) |
| `Git: stage all changes` | Stages all working-tree changes (`git add -A --`) |
| `Git: commit staged changes` | Commits already staged paths with the message from the plugin setting |
| `Git: pull` | Fetches/merges from the configured upstream (`git pull --no-rebase --no-edit`) |
| `Git: push` | Pushes to the configured upstream |

Set the commit message in **Settings -> Plugins -> Git -> Commit message**
before running the commit command. Milly never auto-stages before commit,
never commits on save, and never runs Git without an explicit command
invocation. The `Git: status panel` output includes conflicts from porcelain
status; resolve them in your normal Git workflow.

## Safety and audit

- `aquilum-core::git` invokes the user's `git` executable with `-C <vault>`
  and no shell. Relative paths are validated against `..`, absolute paths and
  prefixes before reaching `-- <path>` arguments.
- The host capability is gated by the manifest `git` permission; safe-mode
  third-party packs must obtain an explicit dangerous-permission grant.
- Every call, including failures, appends a JSON line to the device-local
  `<app-data>/git-journal.jsonl` file (operation, repository root, success and
  a short detail). The journal is not stored in the vault.
- Remote commands run with `GIT_TERMINAL_PROMPT=0`; no credential UI is
  embedded in Milly.
- The panel never modifies source files; it only reads repository state and
  runs the explicit Git command selected by the user.

## Tests

- `cargo test -p aquilum-core --lib git`
- `cargo test -p milly-plugin-git`
- `cargo test -p milly-kernel --lib git_operations`
- `cargo test -p aquilum-native --lib git_panel_is_opt_in`

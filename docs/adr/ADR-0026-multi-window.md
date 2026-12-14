# ADR-0026: Multiple windows, one vault per window

**Status:** Accepted (session ids and `WindowHost` extraction done; window manager/map next)
**Date:** 2026-12-14

## Context

Milly currently has one `Host`, one `App`, one `Workspace` and one OS window.
Switching a vault replaces the root, tree, tabs, plugin host and theme. Users
want to view two vaults at the same time; Obsidian's model is one vault per
window, with multiple windows possible.

A single-window split view would require a much deeper UI refactor (two trees,
two editors, shared focus/command palette). Multi-window matches the existing
`App` boundary: one `App` already owns exactly one `Workspace`.

## Decision

- **One window = one vault.** No window contains tabs from two vaults.
- Multiple windows run in the same process, owned by a window manager:
  - each window has its own `App`, `RenderRoot`, `Window`, `Output`, pointer,
    IME and accessibility state;
  - each window has its own `PluginRuntime` for its vault;
  - the core (`Core`, settings, search service, history, sync) is shared or
    fanned out; a per-window `Core` against the same SQLite data dir is avoided.
- `Session` uses a real `window_id` (not the hard-coded `"main"`), so opening the
  same vault in two windows does not collide; `PANE_ID` stays for panes inside a
  window.
- Opening a vault:
  - if a window for that canonical vault is open, focus it;
  - otherwise create a window with that vault.
- Closing the last window exits the process.
- The existing single-window launch is the first window (id `"main"`).
- `--new-window` (and drag/drop/menus) can request a window; the second launch of
  the installed app talks to the first process through `instance.port` instead of
  starting a duplicate. The IPC payload must carry the vault/open path, not just
  "show".
- Desktop only for now; Android keeps one activity/window.
- Window geometry remains per-window in app data, keyed by window id.

## Migration slices

1. `Session`/`ui_state` accept a real `window_id` (done).
2. Extract `WindowHost` from `Host` (done; `Host { inner }`, all per-window
   methods/fields now on `WindowHost`). Next: a `Windows` collection keyed by
   `WindowId` and a second window.
3. Fan out core events/settings to every window; keep one `Core`.
4. Add "open vault in new window" and focus-existing-window behavior.
5. Extend the instance IPC to carry `--vault`/`--open` and focus the first
   process's new window.
6. Window state/hotkeys/menus; Android remains single-window.

## Consequences

- True side-by-side vaults without split-view complexity.
- Vault isolation is clear: one plugin host, theme and tree per window.
- More shared services need explicit ownership (events, settings, updater, MCP).
- Until the manager lands, separate processes with different `--data-dir` remain
  the only side-by-side workaround.

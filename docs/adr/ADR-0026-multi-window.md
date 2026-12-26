# ADR-0026: Multiple windows, one vault per window

**Status:** Accepted (window map, shared core, open-in-new-window and switcher done)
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
2. Extract `WindowHost` from `Host` (done).
3. `HashMap<WindowId, WindowHost>` with per-`WindowId` dispatch, last-window
   shutdown and window state keyed by id (done).
4. One shared `Core` + `EventHub` fan-out and a multi-root file watcher (done).
5. "Open in a new window" in the base menu, focusing an already open vault
   (done; desktop only).
6. Instance IPC carries `--vault`/`--open` and positional loose files (desktop
   file associations): a second launch focuses a window that already owns the
   note, opens a vault window, or creates a single-file window for loose files
   (done). macOS open-file events use the same request queue.
7. Per-window appearance: theme reads are scoped to the window whose events are
   being dispatched (done). Fonts/language remain process-global and are
   re-applied on focus.
8. Window affordances: `Ctrl/Cmd+Shift+N` opens the vault chooser; dropping a
   vault folder on a window opens it in its own window; panel layout and zoom are
   stored per window (`interface-<id>.json`). A process-wide window directory
   feeds the titlebar **Windows** menu and ``Ctrl/Cmd+` `` cycling (done). Next:
   native window tabs.

## Known interim limits

- Multi-window cloud sync (resolved 23.12.2026): every open window's enabled
  vault stays registered with the shared sync service and keeps its own sync
  records, scope, retry window and queue, so all open vaults sync in the
  background instead of only the focused one. Settings actions and large-file
  state remain scoped to the current window's vault.
- Theme reads are scoped per window (`theme::with_scope` while events, layout and
  paint run), so two vault themes no longer recolour each other. Fonts and the UI
  language are app-wide settings (not vault-profile fields), so they stay shared
  by design and are re-applied when a window takes focus.
- Panel layout and zoom are per window: the first window keeps `interface.json`,
  later windows start from it and save to `interface-<id>.json`.
- Metrics/trace dev flags describe the first window.

## Consequences

- True side-by-side vaults without split-view complexity.
- Vault isolation is clear: one plugin host, theme and tree per window.
- More shared services need explicit ownership (events, settings, updater, MCP).
- Separate processes remain a fallback for fully independent profiles: use
  named `--profile <name>` folders (ADR-0072) or an explicit `--data-dir`, but
  they are not needed for two vaults inside one profile.

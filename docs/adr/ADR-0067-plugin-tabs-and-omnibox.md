# ADR-0067: Plugin tabs and host omnibox (API v15)

**Status:** Implemented
**Date:** 2026-12-22

## Context

E2 needs a full **Today** plugin tab rather than only the fenced `today`
dashboard block from API v11: greeting/date, an omnibox, a today's-note card,
recent files and open tasks, all owned by the `today.panel` Lua pack and
reusing the existing `daily.open` command. Declarative `milly.view` bodies
(`Text`/`Button`/`Row`) are too narrow for a dashboard, while a modal command
`Scene` has no main-area tab, scrolling, persistent field focus or keyboard
omnibox.

The host must stay in charge of tab chrome, focus, scrolling and hit routing.
A plugin must not receive widgets or coordinates, and a new API capability must
keep old manifests loading.

## Decision

- `API_VERSION` becomes **15**. Older manifests (`api_version <= 15`) keep
  loading; no new permission is required.
- `TabId` is a typed id. `TabSpec { id, title, omnibox: Option<String> }`
  describes a renderable main-area tab; a non-`None` `omnibox` is the host
  input's placeholder. `TabNeeds { notes, tasks, links }` requests vault data
  and is gated by `vault_read`, like `BlockNeeds`.
- `Host::tabs()` returns `TabRegistrar`. `register(spec, needs, render)`
  installs a `TabRender`; the kernel stores it in `RendererRegistry` alongside
  block renderers so measurement, permissions and active plugin versions use
  the same path. `cancel(token)` removes the registration.
- `TabRenderRequest` carries the shared `RenderContext` (`width`, `font_size`,
  `measure`, `notes`, `tasks`, `links`, `today`, `hour`, `plugins`), the tab
  `id`/`title` and the current omnibox `query`. Lua `milly.tab(id, title, fn,
  options)` exposes the same fields as `ctx`, plus `ctx.query`; options are
  `notes`, `tasks`, `links` and `omnibox = "placeholder"`/`true`.
- `CommandResult` gains `tab: Option<TabId>` (`milly.command` returning
  `{ tab = "today" }` or `{ tab = { id = "today" } }`). Native opens or focuses
  the matching plugin tab via the existing command runner.
- Native adds `Content::PluginTab` and `Page::PluginTab`. The host page contains
  an optional native search field (the existing search box controls) and a
  scrollable embedded `PluginView` scene. The field keeps focus while only the
  body is re-rendered on query changes. Enter activates the first actionable
  scene hit (`open:`, `command:` or `task:`); Esc/clear resets the query.
- Embedded scenes have no modal card, close button, backdrop dismissal or Esc
  close. Hit kinds in plugin tabs are `open:<path>` (opens in a new tab so the
  plugin tab stays available), `task:<path>|<line>` (undoable task toggle using
  the existing editor path), `command:<id>` (runs a registered plugin command
  through the normal permission/availability/log path) and `refresh` (re-render
  the active scene). Clicks on `open:` from a modal plugin view keep the
  existing active-tab behavior.
- Plugin tabs are owned by the enabled plugin host: disabling/removing a pack
  closes its tabs and removes its commands. Tabs are not persisted in the
  session database; the command or ribbon button reopens them after restart.
  Shell tabs are vault-level, so `document_path`/`links` are empty for them.

## Consequences

- A Lua pack can provide a real tab dashboard with an omnibox and actions
  without native code per feature or access to widgets/processes.
- The external `today.panel` pack (`milly-extras` `c79f0ba`) moves to API v15
  and version 0.2.0: `milly.tab("today", ...)` with `notes`/`tasks` and an
  omnibox, `today.open` as a ribbon command returning `{ tab = "today" }`, a
  `command:daily.open` today card (no duplicate daily-note logic), filtered
  note results, `open:`/`task:`/`refresh` hits and the existing fenced
  `today`/`daily` dashboard mode.
- Plugin tabs are transient across restarts, and a tab renderer receives no
  active note links/document path; future active-note tabs can extend the
  context without changing the v15 contract.
- Tests cover API/tab request typing, kernel registration/cancel/render/query/
  needs gating and Lua command `tab` results, embedded scene hits and no modal
  close, native open/reuse/search/Enter/task-toggle/daily-card/disable flows,
  and extras validation/tooling plus a local kernel smoke of the real pack.

## Related

- ADR-0060 (tasks and scene hits), ADR-0062 (today/hour and modified_ms)
- ADR-0020 (view slots), ADR-0034 (safe extension points)
- `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`, `docs/PLUGIN-CATALOG.md`
- `milly-extras/plugins/today.panel`, `aquilum-app/native/src/app/plugin_tabs.rs`

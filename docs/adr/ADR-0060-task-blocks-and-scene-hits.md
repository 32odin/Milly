# ADR-0060: Task blocks and clickable scene hits (API v9)

**Status:** Implemented
**Date:** 2026-12-21

## Context

`milly-extras` can provide fenced-block renderers through the neutral `Scene`
API, but a Markdown task panel could not be implemented with API v8:

- block renderers could receive notes (frontmatter) or a Dataview result, but
  not the indexed Markdown tasks (`- [ ]` / `- [x]`) with their source paths
  and lines;
- Lua scenes had no way to declare clickable `Scene::hits`, and fenced-block
  scenes were not interactive at all;
- after toggling a task in another note, an already laid-out tasks fence had no
  cache stamp that would make it re-render with fresh data.

`docs/BACKLOG.md` explicitly requires a small core API extension with an ADR
before adding the `milly_extras` task panel.

## Decision

- `API_VERSION` becomes **9**. Older manifests (`api_version <= 9`) keep
  loading.
- `milly-api` adds `TaskEntry { path, title, line, done, text }` (1-based
  `line`, vault-relative `/` path). `RenderContext` carries `tasks: &[TaskEntry]`;
  `RenderRequest::tasks()` and `BaseViewRequest::tasks()` expose it.
- `BlockNeeds` adds `tasks: bool`. Like `notes`/`dataview`, the host enables it
  only when the plugin manifest declares `vault_read` at activation.
- `milly.block(language, fn [, options])` accepts `{ notes = true,
  dataview = true, tasks = true }`. Block and base-view contexts expose
  `ctx.tasks` (always an array, empty when not requested) and, when a Dataview
  result was provided, `ctx.dataview = { columns, rows, truncated, title? }`.
- `Scene::hits` can be supplied from Lua in the same list as the scene items:
  `scene = { { rect = ... }, hits = { { id = "...", x = 0, y = 0, w = 24,
  h = 24 } } }`. Existing item-only scenes are unchanged.
- Fenced-block scenes understand hit ids `task:<path>|<line>`. The editor maps
  them to the existing `Action::Task` -> `Request::ToggleTask` path, which
  applies the same undoable line edit as the built-in Dataview task list.
  Hit paths are resolved with the existing inside-vault path validation; paths
  outside the vault are ignored.
- Native fetches tasks for a block only when its renderer asks for them, using
  the indexed Dataview query `TASK WITHOUT ID` in the active scope, and maps the
  result through `milly_kernel::task_entries`. A block-render epoch in the
  embed cache makes tasks fences re-render after a Markdown change or a task
  toggle.
- Permission note: reading tasks is gated by `vault_read`. A task hit is a
  user click in host UI, handled by the host like the built-in Dataview task
  toggle; it does not grant the plugin any additional write API.

## Consequences

- External Lua packs can render interactive Markdown task panels while keeping
  the neutral `Scene` contract and theme tokens.
- Other renderer capabilities (`ctx.dataview` in Lua, scene hits) become
  available to packs without a second contract bump.
- `Scene` hit handling in fenced blocks currently supports task toggles only;
  other hit kinds remain specific to file-backed plugin views.
- All built-in plugins and tests are updated for the new `RenderContext` field
  and `BlockNeeds::tasks`; older manifests keep working.

## Related

- ADR-0025 (render context)
- ADR-0041 (active plugin versions)
- ADR-0042 (render context wrapper)
- ADR-0043 (cancellable subscriptions)
- `docs/BACKLOG.md` §10
- `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`

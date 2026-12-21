# ADR-0062: Local clock and note modification time (API v11)

**Status:** Implemented
**Date:** 2026-12-21

## Context

API v10 exposed indexed tasks, links and frontmatter to block renderers, but the
E2 `today` dashboard still lacked two pieces of host data:

- Lua's sandbox removes `os`, so a block cannot read the local date or hour for
  a greeting and "today's note" matching;
- `NoteEntry` carried path, title and frontmatter only, not a modification
  timestamp for a "recent files" list.

Both are read-only vault/clock facts with no new permissions beyond
`vault_read` for notes.

## Decision

- `API_VERSION` becomes **11**. Older manifests (`api_version <= 11`) keep
  loading.
- `RenderContext` adds `today: &str` (local date in `YYYY-MM-DD` form) and
  `hour: u8` (local hour `0..=23`). `RenderRequest`/`BaseViewRequest` expose
  `today()` and `hour()`; Lua block/base contexts get `ctx.today` and
  `ctx.hour`.
- `NoteEntry` adds `modified_ms: u64` (Unix epoch milliseconds; `0` when the
  file metadata has no usable timestamp). `milly_kernel::scan_notes` fills it
  from filesystem metadata and exposes it in Lua as `ctx.notes[].modified_ms`.
- Native computes `today`/`hour` once per block render using local time and
  passes them through `RenderInputs`. No new permission is needed for the
  clock; notes/tasks still require `vault_read` as before.
- The dashboard itself stays in `milly_extras` (`today.panel`): greeting,
  today's note card, recent notes and open tasks are assembled from
  `ctx.today`, `ctx.hour`, `ctx.notes` and `ctx.tasks`, using the existing
  `open:` and `task:` hit kinds. No command runner, omnibox or new write API is
  added by this slice.

## Consequences

- Lua packs can build date-aware dashboards without accessing system APIs or
  the network, and can sort notes by modification time.
- Note scans do one extra `metadata` call per Markdown file; the scan already
  walks the same files and reads their heads.
- Existing renderers and manifests stay compatible; tests constructing
  `NoteEntry`/`RenderContext` add the new fields.

## Related

- ADR-0060 (task blocks and scene hits, API v9)
- ADR-0061 (neighbor links and open hits, API v10)
- `docs/BACKLOG.md` §10, `docs/ROADMAP.md` §18.3 (E2)
- `docs/LUA-PLUGINS.md`, `docs/PLUGIN-CATALOG.md`

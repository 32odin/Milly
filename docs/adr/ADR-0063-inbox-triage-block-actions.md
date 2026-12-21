# ADR-0063: Inbox triage block actions (API v12)

**Status:** Implemented
**Date:** 2026-12-21

## Context

E3 (`Inbox` triage over `Inbox/`) needs a readable list, date/tag/status
metadata, link hints and user actions: tag, move/archive, capture a new note
and undo. API v10/v11 fenced-block hits only understood `task:` toggles and
`open:` navigation, so the `inbox.panel` pack could only render a read-only
overview.

Actions must remain plain Markdown edits through Milly's normal history,
link-rewrite and file-journal paths, must not require granting Lua packs
arbitrary vault write access, and must reject path escapes.

## Decision

- `API_VERSION` becomes **12**. Older manifests (`api_version <= 12`) keep
  loading.
- Fenced-block hit ids gain four host-handled kinds (the plugin only declares
  hit regions; the user click authorizes the action):
  - `move:<vault-relative-path>|<folder>` - move a Markdown note into a
    relative vault folder (created on demand), numbering collisions, rewriting
    links through `gate::rename`, recording a file-journal `Moved` step;
  - `tag:<vault-relative-path>|<tag>` - append an inline `#tag` line when the
    tag is not already present, recording a file-journal `Replaced` step;
  - `new:<folder>` - create a new note in the folder through the existing
    note-creation flow (revealed and ready for inline rename/typing);
  - `undo:inbox` - run the shared file-undo journal (moves and tag edits).
- `aquilum-core::inbox` owns the pure validation/editing helpers:
  `normalize_tag`, `normalize_folder` and `tag_note` (duplicate detection with
  tag-character boundaries, spacing preserved).
- Native maps hits to editor requests (`InboxMove`, `InboxTag`, `InboxNew`,
  `InboxUndo`) and applies them synchronously through the existing file gate,
  history, watcher events and `files_undo` journal; invalid paths, folders and
  tags are rejected with a notice. No new plugin permission or Lua write API is
  added.
- The external `milly-extras` pack `inbox.panel` `0.2.0` renders action chips
  from `@tags`, `@folders`, `@archive`, `@capture` and `@undo` directives,
  while keeping its `vault_read` permission.

## Consequences

- Lua packs can build actionable triage/dashboard blocks without direct
  filesystem access; host validation and journaling stay centralized.
- Fenced-block hits now cover task toggles, note opens and inbox triage
  actions. Arbitrary plugin-defined write actions still require a future
  explicit contract.
- Existing renderers and older manifests keep working; tests constructing
  `Action`/`Request` add the new variants where matched exhaustively.

## Related

- ADR-0060 (task blocks and scene hits, API v9)
- ADR-0061 (neighbor links and open hits, API v10)
- ADR-0062 (today clock and note mtime, API v11)
- `docs/ROADMAP.md` §18.3 (E3), `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`
- `milly-extras/plugins/inbox.panel/README.md`

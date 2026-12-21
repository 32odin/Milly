# ADR-0061: Active-note links and open hits (API v10)

**Status:** Implemented
**Date:** 2026-12-21

## Context

API v9 gave Lua block renderers indexed tasks, Dataview results and clickable
task hits, which covered the `tasks.panel` pack. The E10 roadmap item
("граф-«соседство» и типизированные связи") needs the active note's incoming
and outgoing links, its vault-relative document path for grouping/filters, and
a way for a fenced block to open a linked note on click. API v9 had none of
these: render contexts carried notes frontmatter but no link graph, and fenced
block hits only understood `task:` toggles.

## Decision

- `API_VERSION` becomes **10**. Older manifests (`api_version <= 10`) keep
  loading.
- `milly-api` adds `LinkDirection` (`Incoming`/`Outgoing`) and
  `LinkEntry { direction, path: Option<String>, title, target }`:
  - `path` is vault-relative with `/` separators when resolved; unresolved
    outgoing targets keep `path: None` and their raw `target`;
  - incoming backlinks have an empty `target`.
- `RenderContext` adds `document_path: Option<&str>` and `links: &[LinkEntry]`.
  `RenderRequest`/`BaseViewRequest` expose `document_path()` and `links()`.
  `BlockNeeds` adds `links: bool`, enabled only when the manifest declares
  `vault_read` at activation.
- Lua `milly.block(language, fn [, options])` accepts `links = true`. Block and
  base-view contexts expose `ctx.document_path` (when the active document has a
  saved path) and `ctx.links` as `{ direction, path?, title, target }` entries.
- Native fetches `Core::backlinks` and `SearchService::outgoing_links` for the
  active document only when the block asks for links and maps them through
  `milly_kernel::neighbor_links`. The existing embed block epoch invalidates
  link blocks when Markdown or link state changes.
- Fenced-block hit ids add `open:<vault-relative-path>` mapped to the existing
  `Action::Link` -> `Request::Open` (wiki resolution) path. Absolute and
  parent-escaping paths are ignored; other hit kinds still belong to
  file-backed plugin views.
- Link data stays read-only. Typed roles (`parent`/`child`/`reference`) and
  source-type chips are derived by Lua packs from `ctx.notes` frontmatter (for
  example `parent`, `children`, `type`) and link direction; no new write API or
  permission is added.

## Consequences

- External Lua packs can render compact note-neighborhood panels with typed
  link roles and clickable rows without exposing the whole vault graph.
- `ctx.document_path` and `ctx.links` are also available to custom Base views;
  existing renderers and older manifests keep working.
- Fenced-block interactivity now covers task toggles and note opens; opening
  arbitrary URLs from fenced scenes remains intentionally unsupported.

## Related

- ADR-0060 (task blocks and scene hits, API v9)
- ADR-0041 (active plugin versions)
- ADR-0042 (render context wrapper)
- `docs/BACKLOG.md` §10, `docs/ROADMAP.md` §18.3 (E10)
- `docs/LUA-PLUGINS.md`, `docs/PLUGIN-UI.md`

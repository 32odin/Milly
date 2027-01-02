# ADR-0076: Event origin/cause and deferred plugin effects (API v19)

**Status:** Implemented
**Date:** 2027-01-03

## Context

Plugin event handlers can declare `EventResult` actions (message, open,
insert, replace, view update). The kernel applied each result immediately and
native opened documents/edited notes while still flushing the triggering
event. An open handler that opens another note therefore dispatched nested
`note_opened` events synchronously, and a `note_saved` handler that edits
relied on a single `quiet_save_event` flag to avoid an infinite save loop.
Events carried no metadata about who caused them, so the log could not explain
a cascade and the host had no generic way to stop one.

## Decision

- `API_VERSION` becomes **19**. Older manifests still load.
- `Event` gains `origin: EventOrigin` and `cause: Option<EventCause>`:
  - `EventOrigin` is `App`, `Watcher` or `Plugin`; `as_str()` returns the
    lowercase name used by logs and Lua.
  - `EventCause` records the causing event's `kind`, `path`, cascade `depth`
    and an optional `parent` box, so the whole chain is available.
  - `Event::new(kind)` builds an app-origin event; `with_path`, `with_from`,
    `with_origin` and `caused_by(&parent)` set envelope fields. `caused_by`
    marks the event `Plugin` and links the parent chain.
- Kernel event dispatch:
  - runs observation handlers first, invokes all action handlers and collects
    their results, restores subscriptions, and only then applies results, so
    no callback observes another handler's mutation;
  - rejects a re-entrant `emit_event` during dispatch with a warning;
  - drops a follow-up event when its cause chain already contains the same
    `(kind, path)` (cycle) or reaches `depth >= 8`, logging a warning.
- Native event pipeline (`PluginEventState`):
  - queued events are drained one at a time; actions are applied only after
    dispatch, and events emitted while applying actions are queued instead of
    dispatched synchronously;
  - events emitted during action application inherit `caused_by` the active
    event; asynchronous document opens carry the parent through `open_at` and
    `emit_note_opened_events`; plugin edits remember the parent for the next
    `NoteSaved`;
  - `quiet_save_event` is removed: a save loop is stopped by the generic
    cause-chain check and reported in the log;
  - `WorkspaceChanged` from watcher paths uses `EventOrigin::Watcher`; startup
    emits before the root exists are deferred and flushed on the next wake.
- Lua event tables expose `origin` and, for follow-ups, `cause = { kind, path,
  depth }`. Log labels keep the existing `event NoteOpened: path` shape and
  append `[origin=...; cause=Kind@depth]` only for non-default metadata.

## Consequences

- A plugin can see whether an event came from the app, the watcher or another
  handler's action, and diagnose cascades from the host log.
- Opening chains and save handlers terminate deterministically instead of
  recursing; existing handlers keep their behavior for the first event.
- Event struct literals in plugins must be built with `Event::new`/builders (or
  carry the new fields), hence the API version bump.

## Related

- [ADR-0028](ADR-0028-mutating-events.md) - mutating plugin event results.
- `aquilum-app/api/src/lib.rs`, `aquilum-app/kernel/src/{lib,event,lua}.rs`,
  `aquilum-app/native/src/app/{mod,plugins,core_events,lifecycle,init}.rs`,
  `aquilum-app/native/src/app/tabs/{open,reading}.rs`, `docs/LUA-PLUGINS.md`.

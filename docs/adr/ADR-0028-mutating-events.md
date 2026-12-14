# ADR-0028: Mutating plugin events

**Status:** Accepted
**Date:** 2026-12-14

## Context

`EventBus::subscribe` is observation-only: a handler receives `Event { kind,
path }` and cannot change the host. Lua packs use it to keep counters and
update their own state for later commands. The platform still lacks the
common case where a pack reacts to a note being opened or saved by adding text,
opening a document or updating a status view.

The command path already has a safe pattern: a command returns a declarative
`CommandResult`/Lua action table, and native applies queued editor/document
actions after the callback. Events should use the same shape instead of giving
plugins a live `Host` or widget references.

## Decision

- Add `EventResult` with optional `message`, `open`, `insert`, `replace`
  (`EventReplace { start, end, text }`) and `view_update`
  (`EventViewUpdate { id, body }`).
- Add `EventBus::subscribe_actions(kind, permissions, handler)`, where
  `EventActionHandler = FnMut(&Event) -> EventResult`. The default implementation
  delegates to `subscribe` and drops the result, so existing hosts compile.
- `KernelHost::emit` runs observation handlers first, then takes the action
  handlers for the kind, applies their results, and restores the handlers.
  Results are queued through the existing `EditorQueue`, `DocumentQueue` and
  `ViewRegistry`; native applies editor/document actions after the event.
- `insert`/`replace` require `vault_write` from the subscribing manifest.
  Message, open and view update do not need a write permission.
- Lua `milly.event(kind, fn)` callbacks may return the same action table. Pack
  assets/permissions come from the existing manifest rules.
- `note_saved` edits are allowed. After native applies an edit from a save event
  it suppresses the next save event, so an unconditional insert cannot loop.
- Event messages are exposed through `KernelHost::take_notices`; native reports
  them immediately. Native also flushes queued event actions once per core wake
  or idle tick so a startup `WorkspaceChanged` handler runs after the root
  exists.

`API_VERSION` stays 1: the addition is backward compatible and all new trait
methods have defaults.

## Consequences

- Packs can template an opened note, normalize a note after save, open a related
  document or refresh a status view without touching native widgets.
- Rust plugins can opt into actions with `subscribe_actions`; observation-only
  subscriptions keep their existing behavior.
- The event callback still cannot call arbitrary `Host` methods; it declares
  actions, which keeps permissions and application order in one place.
- `replace` uses `start`/`stop` in Lua because `end` is a reserved word. The
  host also accepts `["end"]` for older scripts.

## Related

- [ADR-0004](ADR-0004-api-v0-events-settings-permissions.md) - events and
  permissions.
- [ADR-0019](ADR-0019-editor-range-edit.md) - byte-range editor edits.
- [LUA-PLUGINS.md](../LUA-PLUGINS.md) - the Lua event result table.

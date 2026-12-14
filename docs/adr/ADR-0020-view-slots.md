# ADR-0020: View slots and declarative views (v0 contract)

**Status:** Accepted (v0 contract; native rendering next)
**Date:** 2026-12-14

## Context

Plugins need to show small UI (speech capsule, floating buttons) without touching
Masonry or raw coordinates. The full UI slice is large, so this ADR fixes the data
contract first; native rendering and hit routing land in the next slice.

## Decision (v0)

- `Host::views() -> Option<&mut dyn ViewRegistrar>`.
- Fixed slots: `Slot { Overlay, Toolbar, NoteHeader, Statusbar, Panel }`.
- `Placement { Start, End }` inside a slot.
- Declarative `ViewBody { Text(String), Button { id, label }, Row(Vec<ViewBody>) }`.
- `View { id, slot, placement, body }` — the runtime type (distinct from the
  manifest's `ViewSpec` used by `[[views]]`).
- `ViewRegistrar::register(view)` (register or replace by id) and
  `update(id, body)` (push new state). The plugin owns the state; the host
  redraws.
- The kernel keeps a `ViewRegistry` queryable per slot;
  `KernelHost::view_registry` exposes it to the native layer.

## Deferred (next slice)

- Native rendering of each slot and the declarative elements (focus, theme,
  accessibility).
- Hit routing: clicks become a structured `ViewEvent { view, hit, kind }`
  delivered to plugin subscribers, never raw coordinates.
- The speech capsule built on the `Overlay` / `NoteHeader` slots.

## Consequences

- Additive contract; `API_VERSION` stays `0`; no rendering changes yet.
- The manifest `ViewSpec` (`[[views]]`) stays a declarative declaration; the
  runtime registered type is `View`.

## Related

- ADR-0018 (speech events), ADR-0019 (editor range edit), ADR-0021 (documents).

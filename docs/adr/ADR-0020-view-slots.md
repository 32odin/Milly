# ADR-0020: View slots and declarative views (v0 contract)

**Status:** Accepted (contract, native `Statusbar`/`Overlay`, hits)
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

## Status

- Done: the `Statusbar` and `Overlay` slots render `Text`/`Button`/`Row`, and
  button clicks are routed as `ViewEvent { view, hit, kind }` to subscribers
  (never coordinates). The native speech capsule already provides the overlay
  UX; plugins can register their own overlays on the same slot.
- Remaining: `NoteHeader`/`Toolbar`/`Panel`, and focus/accessibility for
  declarative elements.

## Consequences

- Additive contract; `API_VERSION` stays `0`; no rendering changes yet.
- The manifest `ViewSpec` (`[[views]]`) stays a declarative declaration; the
  runtime registered type is `View`.

## Related

- ADR-0018 (speech events), ADR-0019 (editor range edit), ADR-0021 (documents).

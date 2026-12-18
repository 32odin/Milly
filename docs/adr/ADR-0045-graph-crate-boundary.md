# ADR-0045: Pure graph crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/graph` held graph logic mixed with one host operation: reading a
binary snapshot from `aquilum-core`. Graph construction, spatial queries,
camera motion, node metrics, row culling and software rasterization are pure
and independent of Masonry, theme tokens, i18n and host services.

Leaving them in `aquilum-native` keeps the monolith large, makes the logic
slower to compile and test, and hides the fact that these are reusable
presentation-independent graph primitives. Moving the `aquilum-core` bridge
into a new crate would instead create an unnecessary dependency from a pure
crate to the upstream engine.

## Decision

- Add a pure `milly-graph` crate under `aquilum-app/graph` at the bottom of
  the layer map alongside `milly-content`.
- It may depend only on `std` and `rayon` (for parallel raster bands). It must
  not depend on `aquilum-core`, `milly-kernel`, `milly-export`,
  `milly-plugin-system`, plugins, Masonry, winit, vello or `aquilum-native`.
- The crate owns `Graph`, `Grid`, `Bounds`, `Range`, `Snapshot`, camera
  motion, node metrics, row culling and the RGBA software rasterizer. Snapshot
  decoding is exposed as `Snapshot::decode` / `Snapshot::into_graph`.
- `aquilum-native` depends on `milly-graph` and keeps a thin
  `native/src/graph.rs` adapter: it calls `Core::search::render_graph`, decodes
  the bytes and re-exports the crate so existing `crate::graph::*` paths stay
  source-compatible.
- Widgets, theme tokens, font layout, input handling, i18n and graph settings
  stay in `native/src/ui/graph` and `native/src/app/graph_page`.
- `aquilum-health` classifies `milly-graph` as a pure leaf crate, scans its
  sources, and rejects host/UI imports under `graph/`.

## Consequences

- Native keeps its shallow core adapter and UI code; graph math, queries and
  rasterization can be tested in isolation in seconds.
- No plugin API or `API_VERSION` change is involved.
- The workspace gains one member with no new external dependencies
  (`rayon` is already in the lockfile and used by `native`).
- Future native pure-module extractions follow the same pattern: new crate
  beside `native`, thin adapter and re-export in `native`.

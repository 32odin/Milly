# milly-graph

Pure, host-independent graph primitives for Milly's note graph.

## Responsibilities

- Decode the little-endian snapshot produced by `aquilum-core` (`Snapshot`).
- Build the queryable `Graph`: adjacency, bounds/time ranges, spatial grid,
  y-ordered rows and title derivation.
- Spatial queries (`pick`, `visit_area`, `levels`), camera fit/glide/zoom
  motion, node metrics and background-tone helpers.
- Software rasterization of edges, discs and icon sprites into RGBA bands.

## Boundaries

- Dependencies: `std` and `rayon` only. The crate must not depend on
  `aquilum-core`, `milly-kernel`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or the native host.
- The host bridge that reads a snapshot from `aquilum-core` lives in
  `native/src/graph.rs`; `native` re-exports this crate so existing paths stay
  source-compatible.
- Widgets, theme tokens, font layout, input handling, i18n and graph settings
  stay in `native/src/ui/graph` and `native/src/app/graph_page`.
- No plugin API or persistence format change belongs here; snapshot decoding
  is a read-only compatibility layer over the bytes produced by `core`.

## Tests

```bash
cargo test -p milly-graph
```

The architecture gate (`aquilum-health`) classifies `milly-graph` as a pure
leaf crate and scans its sources together with the rest of the workspace.

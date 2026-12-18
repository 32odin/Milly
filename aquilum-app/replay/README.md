# milly-replay

Pure measurement summaries and deterministic replay scenarios for Milly's
performance checks.

## Responsibilities

- `stats`: `mean`, `percentiles` and `mb` helpers used by frame metrics,
  memory probes and the replay summary.
- `metrics`: `Metrics` (window creation/first-frame timings, frame/present
  counters, raster/frame averages and p95, JSON output) and the optional live
  FPS summary (`installed` feature removes it from install builds).
- `replay`: `Replay`/`Kind`/`Step` scheduler for deterministic scroll, fling,
  graph and focus scenarios, frame timestamp/work accumulation and JSON
  summary output.

## Boundaries

- Dependencies: `std` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, plugins, Masonry, winit, vello or `aquilum-native`.
- CLI argument parsing (`native/src/args.rs`), host event injection, scripts
  under `scripts/` and host-specific measurement wiring remain outside the
  crate; `native/src/{metrics,replay,stats}.rs` re-export it so existing paths
  stay source-compatible. `aquilum-native`'s `installed` feature forwards to
  `milly-replay/installed`.
- `replay` is only wired into non-installed native builds; the crate has no
  user-facing state or persistence in a vault.

## Tests

```bash
cargo test -p milly-replay
```

The architecture gate (`aquilum-health`) classifies `milly-replay` as a pure
leaf crate, scans its sources and rejects host/UI imports under `replay/`.

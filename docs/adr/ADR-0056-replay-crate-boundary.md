# ADR-0056: Replay and measurement crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/stats.rs` held generic summary helpers (`mean`, `percentiles`,
`mb`) used by frame metrics, the memory probe and the replay tool, while
`native/src/replay.rs` scheduled deterministic scroll/fling/graph/focus input
scenarios and wrote JSON summaries. Both depend only on `std`; only CLI parsing,
host event injection and measurement scripts connect them to the app.

Keeping them in `native` forced the replay tool and summary math to compile
with the whole UI host and made deterministic scenario timing hard to test in
isolation.

## Decision

- Add a pure `milly-replay` crate under `aquilum-app/replay` with two modules:
  - `stats`: `mean`, `percentiles`, `mb` (now available unconditionally);
  - `replay`: `Replay`, `Kind`, `Step`, `is_graph`, `step`, `wake`,
    `running`, `finished`, `frame` and `write` JSON summary.
- `native/src/stats.rs` and `native/src/replay.rs` become thin re-export
  adapters so `crate::stats::*` and `crate::replay::*` paths stay
  source-compatible; `native/src/args.rs`, host event injection, `metrics.rs`
  wiring and `scripts/` stay in `native`.
- The crate must not depend on `aquilum-core`, plugins, Masonry, winit, vello
  or `aquilum-native`; `aquilum-health` classifies it as a pure leaf crate
  and rejects host/UI imports under `replay/`.
- Unit tests cover summary math, focus replay progression/completion and JSON
  summary output.

## Consequences

- Replay scheduling and statistics are tested in isolation (3 tests) without
  the native UI; no plugin API or persistence format is involved.
- `native/src/replay.rs` remains gated by `cfg(not(feature = "installed"))`
  as before; the crate itself is always available in the workspace.
- The workspace gains one dependency-free member.

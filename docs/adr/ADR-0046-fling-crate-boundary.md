# ADR-0046: Pure fling crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/fling` held the pointer-trail sampler and fling curves used by both
touch scrolling and Windows touchpad inertia. The logic depends only on
`std::time::Instant` and two tuning constants, yet it lived inside
`aquilum-native` mixed with Masonry, input detection and Windows Direct
Manipulation code.

That made the inertia physics hard to test in isolation and forced every
change to recompile the native monolith. The Windows glide curve also compiled
only in the host tree, away from the shared spline and trail code.

## Decision

- Add a pure `milly-fling` crate under `aquilum-app/fling` at the bottom of the
  layer map alongside `milly-graph`.
- It may depend only on `std`. It must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- The crate owns `Trail` (sampling, coalescing, horizon trimming, prediction,
  velocity fitting, `release`), `Fling` (`spline`, `advance`) and the Windows
  glide curve, plus the fling friction and sample-gap tuning constants. Input
  gesture thresholds remain in `native/src/ui/keymap/gesture.rs`.
- `aquilum-native` depends on `milly-fling` and keeps `native/src/fling.rs` as
  a thin re-export adapter, so existing `crate::fling::*` imports stay
  source-compatible.
- Touch detection (`native/src/host/touch`), Windows Direct Manipulation
  (`native/src/touchpad`) and scroll routing stay in `native`.
- `aquilum-health` classifies `milly-fling` as a pure leaf crate, scans its
  sources, and rejects host/UI imports under `fling/`.

## Consequences

- Trail and fling physics are covered by 17 isolated unit tests, including the
  Windows glide tests on Windows; native touch tests still cover the full
  input path.
- No plugin API or `API_VERSION` change is involved.
- The workspace gains one dependency-free member.

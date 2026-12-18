# ADR-0053: Cover rasterizer in `milly-cover`

**Status:** Implemented
**Date:** 2026-12-18

## Context

After ADR-0052 moved the cover CSS model into `milly-cover`, the pattern
rasterizer (`native/src/cover/raster`: layer preparation, gradient/conic
sampling, tiling, cell rendering and scanline rasterization) still lived in
`native`. It depends only on the neutral CSS types and `std`, except for
calling `aquilum_core::threads` to choose worker count and lower thread
priority.

Keeping the rasterizer in `native` split one pattern pipeline across two
crates and left raster behavior untestable without the native host. Depending
on `aquilum_core` in `milly-cover` would violate its pure-leaf boundary.

## Decision

- Move `raster/{mod,prepare,shape}.rs` into `milly-cover::raster`, keeping the
  pure pipeline API: `tile`, `render`, `rasterize`, `Cell` and `expand`.
- Replace `aquilum_core::threads::count(Work::Background)` with the same cap
  computed locally from `std::thread::available_parallelism()` (at most two
  scoped workers); use `std::thread::scope` instead of the core thread helper
  and omit the low-priority call because `unsafe`/platform priority code is
  forbidden in the pure layer. Async cover jobs stay in low-priority native
  threads; raster workers run at normal priority alongside the caller.
- Keep the public API/signatures unchanged so the native adapter is a thin
  `native/src/cover/raster.rs` re-export; `native/src/cover/css.rs` is removed
  because raster now lives beside the CSS model in the crate.
- Async cover jobs, tile/image caches, comic/dreams/tunnel motion, pattern
  selection/suggestions and UI stay in `native/src/cover`.
- `milly-cover` remains dependency-free and pure; `aquilum-health` already
  scans `cover/` and rejects host/UI imports.

## Consequences

- CSS parsing and rasterization live in one pure crate with no dependency on
  `aquilum-core`, Masonry or host services; existing native cover tests still
  cover async jobs, motion and UI.
- Worker count and pixel math are unchanged; only worker priority is no longer
  explicitly lowered inside the pure rasterizer.
- No plugin API or persistence format change is involved.

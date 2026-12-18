# ADR-0057: Animated cover motion in `milly-cover`

**Status:** Implemented
**Date:** 2026-12-18

## Context

After the CSS model and pattern rasterizer moved into `milly-cover`
(ADR-0052/ADR-0053), the animated covers (`city`, `dreams`, `tunnel`) still
lived in `native/src/cover/motion`. They are pure pixel/geometry animation
with only three host links: the `city` PNG asset, the `Recent` cache from
`aquilum_core`, and `render::{over,in_canvas_order}` pixel helpers.

Keeping them in `native` left cover animation coupled to the UI host and
duplicated pixel blending/byte-order knowledge between render and motion.

## Decision

- Move `cover/motion/{mod,city,dreams,target,tunnel}.rs` into
  `milly-cover::motion`; move `native/assets/city-cover.png` to
  `cover/assets/city-cover.png`.
- Replace the single-entry `Recent` cache with a `Mutex<Option<Tile>>` keyed
  by scale; `forget_tile()` clears it the same way.
- Add `image.workspace = true` to `milly-cover` for decoding/resizing the city
  cover, and implement `over` plus `canvas_order(rgba, rgba8)` in the crate.
  Native `render::over` and `render::in_canvas_order` delegate to these
  helpers (passing whether `PIXEL_FORMAT` is RGBA8), removing the duplicate
  implementation.
- `native/src/cover/motion.rs` is a thin re-export adapter; `cover/mod.rs`
  re-exports `MotionPixels`, `MotionTarget`, `render_motion`, `motion_fps`
  and `forget_tile` as before. Async cover jobs, tile/image cache, pattern
  selection and UI stay in `native`.
- `aquilum-health` continues to classify `milly-cover` as a pure leaf crate
  (only `std`/`image` externally) and rejects host/UI imports under `cover/`.

## Consequences

- Pattern CSS, rasterization, pixel blending and animated motion now live in
  one focused crate; native cover tests still cover jobs, UI and animation
  integration.
- No plugin API or persistence format change is involved; `image` was already
  a locked workspace dependency.

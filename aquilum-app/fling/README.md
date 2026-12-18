# milly-fling

Pure fling and inertia physics for Milly's touch and touchpad scrolling.

## Responsibilities

- `Trail`: recent pointer samples with poll-coalescing, 40 ms horizon, velocity
  fitting and short-horizon position prediction.
- `Fling::spline`: Android-style spline fling, used for touch scrolling on every
  platform.
- `Trail::release` and the glide curve (Windows): touchpad inertia release from
  the exact lift time between samples, matching Windows' feel.
- `Fling::advance`: deterministic per-frame delta along the fling direction.

## Boundaries

- Dependencies: `std` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-plugin-system`, plugins, Masonry, winit, vello or the
  native host.
- Input detection (`native/src/host/touch`), Windows Direct Manipulation
  (`native/src/touchpad`) and scroll routing stay in `native`.
- The native adapter `native/src/fling.rs` re-exports this crate so existing
  `crate::fling::*` paths remain source-compatible.
- Tuning constants for fling physics (`friction`, sample gap) live here; input
  gesture thresholds stay in `native/src/ui/keymap/gesture.rs`.

## Tests

```bash
cargo test -p milly-fling
```

`glide` tests run on Windows, where the touchpad glide curve is compiled. The
architecture gate (`aquilum-health`) classifies `milly-fling` as a pure leaf
crate, scans its sources and rejects host/UI imports under `fling/`.

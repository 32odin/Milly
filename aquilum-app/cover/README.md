# milly-cover

Pure cover-pattern CSS parser and pattern model for Milly.

## Responsibilities

- `PATTERN_IDS`: the catalogue of built-in cover pattern ids.
- `CSS` / `patterns()`: the embedded pattern stylesheet (assets under
  `assets/patterns`) parsed once into neutral `css::Pattern` values.
- `css`: CSS `calc()` evaluator, hex/rgb/hsl color parser, linear/radial/conic
  gradient and background parser, pattern rule parser and the neutral
  `Background`, `Layer`, `Gradient`, `Kind`, `RadialSize`, `Extent`, `Stop`,
  `Val`, `Rgba` and `Pattern` types.
- `raster`: pattern tiling (`tile`), cell rendering (`render`), multithreaded
  scanline rasterizer capped at two scoped `std` workers (`rasterize`) and
  test/reference expansion (`expand`); rendering uses premultiplied RGBA and
  four-sample antialiasing per pixel.

- `motion`: animated cover covers (`city`, `dreams`, `tunnel`), target pixel
  rows and the shared premultiplied `over` / canvas byte-order helpers.
- Selection/rendering: `DEFAULT_PATTERN`, `pattern_id` (`pattern:`/legacy
  `builtin:` resolution), `random_pattern`, `centered`, `base_color` and
  `render_pattern`.

## Boundaries

- Dependencies: `std` and `image` (city PNG decode/resize). The crate must
  not depend on `aquilum-core`, `milly-kernel`, `milly-export`,
  `milly-plugin-system`, plugins, Masonry, winit, vello or `aquilum-native`.
- Async cover jobs, tile/image brush caches, ranked pattern suggestions
  (which use the host matcher), `Color` conversion and UI stay in
  `native/src/cover`.
- `native/src/cover/raster.rs` and `native/src/cover/motion.rs` re-export the
  rasterizer and motion so existing `crate::cover::*` paths stay
  source-compatible; native `render::{over,in_canvas_order}` delegate to the
  shared pixel helpers.
- No plugin API or persistence format changes are involved.

## Tests

```bash
cargo test -p milly-cover
```

The architecture gate (`aquilum-health`) classifies `milly-cover` as a pure
leaf crate, scans its sources and rejects host/UI imports under `cover/`.

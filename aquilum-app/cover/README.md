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

## Boundaries

- Dependencies: `std` only. The crate must not depend on `aquilum-core`,
  `milly-kernel`, `milly-export`, `milly-plugin-system`, plugins, Masonry,
  winit, vello or `aquilum-native`.
- Rasterization, tile caching, comic/dreams/tunnel motion, async cover jobs,
  pattern selection/suggestions and UI stay in `native/src/cover`;
  `native/src/cover/css.rs` re-exports this crate so existing
  `crate::cover::css::*` paths stay source-compatible.
- No plugin API or persistence format changes are involved.

## Tests

```bash
cargo test -p milly-cover
```

The architecture gate (`aquilum-health`) classifies `milly-cover` as a pure
leaf crate, scans its sources and rejects host/UI imports under `cover/`.

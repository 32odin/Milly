# ADR-0052: Cover CSS crate boundary

**Status:** Implemented
**Date:** 2026-12-18

## Context

`native/src/cover/css` parsed the embedded cover-pattern stylesheet into
neutral pattern models: CSS `calc()` values, colors, gradients, backgrounds,
rules and variables. The parser depends only on `std`, while its only host
links were the embedded pattern assets, the pattern id catalogue and tests
referring to `crate::cover::CSS` / `PATTERN_IDS`.

Keeping the parser inside `native` made the pattern catalogue and CSS model
tied to Masonry/UI compilation and made isolated parser tests slower. A new
pure crate can own the CSS model and embedded assets without depending on
`aquilum-core` or `native`.

## Decision

- Add a pure `milly-cover` crate under `aquilum-app/cover` with no external
  dependencies. It must not depend on `aquilum-core`, `milly-kernel`,
  `milly-export`, `milly-plugin-system`, plugins, Masonry, winit, vello or
  `aquilum-native`.
- The crate owns `PATTERN_IDS`, the embedded `CSS` stylesheet and the
  parsed-pattern once-cell (`patterns()`), plus `pub mod css` with the
  `calc()` evaluator, color parser, gradient/background/stylesheet parsers and
  neutral `Pattern`/`Background`/`Layer`/`Gradient`/`Kind`/`RadialSize`/
  `Extent`/`Stop`/`Val`/`Rgba` types. Pattern assets move to
  `cover/assets/patterns`.
- `aquilum-native` depends on `milly-cover`; `native/src/cover/mod.rs`
  re-exports `PATTERN_IDS` and uses `patterns()` from the crate, while
  `native/src/cover/css.rs` is a thin re-export adapter so existing
  `crate::cover::css::*` paths stay source-compatible.
- Rasterization/tile caching, comic/dreams/tunnel motion, async cover jobs,
  pattern selection/suggestions and UI stay in `native/src/cover`.
- `aquilum-health` classifies `milly-cover` as a pure leaf crate, scans its
  sources and rejects host/UI imports under `cover/`.

## Consequences

- Pattern CSS parsing and the full embedded stylesheet are tested in isolated
  unit tests; native cover tests still cover rasterization, animation and UI.
- No plugin API or persistence format change is involved.
- The workspace gains one dependency-free member.

# ADR-0074: Native Mermaid renderer without a built-in plugin

**Status:** Implemented
**Date:** 2026-12-26

## Context

Milly had two Mermaid renderers. The native renderer in
`native/src/ui/editor/embed/mermaid/` uses `mermaid-rs-renderer` for parsing
and its own layout, shapes, arrows, theme palette, cards, scroll and print
rendering. The built-in `milly.mermaid` Rust plugin called
`mermaid_rs_renderer::render()` for SVG and converted a minimal SVG subset to
`milly_api::Scene`. With the plugin enabled by default, it bypassed the native
renderer; the SVG adapter dropped CSS classes, markers/arrowheads, gradients,
dashes, path arcs and exact text metrics, so diagrams looked raw and dark/light
theme integration was inconsistent. Users also saw a confusing Mermaid plugin
toggle that did not affect diagram support.

External plugins distributed through `milly-extras` are Lua packs and cannot
host a Rust crate using a vendored rendering engine. Keeping a second renderer
in the main repository only to preserve the plugin path adds maintenance and
visual drift.

## Decision

- Mermaid fenced blocks are always rendered by the native renderer
  (`Lang::Mermaid -> Part::Mermaid -> embed::mermaid`), independent of plugin
  activation. `mermaid-rs-renderer` stays in `native/vendor` for parsing.
- Remove the built-in `milly.mermaid` plugin from the workspace, native
  dependencies, built-in manifests, `milly-plugin-system` and MCP built-in id
  lists, settings UI, icons and en/ru locale keys. Delete
  `aquilum-app/plugins/mermaid`.
- Legacy vault profiles that still list `milly.mermaid` in
  `plugins.enabled`/`plugins.disabled` remain readable; the unknown id is
  ignored and diagrams still render natively. No profile migration or error is
  required.
- Plugin block renderers remain for `milly.math`, `milly.dataview`, `bases`,
  `canvas` and Lua packs. Mermaid is a built-in document feature like tables
  or images, not a plugin.
- Do not copy the Rust plugin into `milly-extras`: that repository publishes
  validated Lua packs, themes and presets. The removed source remains
  available in Milly git history.

## Consequences

- One Mermaid rendering path with consistent theme, typography, arrowheads,
  layout checks, scroll and print behavior; removing the plugin no longer
  changes how diagrams look.
- The plugin hub shows only actual optional/built-in plugins, reducing user
  confusion.
- `Cargo.lock` and the workspace lose one internal crate; no public API or
  `API_VERSION` changes. The internal plugin id `milly.mermaid` is no longer
  reserved as a built-in.

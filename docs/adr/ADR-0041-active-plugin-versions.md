# ADR-0041: Active plugin versions for Bases requirements

**Status:** Accepted
**Date:** 2026-12-16

## Context

ADR-0023 introduced `.base` `requires` dependencies and a per-vault
`.milly/plugins.lock`, but the render request only carried active plugin ids.
The Bases plugin could therefore check that a required plugin was enabled, not
whether its version satisfied a constraint such as `>=0.2,<0.3`. A vault with an
older or newer renderer could silently draw a different base instead of
reporting the mismatch, and the lock drift check compared every registered
manifest rather than only plugins that actually activated.

## Decision

- `API_VERSION` is **6**. Older manifests (`api_version <= 6`) keep loading;
  all new data is additive to the render request contract.
- `milly-api` adds `ActivePlugin { id, version }`. `RenderRequest`,
  `BaseViewRequest` and `RenderContext` carry `&[ActivePlugin]` instead of a
  list of ids; `plugins()` returns the active set and `plugin(id)` finds one
  entry by id. The list is scoped to the active vault and contains only plugins
  that activated successfully, with the version from their manifest.
- Lua render contexts keep `ctx.plugins` as the array of active ids for
  compatibility and add `ctx.plugin_versions` (a map from id to version) for
  block renderers and base views.
- The Bases plugin evaluates `requires[].version` against the active plugin's
  version. Supported constraints are comma-separated comparators:
  `>=`, `>`, `<=`, `<`, `=`, `^`, `~`, a bare exact version, and `*` (any
  version). Missing components are zero (`0.2` equals `0.2.0`). A missing
  plugin, a version mismatch, or an invalid constraint renders an explicit
  notice instead of falling back to a table.
- `build_runtime` publishes only activated `(id, version)` pairs to renderers
  and compares `plugins.lock` against those active pairs; registered plugins
  that failed activation are reported as missing and cannot satisfy a base
  requirement.

## Consequences

- Bases can rely on a renderer version range and show a clear notice when the
  vault has an incompatible plugin version.
- The lock drift report reflects what is actually running, not merely what was
  installed.
- Plugins that only read active ids keep working: Rust plugins use
  `request.plugins().iter().map(|plugin| &plugin.id)` (or `request.plugin(id)`),
  and Lua `ctx.plugins` is unchanged.
- No new permissions or filesystem access are added to plugins.

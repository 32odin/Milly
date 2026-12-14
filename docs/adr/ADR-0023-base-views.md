# ADR-0023: Bases, plugin-provided views and dependencies

**Status:** Partially implemented (`requires` + active-plugin check; base view registry next)
**Date:** 2026-12-14

## Context

A `.base` file is YAML: filters, properties, sort/limit and one or more views. The
built-in `milly.bases` plugin renders the table view. Some bases need a view that
only another plugin can draw (calendar, timeline, map, kanban), and a base that
uses such a view must not silently look different on another device where that
plugin is missing.

Bases also have to look uniform across devices. That needs three things: the
same view definition, the same renderer version and the same theme tokens. The
vault profile (ADR-0022) provides the theme and the plugin set; this ADR adds the
missing view/dependency layer.

## Decision

### Base view registry

Add a UI-side registrar next to `RendererRegistrar`:

```rust
trait BaseViewRegistrar {
    fn register_base_view(&mut self, kind: String, render: BaseViewRender);
}
```

- A `.base` `views[].type` resolves to a registered base view. `table` stays a
  built-in fallback.
- The renderer receives the parsed base, notes and `RenderRequest`-style
  services (measure, theme tokens); it returns a `Scene` like a block renderer.
- Plugin-provided base views are ordinary compile-time/Lua UI plugins, so they
  work on desktop and mobile without DOM or native code loading.

### Dependencies

A base may declare its requirements:

```yaml
requires:
  - id: milly.calendar
    version: ">=0.2,<0.3"
views:
  - type: calendar
```

- The host resolves `requires` against the active plugin set before rendering.
- Missing plugin or a failed version check is an explicit scene: "Base requires
  `milly.calendar` 0.2" with the source still visible. It never silently falls
  back to a table that looks different from the author's intent.
- A vault-level `.milly/plugins.lock` records the exact plugin versions used by
  the vault. Different devices compare against the lock and report drift.
- `requires` is optional for the built-in table; only plugin views need it.

### Uniform appearance

- Base renderers use the vault theme tokens, never hard-coded colours.
- The table/base view uses the bundled base font (or a fixed font stack), not an
  arbitrary system font, so column widths and wrapping stay stable.
- View type + renderer version + theme id are part of the base's effective
  identity; changing any of them is a visible, reportable change.

## Deferred

- Obsidian Bases formula/summary parity.
- Running arbitrary Obsidian JavaScript view plugins; they need a compatibility
  layer, not direct execution.
- Per-base local overrides; vault profile and `.base` are the source of truth.

## Consequences

- A base can require a plugin and fail clearly instead of rendering differently.
- Home/work vaults can carry different base plugins through the same profile.
- Cross-device output is reproducible when the lock, theme and bundled font
  match; otherwise the difference is explicit.

## Related

- ADR-0022 (vault profile), ADR-0006 (plugin block renderers), ADR-0010/0011
  (Bases/Dataview).

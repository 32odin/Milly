# ADR-0042: Render context wrapper (API v7)

**Status:** Implemented
**Date:** 2026-12-16

## Context

ADR-0025 introduced `RenderContext<'a>` as the shared renderer service object,
but `RenderRequest` and `BaseViewRequest` kept both the individual fields
(`width`, `font_size`, `measure`, `notes`, `plugins`, `dataview`) and a
`context()` method that rebuilt the context from them. Every new renderer
capability had to be added in three places (context, both requests, both
accessor sets), and the two request types could drift.

The ADR-0025 decision explicitly reserved this follow-up for a planned API
version bump.

## Decision

- `RenderRequest` stores one `context: RenderContext<'a>` plus its block-specific
  fields (`language`, `body`) and `base_views`.
- `BaseViewRequest` stores one `context: RenderContext<'a>` plus its
  base-view-specific fields (`kind`, `body`).
- `RenderContext` is `Clone + Copy`; `context()` returns it by value and all
  existing accessors (`width()`, `font_size()`, `measure()`, `notes()`,
  `plugins()`, `plugin()`, `dataview()`, `base_views()`) delegate to the single
  stored context. Built-in plugins using accessors stay source-compatible.
- The duplicated request fields are removed; callers construct a `RenderContext`
  once (or derive one from `request.context()` for nested base views).
- `API_VERSION` bumps to 7 for the public struct field change. Older manifests
  keep loading because `Manifest::check` accepts `api_version <= API_VERSION`.

## Consequences

- Renderer capabilities are extended in one place (`RenderContext`).
- `RenderRequest` and `BaseViewRequest` can no longer drift apart.
- Source code constructing requests by field literal must use the `context`
  field; the kernel, built-in plugins and tests are migrated in this slice.

## Related

- ADR-0025 (render context and typed ids)
- ADR-0023 (base views)

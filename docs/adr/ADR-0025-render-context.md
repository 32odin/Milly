# ADR-0025: Render context and typed ids

**Status:** Implemented for API v1 (see ADR-0027); render-request fields folded into `RenderContext` in API v7 (ADR-0042)
**Date:** 2026-12-14

## Context

Renderers have grown several near-identical request shapes:

- `RenderRequest` (fenced block): language, body, width, font size, measure,
  notes, dataview, active plugins, base views.
- `BaseViewRequest`: kind, body, width, font size, measure, notes, plugins.

Every new capability adds a field to both. Plugin ids, command ids, view ids,
settings and base view kinds are strings; a typo is found late (runtime/compile
only at the call site).

## Decision

### One render context

Introduce a shared `RenderContext<'a>`:

```rust
pub struct RenderContext<'a> {
    pub width: f64,
    pub font_size: f32,
    pub measure: &'a dyn TextMeasure,
    pub notes: &'a [NoteEntry],
    pub plugins: &'a [String],
    pub base_views: &'a dyn BaseViewLookup,
    // capability flags rather than duplicate option fields
    pub dataview: Option<&'a DataviewResult>,
}
```

`RenderRequest` and `BaseViewRequest` become thin wrappers:

```rust
pub struct RenderRequest<'a> {
    pub language: &'a str,
    pub body: &'a str,
    pub context: RenderContext<'a>,
}
```

Accessors keep plugin code source-compatible where possible
(`request.width()` etc.); a breaking field migration bumps `API_VERSION` and is
recorded in an ADR.

### Typed ids

Newtypes in `milly-api`:

```rust
pub struct CommandId(Arc<str>);
pub struct ViewId(Arc<str>);
pub struct SettingKey(Arc<str>);
pub struct BaseViewKind(Arc<str>);
```

- `From<&str>`/`From<String>`, `AsRef<str>`, `Display`.
- Manifest/TOML stays `String` at the boundary; host registries use typed ids.
- `ViewEvent { view: ViewId, hit: String, kind }` and `CommandSpec.id: CommandId`
  are the target; migrate call sites in one API-versioned slice.

### Plugin lifecycle

Add `Plugin::deactivate(&mut self, host: &mut dyn Host)` (default no-op), called by
`PluginRegistry::deactivate` when a vault is switched or the runtime is replaced.
Subscriptions remain owned by each plugin registry; a full cancellable
`Subscription` implementation is a follow-up.

## Migration order

1. Add `RenderContext` and typed ids additively; tests (done).
2. Migrate `BaseViewRequest` first (few call sites): accessors added and all
   built-in base views/plugins use them (done).
3. Migrate `RenderRequest` and block plugins to the same accessors (done for the
   kernel and built-in plugins; fields stay source-compatible).
4. Migrate command/view/setting registries: the kernel registries key by
   `CommandId`/`ViewId`/`SettingKey`/`BaseViewKind`, and API v1 makes the public
   spec fields typed too (ADR-0027). Fields/manifests stay string-shaped at the
   TOML/Lua boundary.
5. `API_VERSION` is bumped to 1 for the field migration (ADR-0027). Manifests
   with version 0 keep loading.
6. Remove the duplicated request fields in favor of one stored `RenderContext`
   and bump `API_VERSION` to 7 (ADR-0042). Built-in plugins using accessors stay
   source-compatible; request constructors move to `context:`.

## Consequences

- One context to extend; no duplicate request fields.
- Typos in ids fail earlier and read better in code.
- A deliberate API-version bump is required for the field migration; no silent
  breakage for vault Lua packs (their API is already declarative).

## Related

- ADR-0002 (API v0), ADR-0020 (views), ADR-0023 (base views).

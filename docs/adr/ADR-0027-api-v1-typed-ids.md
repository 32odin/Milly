# ADR-0027: API v1 — typed ids in public specs

**Status:** Accepted
**Date:** 2026-12-14

## Context

ADR-0025 introduced typed ids (`CommandId`, `ViewId`, `SettingKey`,
`BaseViewKind`) and additive accessors. The host registries already key by them,
but the public spec fields (`CommandSpec::id`, `View::id`, `ViewEvent::view`,
`SettingSpec::key`, `ViewSpec`) remained strings. That leaves two ways to address
the same thing and lets typos reach runtime.

Removing the string fields is a breaking Rust API change, so it needs a deliberate
`API_VERSION` bump. Lua/TOML manifests stay declarative and strings at their
boundary, so they should not become painful to write.

## Decision

- `API_VERSION` becomes **1**.
- Public Rust specs use typed ids:
  - `CommandSpec.id: CommandId`
  - `ViewSpec.id: ViewId`, `ViewSpec.kind: BaseViewKind`
  - `View.id: ViewId`
  - `ViewEvent.view: ViewId`
  - `SettingSpec.key: SettingKey`
  - `BaseViewRequest.kind: &BaseViewKind`
- Traits use typed ids where they take one:
  - `ViewRegistrar::update(&ViewId, ViewBody)`
  - `BaseViewRegistrar::register_base_view(BaseViewKind, …)`
  - `BaseViewLookup::render_base_view(&BaseViewKind, …)`
- TOML/serde deserializes the newtypes as transparent strings, so manifests keep
  `id = "…"`, `kind = "…"`.
- Lua packs still call `milly.command("…")`, `milly.view("…")`, etc.; the host
  converts to typed ids.
- **Manifests with `api_version = 0` still load** (declarative compatibility).
  Foreign versions are rejected as before. Rust plugins compiled against API v0
  must be rebuilt, as with any ABI change.
- `KeybindingSpec.command` stays a string in the manifest; its accessor returns
  `CommandId`. Button/hit ids stay strings: they are view-local and not global
  identifiers.

## Consequences

- One id type per concept; registries and specs cannot disagree.
- `ViewEvent.view` clones an `Arc<str>` instead of a `String`; cheap.
- Manifest and Lua syntax is unchanged; only Rust implementors see the new types.
- `API_VERSION` changes require this ADR and a release note for plugin authors.

## Related

- ADR-0025 (render context and typed ids), ADR-0002 (API v0), ADR-0020 (views),
  ADR-0023 (base views).

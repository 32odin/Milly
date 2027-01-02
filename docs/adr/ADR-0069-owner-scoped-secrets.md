# ADR-0069: Owner-scoped plugin secrets (API v16)

**Status:** Implemented
**Date:** 2026-12-25

## Context

ADR-0031 made secrets app-wide and exposed the whole snapshot to every Lua
pack as `ctx.secrets`; `Host::secrets()` returned the same global registry to
Rust plugins. A command or availability check could therefore read secrets
that belong to another plugin or to a host feature such as
`milly.github.token`, even without a matching setting (security audit M-01).
Plugin settings already have an owner (`SettingsRegistry` keys are global and
the first registration keeps its owner) and secret settings are stored as
`secret:<key>` references.

## Decision

- `API_VERSION` becomes **16**. Older manifests (`api_version <= 16`) keep
  loading.
- Ownership of a secret is derived from the registered `secret = true`
  setting that declares its key. The plugin id that registered the setting
  owns that secret key; unregistered secrets (for example the host-only
  `milly.github.token`) belong to no plugin and are never exposed through
  `Host::secrets()`.
- `SecretRegistry` becomes owner-scoped: the kernel sets the current owner
  while a plugin command, availability check or activation runs, and
  `SecretsApi::get`, `contains` and `names` return only keys owned by that
  plugin. With no plugin owner the view is empty.
- Lua `ctx.secrets` mirrors the scoped view; `ctx.settings[key]` still
  resolves the pack's own secret settings. A missing, cleared or foreign
  secret is absent (`nil`).
- The encrypted native store remains a flat app-wide name -> value map
  (`<data-dir>/secrets.json`), so existing secret setting keys and stored
  values need no migration. The ownership map lives in the kernel's
  `SettingsRegistry` and is refreshed from registered settings.
- Native continues to own writing/removing secret values; plugins cannot
  change another plugin's secret settings via `SettingsApi`.

## Amendment (2027-01-02)

Deriving ownership from the declared key was not enough: a pack could declare
`milly.github.token`, or the key of a plugin that is absent from the open vault,
and become its first owner. The store therefore names a plugin secret
`<plugin id>/<key>` (`milly_kernel::secret_name`). Host secrets keep their plain
names and cannot match a plugin one. Secrets saved earlier under a plain key are
not handed to any plugin, since their owner is unknown: enter them once again.

## Consequences

- A third-party pack can read only secrets it declares itself, in both
  commands and `check` predicates; it cannot enumerate or read other packs'
  secrets or host tokens.
- Host features keep using the native secret store directly; built-in Rust
  plugins can register their own secret settings and receive the same scoped
  view.
- Existing secret settings keep working without renaming keys. A pack that
  relied on reading an undeclared secret by name must declare a secret setting
  for it.
- Tests cover two synthetic packs with different secrets and a host-only
  secret in both command and check contexts, plus registry scoping unit tests.

## Related

- [ADR-0031](ADR-0031-secret-storage.md) - app-level secret storage and
  secret settings (amended by this ADR).
- [ADR-0029](ADR-0029-plugin-settings.md) - persistent plugin settings.
- `aquilum-app/kernel/src/settings.rs`, `aquilum-app/kernel/src/lib.rs`,
  `aquilum-app/kernel/src/lua.rs`, `docs/LUA-PLUGINS.md`

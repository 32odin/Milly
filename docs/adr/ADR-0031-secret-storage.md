# ADR-0031: App-level secret storage and Secret settings

**Status:** Accepted (amended by [ADR-0069](ADR-0069-owner-scoped-secrets.md): API v16 scopes plugin access to their own secret settings)
**Date:** 2026-12-14

## Context

W7.53 made plugin settings declarative, but API keys and tokens still had to be
stored as plain `plugin-settings.json` text in the vault. That file is synced by
Syncthing and copied into rollback/update paths, so a token must never land
there. At the same time a pack still needs an ergonomic way to declare its
secret settings and read the value at command time.

## Decision

- `API_VERSION` becomes **3**. `Manifest::check` still accepts older manifests
  (`api_version <= expected`, so 0, 1, 2 and 3 load).
- `SettingSpec` gains `secret: bool` (default `false`). A secret setting keeps
  `SettingValue::Text` as its type, so no new setting-value variant is needed.
  The host stores only the stable reference `secret:<key>` for it; the actual
  value lives in the app-level secret store.
- Add `SecretsApi` and `Host::secrets()` with `get`, `contains` and `names`.
  Lua packs see the current values as `ctx.secrets[name]`; a secret setting is
  also resolved under `ctx.settings[key]`, and a missing or cleared secret is
  absent. `SettingsApi::is_secret` reports whether a key is a secret setting.
- Native owns `SecretStore` under the app data directory (never inside a
  vault): `<data_dir>/secrets.json` and `<data_dir>/secrets.key`. The store map
  is encrypted with a random 256-bit key using BLAKE3-derived keystream +
  authentication; each save uses a fresh random nonce and an atomic write.
- On Windows the store key is protected with the current user's DPAPI blob
  (`CryptProtectData`) before it is written. Platforms without a secure key
  backend report the store as unavailable and show an explicit warning in
  Settings and the log; they never fall back to plaintext. Additional native
  keychains can be added behind the same store API.
- Secret settings render as a masked `SecretField` (bullets only, plaintext is
  never put back into the UI) with **Save** and **Clear** buttons. The settings
  row shows a hint that the value is encrypted on this device and not synced
  with the vault. A warning row appears in the all-settings list when storage is
  unavailable.
- `KernelHost` keeps the decrypted secret snapshot in memory and implements
  `SecretsApi`; `replace_secrets` seeds it before activation and `set_secret`
  updates it live after Save/Clear. `plugin-settings.json` receives only the
  `secret:<key>` reference from `SettingsRegistry::persisted`.

## Consequences

- A plugin can use an API token/GitHub token without the value entering the
  vault, `plugin-settings.json`, the UI snapshot or the log.
- Secrets are app-wide and shared between vaults; clearing one removes it for
  every vault/plugin referencing that name, and missing secrets are simply
  absent at command time.
- Secret values are not synced with the vault; the encrypted store travels with
  the app data directory only and can be decrypted only by the same OS user on
  the same machine profile.
- Existing Rust plugins must be rebuilt for API v3 because `SettingSpec` gained
  a field; old manifests and Lua 3-argument `milly.setting` calls still load.

## Related

- [ADR-0029](ADR-0029-plugin-settings.md) - persistent plugin settings.
- [ADR-0030](ADR-0030-richer-plugin-settings.md) - richer declarative settings.
- [LUA-PLUGINS.md](../LUA-PLUGINS.md) - `milly.setting` secret usage.

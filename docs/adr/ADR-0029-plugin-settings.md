# ADR-0029: Persistent plugin settings and their UI

**Status:** Accepted
**Date:** 2026-12-14

## Context

`milly.setting(key, title, default)` registers a plugin option and commands read
it through `ctx.settings`. `SettingsRegistry` only kept values in memory: after a
restart every option returned to its default, and users had no way to change it.
The settings dialog exposed the plugin catalog but not plugin options.

## Decision

- `SettingsRegistry` stores each `SettingSpec` with its owning plugin. The owner
  is the plugin whose `activate` is running; `PluginRegistry::activate` sets it
  around the callback.
- Saved values are seeded before activation, so `register` uses the saved value
  and falls back to the spec default. The registry exposes a sorted
  `PluginSetting { plugin, key, title, value }` snapshot for the UI.
- Persistence is a vault file: `<vault>/.milly/plugin-settings.json`, mapping
  plugin id to key/value objects. It sits next to the packs, survives install,
  update and rollback, and travels with Syncthing. Package updates never touch it.
- Native writes the file only after a real change (`take_settings_changed`) and
  reports write errors without discarding the in-memory value.
- The settings UI adds a **Plugin settings** block inside Settings → Plugins:
  text settings use a committed field, numbers a numeric field and booleans a
  switch. The row's description shows `plugin · key`.
- A new `Setter::Plugin(index)` binds a row to the snapshot; `apply` verifies
  the owner before changing the value, so one plugin cannot edit another's
  options.
- Lua packs need no API change: `milly.setting` already registers the spec and
  `ctx.settings` reads the current value.

## Consequences

- Built-in plugins (for example `hello.last`) and Lua packs get a consistent
  settings experience without new UI panels or colors.
- The file is small and plain JSON; it can be inspected and synced.
- Plugin settings are per vault. A pack enabled in two vaults can have different
  values there.
- Renaming a plugin id or setting key starts from the default; old entries can
  stay in the file, and disabled plugins keep their values for when they return.

## Related

- [ADR-0004](ADR-0004-api-v0-events-settings-permissions.md) - settings API.
- [ADR-0024](ADR-0024-plugin-sources.md) - vault packs and portability.
- [LUA-PLUGINS.md](../LUA-PLUGINS.md) - `milly.setting` usage.

# ADR-0022: Vault-scoped profiles (themes and plugins)

**Status:** Accepted (theme selection + custom themes, plugin set, live reload)
**Date:** 2026-12-14

## Context

Syncthing (or any file sync) synchronises the user's vaults, not the Milly
installation. The app is installed separately on every device, while the same
vault can be opened on a desktop and a laptop. A home vault and a work vault also
need different themes and different plugins: the work vault should not load
speech/books, and the home vault should not load work-only integrations.

Storing this in the app data directory would make vaults share one plugin/theme
set and would not travel with Syncthing. Loading arbitrary native code from a
vault is unsafe and does not work on Android.

## Decision

- The profile lives inside the vault: `<vault>/.milly/vault.toml`.
- The app data directory keeps device-local state only (window, index, caches,
  update state, per-device UI). It is never required to open a vault.
- `.milly` is treated like `.obsidian`: hidden from the file tree and search, but
  read by the host.
- A profile has two sections:

```toml
[appearance]
theme = "light"      # light | dark | night | system
accent = "#e05a2b"

[plugins]
enabled = ["milly.bases", "milly.dataview"]
disabled = ["milly.hello"]
```

- An empty `enabled` list means "all built-ins except `disabled`". A non-empty
  list is an allowlist. `disabled` always wins.
- Opening or switching a vault reloads the profile and **rebuilds the plugin
  host** for that vault. Commands, views, subscriptions and settings do not leak
  between vaults.
- The profile only contains portable values: ids, names, colours and relative
  paths. No device id, absolute path or machine-specific setting.
- Writing is atomic (temp file + rename) and readers must ignore
  `*.sync-conflict-*` copies. A malformed profile reports an error and falls back
  to defaults; it never prevents the vault from opening.
- Obsidian data (`.obsidian/`) is read-only compatibility input. Milly does not
  write `workspace.json` or other device-specific Obsidian files.

## Why not load Obsidian plugins/native libraries directly?

- Obsidian community plugins are JavaScript against a DOM; Milly is a native
  Masonry UI, so they cannot run without a DOM compatibility layer.
- Native dylibs/`.so` from a vault are a code-execution risk, are
  platform-specific and do not work on mobile.
- The supported runtime extension format is a declarative manifest plus a
  sandboxed Lua script (later slice), or a compile-time built-in plugin.

## Consequences

- Home and work vaults are independent after a switch.
- A synced vault carries its theme and plugin selection to every device.
- Per-device UI state stays local, so Syncthing does not create
  `workspace.json` conflicts.
- Custom `theme.toml`, read-only Obsidian `theme.css` import, `plugins.lock` and
  Lua packs from `.milly/plugins/` are implemented. Richer Obsidian theme
  coverage (named colours, `var()` resolution) remains.
- Base dependencies (`requires`, pinned plugin versions) are covered by
  ADR-0023.

## Related

- ADR-0021 (documents/reader), ADR-0023 (base view plugins).

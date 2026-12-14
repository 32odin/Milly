# Lua plugin packs

A third-party plugin can live inside the vault:

```text
<vault>/.milly/plugins/demo/
  manifest.toml
  main.lua
```

The pack travels with Syncthing. Built-in plugins remain compiled into the app;
vault packs are loaded after them. A duplicate/broken pack is skipped and
reported, without blocking the rest of the vault.

## `manifest.toml`

```toml
id = "demo.lua"
name = "Lua demo"
version = "0.1.0"
api_version = 0
entry = "main.lua"
description = "Minimal vault pack"

[[commands]]
id = "demo.ping"
title = "Demo: ping"
```

`id` must be unique. The vault profile filters it through
`plugins.enabled`/`plugins.disabled`, exactly like a built-in.

## `main.lua`

```lua
milly.command("demo.ping", "Demo: ping", function(ctx)
  return {
    message = "pong: " .. (ctx.note_path or "no note")
  }
end)
```

Registration API currently exposed to a pack:

| Function | Meaning |
| --- | --- |
| `milly.command(id, title, fn)` | register a command |
| `milly.setting(key, title, default)` | register a string/number/bool setting |
| `milly.view(id, slot, placement, body)` | register a static view |
| `milly.log(text)` | write to the app log during activation |

Static view body:

```lua
milly.view("demo.view", "statusbar", "end", {
  row = {
    { text = "Lua" },
    { button = { id = "demo.poke", label = "Poke" } },
  },
})
```

Slots: `overlay`, `toolbar`, `note_header`, `statusbar`, `panel`. Placement:
`start` or `end`. Dynamic `milly.view_update` is not implemented yet.

## Command context

The callback receives a read-only table:

```lua
ctx.note_path   -- absolute path of the active note, or nil
ctx.document    -- nil, or { path, title, format, pages, position }
ctx.settings    -- table of this pack's registered settings
ctx.args        -- reserved for future argument support
ctx.command     -- opaque stable id
```

## Command result

Return a table with any of:

```lua
return {
  message = "done",              -- app log/toast
  open = "Folder/Note.md",      -- open a scope-relative document
  insert = "text",              -- insert at the current selection
  replace = {                    -- replace a byte range
    start = 10,
    end = 20,
    text = "replacement",
  },
}
```

The host applies these through the same queues as Rust plugins; Lua never
receives `Host`, Masonry widgets or raw coordinates.

## Sandbox

- `Lua::new()` loads the safe subset only.
- `os`, `io`, `package`, `debug`, `dofile`, `loadfile` and `require` are removed.
- A 16 MB memory limit is applied.
- A wall-clock watchdog checks every 100k instructions: 250 ms for activation,
  150 ms per command. A runaway loop becomes a Lua error instead of a frozen UI.
- No network, filesystem or vault-read API is exposed yet.

## Not implemented yet

- `milly.event`, base views, block renderers and dynamic view updates.
- Direct `VaultApi`/`EditorApi` calls; commands use the declarative result table.
- Signatures/hashes and server installation (`plugins.lock` already records the
  intended source/version).
- Hot reload of a changed `main.lua` (profile/theme/lock reload is live).

## Related

- [ADR-0024](adr/ADR-0024-plugin-sources.md) — built-in/vault/server sources.
- [VAULT-PROFILE.md](VAULT-PROFILE.md) — profile, theme and lock format.

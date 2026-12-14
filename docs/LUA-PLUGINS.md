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
| `milly.event(kind, fn)` | observe `note_opened` / `note_saved` / `workspace_changed` |
| `milly.base_view(kind, fn)` | provide a `.base` `views[].type` |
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

Events are observation-only for now:

```lua
local opened = 0
milly.event("note_opened", function(event)
  opened = opened + 1
end)

milly.command("demo.seen", "Demo: seen", function()
  return { message = tostring(opened) }
end)
```

The event table has `kind` and `path`. Event callbacks cannot call the host or
change the note yet; they can update Lua state for later commands.

A base view is a `views[].type`:

```lua
milly.base_view("calendar", function(ctx)
  return {
    title = "Calendar",
    lines = {
      "kind: " .. ctx.kind,
      "notes: " .. #ctx.notes,
    },
  }
end)
```

Base view context: `kind`, `body`, `width`, `font_size`, `notes` (each with
`path`, `title`, `fields`) and `plugins` (active ids). The returned table may
contain `title`, `text` and `lines`; the host turns those into a neutral `Scene`.
Arbitrary shapes/vectors from Lua are a later API.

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

- Events that call the host, block renderers and dynamic view updates.
- Arbitrary `Scene` shapes from Lua base views (text/lines only).
- Direct `VaultApi`/`EditorApi` calls; commands use the declarative result table.
- Signatures/hashes and server installation (`plugins.lock` already records the
  intended source/version).
- Hot reload of a changed `main.lua` (profile/theme/lock reload is live).

## Related

- [ADR-0024](adr/ADR-0024-plugin-sources.md) — built-in/vault/server sources.
- [VAULT-PROFILE.md](VAULT-PROFILE.md) — profile, theme and lock format.

# Lua plugin packs

A third-party plugin can live inside the vault:

```text
<vault>/.milly/plugins/demo/
  manifest.toml
  main.lua
  assets/          # optional images/fonts referenced by scenes
```

The pack travels with Syncthing. Built-in plugins remain compiled into the app;
vault packs are loaded after them. A duplicate/broken pack is skipped and
reported, without blocking the rest of the vault.

A portable `.millypack` is a ZIP archive containing `manifest.toml`,
`main.lua`, optional `assets/**`, and optional root metadata files
`signature.minisig` / `checksums.toml`. The installer unpacks it into the same
vault folder and swaps the whole folder atomically. In W7.55 the embedded
signature/checksum files are preserved but not verified; catalog verification
of the raw artifact remains the trust check.

## `manifest.toml`

```toml
id = "demo.lua"
name = "Lua demo"
version = "0.1.0"
api_version = 1
entry = "main.lua"
description = "Minimal vault pack"
author = "Milly"
repo = "https://github.com/example/demo"
homepage = "https://example.com/demo"
funding_url = "https://example.com/sponsor"

[[commands]]
id = "demo.ping"
title = "Demo: ping"
```

`id` must be unique. The vault profile filters it through
`plugins.enabled`/`plugins.disabled`, exactly like a built-in.

API version 4 adds the optional `author`, `repo`, `homepage` and `funding_url`
metadata fields. The legacy `repository` key is accepted as an alias for
`repo`; manifests without these fields still load.

API version 5 adds command placements: `ribbon = true` shows a title-bar
button for the command, `menus = ["note", "file"]` chooses context menus
(a manifest `[[commands]]` entry without `menus` stays in the note menu),
plus availability predicates, file/document events and `settings_changed`
(ADR-0034).

API version 6 exposes active plugin versions to renderers: `ctx.plugins` stays
the array of active ids and `ctx.plugin_versions` maps each active id to its
manifest version (ADR-0041). API version 7 folds the shared renderer fields
(width, font size, measure, notes, plugins, dataview) into one stored
`RenderContext` on `RenderRequest`/`BaseViewRequest` (ADR-0042); Lua table
contexts are unchanged. API version 9 adds indexed Markdown tasks to
`RenderContext`, Lua block needs (`notes`/`dataview`/`tasks`), `ctx.tasks`,
`ctx.dataview` and clickable scene `hits` (ADR-0060). API version 10 adds
active-note `document_path` and incoming/outgoing `links` (`BlockNeeds.links`,
Lua `links = true`, `ctx.document_path`, `ctx.links`) plus `open:` hits in
fenced blocks (ADR-0061). API version 11 adds local clock fields
(`ctx.today`, `ctx.hour` in block/base contexts) and `modified_ms` on
`ctx.notes` entries for date-aware dashboards (ADR-0062). Manifests with older
`api_version` values keep loading. API version 12 adds host-handled fenced
block hits for inbox triage: `move:<path>|<folder>`, `tag:<path>|<tag>`,
`new:<folder>` and `undo:inbox` (ADR-0063); API version 13 adds
`review:<path>|<again|hard|good|easy|1..4>` and `undo:fsrs` for FSRS flashcard
reviews (ADR-0064). API version 14 adds the dangerous `git` permission and
`Host::git()`/`GitApi` for explicit local Git operations (ADR-0065); Lua packs
still cannot run processes, so the built-in `milly.git` plugin is the consumer
of that capability. The Lua pack only declares hit regions and needs
`vault_read` for its blocks. API version 15 adds renderable main-area plugin
tabs (`milly.tab`, `TabSpec`/`TabNeeds`, `CommandResult::tab`) and a host
omnibox query (ADR-0067); API version 16 scopes `ctx.secrets` and
`Host::secrets()` to the pack's own secret settings (ADR-0069); API version 17
adds versioned `VaultApi` reads/writes (`read_versioned`, hash-checked
`write`, explicit `write_force`, ADR-0070); API version 18 adds command arguments from scene hits
`command:<id>|<arg>` exposed as `ctx.args.value` (ADR-0075); manifests with
older `api_version` values keep loading.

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
| `milly.command(id, title, fn [, options])` | register a command with optional `ribbon`, `menus` and `check` |
| `milly.setting(key, title, default [, options])` | register a string/number/bool setting with optional description, group, order, choices, show_if, range and secret |
| `milly.view(id, slot, placement, body)` | register a static view |
| `milly.tab(id, title, fn [, options])` | register a main-area plugin tab scene; optional `notes`, `tasks`, `links` needs and `omnibox = "placeholder"`/`true` |
| `milly.event(kind, fn)` | observe events and optionally return actions |
| `milly.base_view(kind, fn)` | provide a `.base` `views[].type` |
| `milly.block(language, fn [, options])` | render a fenced code block; optional `notes`, `dataview`, `tasks` and `links` needs |
| `milly.log(text)` | write to the app log during activation |

### Plugin tabs

`milly.tab` registers a scene rendered in a native main-area tab. A command or
ribbon button opens it by returning `{ tab = "today" }` (a table
`{ tab = { id = "today" } }` is accepted too):

```lua
milly.tab("today", "Today", function(ctx)
  return { scene = {
    { text = "Today " .. ctx.today .. " query=" .. (ctx.query or ""), x = 0, y = 0, size = 14 },
    hits = {
      { id = "command:daily.open", x = 0, y = 0, w = 200, h = 24 },
      { id = "refresh", x = 0, y = 28, w = 80, h = 20 },
    },
  } }
end, { notes = true, tasks = true, omnibox = "Search notes…" })

milly.command("today.open", "Today: open dashboard", function()
  return { tab = "today" }
end, { ribbon = true, menus = {} })
```

The tab callback gets the shared render context (`ctx.width`, `ctx.font_size`,
`ctx.today`, `ctx.hour`, `ctx.notes`, `ctx.tasks`, `ctx.links`,
`ctx.plugins`/`ctx.plugin_versions`) plus `ctx.id`, `ctx.title` and the omnibox
text in `ctx.query`. `notes`, `tasks` and `links` still require `vault_read`.
The returned table must contain a `scene`; put hits inside that scene table
(`scene.hits`). The host draws the optional omnibox above the scene, keeps the
field focused while the scene updates, scrolls the content and routes clicks:

- `open:<path>` opens the note in a new tab (the plugin tab stays open);
- `task:<path>|<line>` toggles the Markdown task through the undoable editor
  path and re-renders the tab;
- `command:<id>` runs the registered plugin command with its normal
  availability, permissions and feedback, then re-renders if the tab stays
  active;
- `refresh` re-renders the active scene.

Pressing `Enter` in the omnibox activates the first `open:`, `command:` or
`task:` hit; `Esc` or the clear button resets the query. Tabs are transient
across restarts and close when their plugin is disabled or removed. See
[`PLUGIN-UI.md`](PLUGIN-UI.md) for visual guidance.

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
`start` or `end`. Command results can update a static view with
`view_update = { id = "demo.view", body = { text = "…" } }`. For host layout,
scene limits and accepted colour tokens, see [`PLUGIN-UI.md`](PLUGIN-UI.md).

Events can observe and act. The callback receives `kind` and `path` and may
return a table with `message`, `open`, `insert`, `replace` (`start`, `stop`,
`text`) and `view_update`. The host applies the result after the callback
returns.

```lua
local opened = 0
milly.event("note_opened", function(event)
  opened = opened + 1
  if event.path and string.find(event.path, "Daily/", 1, true) then
    return { message = "Daily note opened", insert = "---\nstatus: draft\n---\n" }
  end
end)

milly.command("demo.seen", "Demo: seen", function()
  return { message = tostring(opened) }
end)
```

`insert` and `replace` require `vault_write` in the manifest; without it the
edit is ignored and a warning goes to the log. The same rule applies to
`insert`/`replace` returned by a command (see below). A `note_saved` handler
may edit as well: the host suppresses the save event caused by that edit, so a
handler that always inserts cannot loop forever.

The event table has `kind`, `path` and `from` (the old path for
`note_renamed`).

Event kinds: `note_opened`, `note_saved`, `workspace_changed`,
`note_created`, `note_renamed`, `note_deleted`, `active_document_changed`,
`settings_changed`. Dash forms (`note-created`) and `file_*` aliases are
accepted. `settings_changed` fires when `.milly/plugin-settings.json`
changes on disk outside the app (for example after sync): the host reloads
the saved values and emits the event; it carries no `path`.

Commands can declare where they appear and when they are available:

```lua
milly.command("demo.today", "Demo: today", function(ctx)
  return { open = "today.md" }
end, {
  ribbon = true,               -- title-bar button that runs the command
  menus = { "note", "file" },   -- context menus (default: { "note" })
  check = function(ctx)        -- checkCallback-style availability
    return ctx.note_path ~= nil
  end,
})
```

`check` receives the same context table as the command (`note_path`,
`document`, `settings`, `secrets`, `args`). An unavailable command is grayed
out in menus and the ribbon, and `run` refuses to execute it. Commands in
the file context menu run with the clicked path as `ctx.note_path`.

## Settings

`milly.setting(key, title, default)` registers a text, number or boolean option.
The current values appear in **Settings → Plugins** (the plugin detail page and
the flat **All plugin settings** list) and are stored in
`<vault>/.milly/plugin-settings.json`, so they survive plugin updates,
rollbacks and vault sync. A pack reads the current value from `ctx.settings`:

```lua
milly.setting("demo.greeting", "Greeting", "hi")
milly.command("demo.greet", "Demo: greet", function(ctx)
  return { message = ctx.settings["demo.greeting"] }
end)
```

An optional fourth table adds descriptions, grouping, ordering, a dropdown
choice list, number bounds and conditional visibility. Choice values stay
strings; labels are only for display. `show_if` hides the field in the settings
UI unless the referenced setting has the given typed value. The old
three-argument call stays valid.

```lua
milly.setting("demo.theme", "Theme", "light", {
  description = "Color scheme",
  group = "Appearance",
  order = 10,
  choices = {
    { value = "light", label = "Light" },
    { value = "dark", label = "Dark" },
  },
  show_if = { key = "demo.enabled", equals = true },
})

milly.setting("demo.count", "Count", 2, {
  group = "Limits",
  min = 1,
  max = 10,
})
```

Writes are validated against the declared type, choices and bounds; a rejected
write keeps the previous value and shows the error under the field. API version
2 adds these fields, while manifests with `api_version = 0` or `1` still load.

### Secrets

Pass `secret = true` to keep a text setting out of the vault. The setting is
stored in the app-level encrypted secret store (not synced with the vault),
while `.milly/plugin-settings.json` contains only the `secret:<key>` reference.
The settings UI shows a masked field with Save and Clear; the stored plaintext
never returns to the UI. A pack reads the current value by name from
`ctx.secrets` (or the same key in `ctx.settings`); a missing or cleared secret is
absent, so check for `nil`. Since API v16 `ctx.secrets` is owner-scoped: it
contains only keys of this pack's own `secret = true` settings (ADR-0069);
other packs' secrets and host-only secrets such as `milly.github.token` are
absent even if their names are known:

```lua
milly.setting("demo.token", "API token", "", { secret = true })
milly.command("demo.check", "Demo: check", function(ctx)
  local token = ctx.secrets["demo.token"]
  if not token then
    return { message = "token is not set" }
  end
  return { message = "token is ready" }
end)
```

The secret store is app-wide (shared by vaults), but plugin access is
owner-scoped since API v16 (ADR-0069). API version 3 adds secret settings and
`ctx.secrets`; older manifests and `api_version = 0/1/2` still load.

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
`path`, `title`, `fields`), `plugins` (active ids) and `plugin_versions` (map
from active plugin id to its manifest version). The returned table may contain
`title`, `text`, `lines` or a `scene` list; the host turns those into a neutral
`Scene`.

A fenced block renderer works the same way:

```lua
milly.block("demo", function(ctx)
  return { scene = {
    { text = "language: " .. ctx.language, x = 0, y = 0, size = 14 },
  } }
end)
```

Block context: `language`, `body`, `width`, `font_size`, `notes`, `tasks`,
`links`, `plugins`, `plugin_versions`, `document_path`, `today` (`YYYY-MM-DD`
local date), `hour` (`0..23`) and, when requested, `dataview`. The manifest needs no extra permission for a renderer unless it
reads notes, tasks, links or a Dataview query (`vault_read`). Register the
needs with the optional third argument:

```lua
milly.block("tasks", function(ctx)
  if #ctx.tasks == 0 then
    return {}
  end
  local task = ctx.tasks[1]
  return { scene = {
    { text = task.text, x = 24, y = 0, size = 14 },
    hits = {
      { id = "task:" .. task.path .. "|" .. task.line, x = 0, y = 0, w = 20, h = 20 },
    },
  } }
end, { tasks = true })
```

- `ctx.tasks` contains `{ path, title, line, done, text }` entries (1-based
  `line`, vault-relative `/` `path`) from the indexed Markdown tasks of the
  active scope; the host supplies them only when the manifest has
  `vault_read` and the block asks for `tasks = true`.
- `ctx.dataview` (when `dataview = true`) contains `{ title?, columns, rows,
  truncated }` from running the fence body as a Dataview query.
- Time limit: activation 250 ms, a callback 150 ms. It also covers coroutines,
  and `pcall`, `xpcall` and `coroutine.resume` cannot catch it: they raise it
  again. Metatables with `__gc` are refused, and a coroutine from
  `coroutine.wrap` is not closed after an error. Not covered: one long
  `string.find`-like call and a loop inside a `__close` method.
- Scene `hits` are declared next to the items as `{ id, x, y, w, h }`.
  Fenced-block scenes understand `task:<path>|<line>` (undoable task toggle)
  and `open:<vault-relative-path>` (open a vault note through wiki resolution).
  Absolute and parent-escaping open paths are ignored. Other hit kinds are
  handled by file-backed plugin views.
- `ctx.notes` entries also include `modified_ms` (Unix epoch milliseconds, `0`
  when unknown) so dashboards can sort recently edited files.
- `ctx.document_path` is the vault-relative path of the active saved document.
- With `links = true` (requires `vault_read`), `ctx.links` lists the active
  note's incoming and outgoing links as `{ direction, path?, title, target }`.
  `direction` is `"incoming"` or `"outgoing"`; `path` is vault-relative when
  resolved and absent for unresolved outgoing targets, where `target` carries
  the raw wiki target. Incoming entries have an empty `target`.

```lua
milly.block("neighbors", function(ctx)
  local row = ctx.links[1]
  if not row then
    return {}
  end
  return { scene = {
    { text = row.title, x = 0, y = 0, size = 14 },
    hits = row.path and { { id = "open:" .. row.path, x = 0, y = 0, w = 240, h = 24 } } or {},
  } }
end, { links = true })
```

A task hit is a user action handled by the host; a pack does not need to
expose any direct edit API. The `tasks` and `links` options still require
`vault_read` in the manifest to receive task/link data.

## Command context

The callback receives a read-only table:

```lua
ctx.note_path   -- absolute path of the active note, or nil
ctx.document    -- nil, or { path, title, format, pages, position }
ctx.settings    -- table of this pack's registered settings
ctx.args.value  -- string from a `command:<id>|<arg>` hit, or nil
ctx.command     -- opaque stable id
```

A scene hit `command:<id>|<arg>` runs the command with `ctx.args.value` set to
`<arg>` (plain UTF-8, e.g. `command:symbols.insert|😀`); a hit without `|`
leaves `ctx.args.value` as `nil`.

## Command result

Return a table with any of:

```lua
return {
  message = "done",              -- app log/toast
  open = "Folder/Note.md",      -- open a scope-relative document
  insert = "text",              -- insert at the current selection
  replace = {                    -- replace a byte range
    start = 10,
    stop = 20,
    text = "replacement",
  },
  scene = {                      -- neutral display list
    { rect = { x = 0, y = 0, w = 160, h = 40, fill = "#102030" } },
    { text = "Hello", x = 8, y = 8, size = 14, color = "text" },
    { line = { x1 = 0, y1 = 40, x2 = 160, y2 = 40, color = "border" } },
    { path = {
        segments = {
          { move = { 0, 0 } },
          { line = { 40, 0 } },
          { quad = { 60, 20, 40, 40 } },
          { cubic = { 20, 60, 0, 40, 0, 20 } },
          { close = true },
        },
        fill = "accent",
        stroke = "border",
        stroke_width = 2,
      } },
    { group = { x = 8, y = 8, scale = 0.5, items = {
        { text = "nested", x = 0, y = 0 },
      } } },
    { image = { src = "assets/logo.png", x = 8, y = 8, w = 32, h = 32 } },
    { glyphs = {
        font = "assets/Inter.ttf",
        size = 16,
        color = "#102030",
        items = {
          { id = 36, x = 0, y = 16 },
          { id = 37, x = 12, y = 16 },
        },
      } },
  },
  view_update = {                -- update a static view by id
    id = "demo.view",
    body = { text = "updated" },
  },
}
```

Scene items support `rect`, `text`, `line`, `path` (`move`/`line`/`quad`/
`cubic`/`close`, optional fill/stroke), `group` (`x`/`y`/`scale` or a 6-number
`matrix`, optional `clip`, nested `items`), `image` and raw `glyphs`. Colours are
`#rrggbb` or theme tokens (`text`, `text-muted`, `border`, `accent`, `surface`).

`image.src` is relative to the pack folder or a `data:` URI. Images scale to fit
their box and stay centred, so diagrams keep their proportions. `glyphs.font`
is a TTF/OTF font file inside the pack; glyph ids are font-specific and suit
advanced typesetting rather than ordinary text (use `text` for that). Pack assets
may not use absolute paths or `..` to escape the pack folder.

`insert` and `replace` require `vault_write` in the manifest; otherwise the
host drops the edit and logs a warning.

The host applies these through the same queues as Rust plugins; Lua never
receives `Host`, Masonry widgets or raw coordinates.

## Sandbox

- `Lua::new()` loads the safe subset only.
- `os`, `io`, `package`, `debug`, `dofile`, `loadfile` and `require` are removed.
- A 16 MB memory limit is applied.
- A wall-clock watchdog checks every 100k instructions: 250 ms for activation,
  150 ms per command. A runaway loop becomes a Lua error instead of a frozen UI.
- No network or general filesystem API is exposed yet; scenes can read assets
  inside their own pack only.

## Live reload

Saving files inside `<vault>/.milly/plugins/<id>/` (`main.lua`,
`manifest.toml` or pack assets) schedules a debounced rebuild of the plugin
host: it runs about 400 ms after the last write, so editors that write a
file in several steps do not cause a reload storm. Commands, views,
settings and events from all packs are registered again; saved settings in
`.milly/plugin-settings.json` are kept and open notes are untouched.

A syntax or activation error in one pack is shown on its page in
**Settings → Plugins** (health "Broken" plus the load error row) and in
the app log; the pack is skipped while the built-ins and the other packs
keep running. Fixing the file reloads it again.

## Developer folder

Settings → Plugins → **Developer pack folder** points at a local folder
that is either one Lua pack (`manifest.toml` inside) or a folder of packs,
like `.milly/plugins/`. Packs from there show the source "Developer folder"
(`PluginSource::Dev`) and are not written to `plugins.lock` and not cached.
A developer pack with the same id overrides the installed vault pack;
clearing the field brings the installed copy back. The same sandbox,
manifest permissions and vault `plugin-settings.json` storage apply, and a
developer pack cannot take a built-in id.

Vault pack files reload live (~400 ms debounce, see Live reload). A
developer folder outside the vault reloads when the folder value changes or
with **Reload plugins** in the same settings section.

## Not implemented yet

- Direct host access from event callbacks; events return declarative actions.
- Arbitrary `Scene` shapes beyond rect/text/line/path/group/image/glyphs.
- Direct `VaultApi`/`EditorApi` calls; commands use the declarative result table.
- Verification of signature/checksum files embedded *inside* a `.millypack`
  (catalog packages are verified at the artifact level and GitHub releases use
  a detached `<asset>.minisig`; internal metadata remains preserved-only).

## Related

- [ADR-0024](adr/ADR-0024-plugin-sources.md) - built-in/vault/server sources.
- [ADR-0028](adr/ADR-0028-mutating-events.md) - event actions and permissions.
- [ADR-0030](adr/ADR-0030-richer-plugin-settings.md) - richer declarative settings.
- [ADR-0031](adr/ADR-0031-secret-storage.md) - app-level secret storage.
- [ADR-0032](adr/ADR-0032-plugin-package-v2.md) - `.millypack` format and manifest metadata.
- [ADR-0033](adr/ADR-0033-github-plugin-source.md) - GitHub release source.
- [GITHUB-PLUGINS.md](GITHUB-PLUGINS.md) - installing and publishing releases.
- [VAULT-PROFILE.md](VAULT-PROFILE.md) - profile, theme and lock format.

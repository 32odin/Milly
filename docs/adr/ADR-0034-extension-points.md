# ADR-0034: Safe extension points (ribbon, menus, availability, events)

**Status:** Accepted
**Date:** 2026-12-15

## Context

W7.59 closes the most requested Obsidian-style capabilities that do not need
DOM/JS or weaken the sandbox: a declarative ribbon button that runs a command,
plugin commands in the note and file context menus, command availability
predicates (`checkCallback`-style), file/document events and an external
`settings_changed` event. Everything must keep the existing permission checks
and stay host-rendered.

## Decision

- `API_VERSION` is **5**. Older manifests (`api_version <= 5`) keep loading and
  all new manifest fields are optional with legacy defaults.
- `CommandSpec` gains `ribbon: bool` (default `false`) and
  `menus: Option<Vec<CommandMenu>>` (`"note"` / `"file"`). `menus = None` keeps
  the legacy placement in the note menu; `Some([])` places the command nowhere.
- `CommandRegistrar::register_checked(spec, check, run)` adds an availability
  predicate (`CommandCheck = FnMut(&mut dyn Host) -> bool`). The host evaluates
  it with the owning plugin's permissions and owner applied, both when listing
  menus/ribbon (to disable an item) and before running the command; a command
  whose predicate returns false is not run and returns an error from `run`.
  `KernelHost::available(id)` exposes the same check to native UI.
- Lua: `milly.command(id, title, fn [, options])` accepts `ribbon = true`,
  `menus = { "note", "file" }` and `check = function(ctx) ... return bool end`.
  The check callback receives the same context table as the command
  (`note_path`, `document`, `settings`, ...) and runs under the command budget.
- `EventKind` gains `NoteCreated`, `NoteRenamed`, `NoteDeleted`,
  `ActiveDocumentChanged` and `SettingsChanged`. `Event` gains `from` (the
  previous path for renames). Lua event names: `note_created`, `note_renamed`,
  `note_deleted`, `active_document_changed`, `settings_changed` (dash forms and
  `file_*` aliases are accepted). Event results keep the ADR-0028 permission
  rules (`insert`/`replace` require `vault_write`).
- Native UI: commands with `ribbon = true` render as buttons in the title bar
  and run the command directly; note and file context menus list plugin
  commands according to `menus`, disabling items whose availability predicate
  is false. File-menu commands run with the clicked path as the active note
  context (`ctx.note_path`).
- The watcher delivers `.milly/plugin-settings.json` changes; when the file on
  disk differs from the running host values (for example after sync), the host
  reloads saved settings and emits `settings_changed`. The app's own writes do
  not trigger a reload because the values match.
- No new slots are added; the fixed slot list stays
  `overlay/toolbar/note_header/statusbar/panel`.

## Consequences

- Packs can add a ribbon action, context-menu commands and availability checks
  without any DOM access; a command still runs only with its manifest
  permissions.
- Existing packs and built-in plugins keep working unchanged: `CommandSpec` has
  a `new(id, title)` constructor and Lua's 3-argument `milly.command` stays
  valid.
- UI emits `note_created`/`note_deleted` from watcher-visible note paths and
  `note_renamed` from core relocations; external renames may surface as a
  delete plus a create when the OS watcher reports two separate paths.

# Plugin platform roadmap

Short version of the plugin slices after W7.54 (secret storage). The order is
intentional: user-facing management first, then richer settings and secrets,
then package assets and GitHub as a source, then developer and extension polish.

Baseline already in place: vault packs (`.milly/plugins/<id>/`), built-in Rust
plugins, signed server catalog with cache/rollback and `plugins.lock`, Lua
command/setting/view/event/base_view/block API, declarative scenes, mutating
event actions (ADR-0028), persistent plugin settings (ADR-0029), the settings
plugin hub, richer declarative settings (ADR-0030) and app-level secret storage
(ADR-0031), plus the `.millypack` package format and manifest metadata
(ADR-0032) and the GitHub release source (ADR-0033).

## Order at a glance

| Slice | Task | Size | Depends on |
| --- | --- | --- | --- |
| W7.52 (done) | Plugin hub: installed list, per-plugin page, all-settings search | M | — |
| W7.53 (done) | Richer declarative settings | M | W7.52 |
| W7.54 (done) | Secret storage | M | W7.53 (Secret control) |
| W7.55 (done) | Package format v2: `.millypack` with assets + manifest metadata | M | — |
| W7.56 (done) | GitHub plugin source (releases, lock, cache, rollback) | L | W7.52, W7.55; W7.54 for private repos |
| W7.57 (done) | Update preview and plugin transparency: health, release notes, version/permissions diff and mandatory confirmation of new permissions | M | W7.56 |
| W7.58 (done) | Lua hot reload and local developer folder | M | W7.55 |
| W7.59 (done) | Safe extension points: ribbon/toolbar command buttons, note/file menu commands, availability checks, file/document events, settings_changed (API v5, ADR-0034) | M/L | — |

W7.57 is done: the plugin detail page shows a health row (active, disabled
or broken, plus rollback availability), GitHub release notes from the release
body, and GitHub updates show the version change and permissions diff. An
update that adds a permission opens a confirmation dialog before installing.

The catalog track is done (ADR-0035): conditional catalog refresh with
ETag/Last-Modified (delta updates), cached package reuse and the built-in
production minisign catalog key. The W7.58 local developer folder is done too: Settings → Plugins →
Developer pack folder loads one pack or a folder of packs as `PluginSource::Dev`.
The plugin roadmap is complete.

## W7.52 (done) — Plugin hub, per-plugin page and settings search

**Why.** Per-plugin pages make ownership clear ("where are this plugin's
settings"), while a flat searchable list answers the opposite question ("which
plugin owns this switch?"). Do both instead of adding one settings tab per
plugin to the sidebar.

**Tasks**

- Settings → Plugins: an **Installed plugins** list (built-ins + Lua packs)
  showing name, id, version, source and enabled state.
- Selecting a plugin opens a detail page in the existing settings detail pane:
  description, id, version, source/repo link, permissions, enable switch,
  settings, update/rollback actions and load errors.
- Add **All plugin settings**: a flat list of registered settings with
  `Plugin name · key` under each row and search by title, description and plugin
  name.
- Reuse the existing `SettingsRegistry`, `PluginSetting` and `Setter::Plugin`
  snapshot; no plugin-drawn UI and no new colors/panels.
- Built-ins and Lua packs use the same page.

**Done when**

- A plugin can be found by name, opened and configured from its page.
- Every setting can also be found from one searchable list with its owner shown.
- Existing Settings → Plugins catalog and cache rows keep working.

## W7.53 (done) — Richer declarative settings

**Why.** Text/number/switch is not enough for real packs; descriptions, choices
and grouping make host-rendered settings feel complete.

**Tasks**

- Extend `SettingSpec` / `milly.setting` with optional `description`, `group`,
  `order` and a `Select { choices }` control (dropdown/segmented as fits).
- Add validation result and a field error message; keep values typed as
  text/number/bool.
- Optional `depends_on` / `show_if` for showing a field only when another key
  has a given value.
- Update the settings page and all-settings search to show descriptions/groups.
- Keep old `milly.setting(key, title, default)` calls valid (defaults for new
  fields).

**Done when**

- A pack can declare a described, grouped enum setting and it renders in the
  same design system.
- Old manifests/scripts still activate unchanged.

## W7.54 (done) — Secret storage

**Why.** API keys and tokens must not land in vault-synced
`.milly/plugin-settings.json`.

**Tasks**

- App-level encrypted secret store (not in the vault), keyed by a stable name.
- OS-appropriate key handling; if no secure backend is available, show an
  explicit warning rather than silently writing plaintext.
- `Secret` setting control: masked field, save/clear, value never returned to
  the UI in plain text.
- Plugin API to reference a secret by name; document that secrets are app-wide,
  not vault-synced.
- Tests for round-trip, missing secret, removal and non-leakage into settings
  JSON/logs.

**Done when**

- A plugin can use an API token/GitHub token without it appearing in the vault.
- `plugin-settings.json` contains only the secret reference, never its value.

## W7.55 (done) — Package format v2 (`.millypack`) with assets and metadata

**Why.** The server package is currently `manifest + main_lua`; Lua scenes can
reference images/fonts, so a real install source must carry pack assets. GitHub
releases also need a single verifiable artifact.

**Tasks**

- Define a portable archive (`.millypack`, zip) containing `manifest.toml`,
  `main.lua`, `assets/**` and optional signature/checksum metadata.
- Keep reading old JSON packages (`manifest` + `main_lua`) and legacy vault
  folders.
- Extend manifest metadata with `author`, `repo`, `homepage`, `funding_url`
  (all optional; older manifests still load).
- Installer writes/extracts atomically, rejects absolute paths/`..` in archive
  entries, and keeps the package cache able to restore the full pack (including
  assets) on rollback.
- Check API compatibility (`api_version`) before install.

**Done when**

- A pack with an image/glyph asset installs from a `.millypack`, survives
  update/rollback and renders in a scene.
- Old JSON packages install exactly as before.

## W7.56 (done) — GitHub plugin source

**Why.** Users want to install Milly packs directly from a repository without
waiting for the central catalog. GitHub is a distribution source, not a trust
authority; the vault stays the source of truth.

**Tasks**

- Settings → Plugins → **Add from GitHub**: accept `owner/repo` or URL and show
  a confirmation with repo, latest compatible release/tag, manifest summary,
  permissions, asset SHA-256 and signature status.
- Use GitHub Releases (not an arbitrary branch): pick a `.millypack` asset,
  optionally verify a minisign signature, and record `source = "github"`, repo,
  tag, commit and asset SHA-256 in `plugins.lock`.
- Pick the newest release whose manifest `api_version` passes; if the newest is
  incompatible, offer an older compatible release (analog of Obsidian's
  `versions.json`, but driven by manifests in releases).
- Reuse the app-level cache, prune-to-two and rollback. No silent updates:
  Update is explicit and re-runs verification/confirmation.
- Handle API rate limits/caching; a token (from W7.54) is optional for public
  repos and required for private ones.
- Show source/trust level in the plugin page: signed catalog, GitHub release,
  local/vault pack.

**Done when**

- `owner/repo` installs a compatible pack, writes the vault pack and lock entry,
  and works offline afterwards.
- A newer release appears as an explicit Update; rollback still works.
- Editing a release asset tag or publishing a new release never changes an
  installed pack until the user confirms.

**Out of scope.** Running Obsidian JavaScript plugins (`main.js`), Node/Electron
APIs, arbitrary DOM/widget access and silent auto-updates.

## W7.57 — Update preview and plugin transparency

Done: the plugin detail page shows a health row (active, disabled or
broken, plus rollback availability) and GitHub release notes from the
release body. GitHub update previews show the old → new version and the
permissions diff; a newly added permission is highlighted and routes the
Update button through a confirmation dialog before installing.

**Why.** Installing from GitHub must show what changed, especially permissions,
and users need a clear place to enable/disable plugins and diagnose failures.

**Tasks**

- Detail page shows source, repo link, permissions, version, changelog/release
  notes and load errors.
- Update confirmation shows old → new version and a permissions diff; a newly
  required permission is highlighted and requires explicit confirmation.
- Per-vault enable/disable switch on the plugin page (built-ins and Lua packs),
  writing `.milly/vault.toml` and rebuilding the plugin host.
- Show per-plugin health: active, disabled, skipped/broken pack, last error,
  rollback available.

**Done when**

- A user can see why a plugin is not active and fix/disable/rollback it without
  reading the app log.
- An update that adds a permission cannot install silently.

## W7.58 — Lua hot reload and local developer source

Done: saving files in `.milly/plugins/<id>/` schedules a debounced plugin
host rebuild (~400 ms after the last write). Saved settings and open
notes stay intact; a broken pack reports its error on its plugin page
and in the log while the other plugins keep running. Done (developer folder): Settings → Plugins → **Developer pack folder**
points at one pack (`manifest.toml` inside) or a folder of packs; such packs
show the source "Developer folder", are not pinned in `plugins.lock` and not
cached, override an installed pack with the same id, keep settings in the vault
`plugin-settings.json`, and reload on **Reload plugins** or when the folder
value changes.

**Why.** Plugin authors should not restart the app to see `main.lua` or asset
changes; this is a good developer-experience advantage over manual reload.

**Tasks**

- Watch `.milly/plugins/<id>/` (`main.lua`, `manifest.toml`, assets) and rebuild
  the plugin host debounced; keep settings and current notes intact.
- Optional local developer source: add a local folder in developer mode, load it
  as a pack, preserve its `plugins.lock`/settings semantics or document exclusion.
- Surface syntax/activation errors on the plugin page and in the log without
  taking down other plugins.
- Avoid reload storms while an editor is writing files.

**Done when**

- Saving a Lua pack updates its commands/views/settings live.
- A broken edit keeps the rest of the vault working and reports the error.

## W7.59 — Safe extension points

Done (API v5, ADR-0034): `milly.command`/`CommandSpec` accept `ribbon = true`
(title-bar button that runs the command) and `menus = { "note", "file" }`;
`check = function(ctx)` is an availability predicate evaluated for menus, the
ribbon and before `run`. New events: `note_created`, `note_renamed`
(`event.from` + `event.path`), `note_deleted`, `active_document_changed` and
`settings_changed` (external `.milly/plugin-settings.json` changes reload
saved settings and emit the event; the app's own writes do not). Slots stay
as they were; no new slots were needed.

**Why.** Close the most requested Obsidian-style capabilities that do not
require DOM/JS or weaken the sandbox.

**Tasks**

- Declarative ribbon/toolbar action that invokes a registered command.
- Commands in note/file context menus and command availability predicates
  (`checkCallback`-style).
- File/document events: created, renamed, deleted/removed, active document
  changed; settings changed externally.
- `settings_changed` callback/event so a pack reloads when
  `plugin-settings.json` changes on disk (sync).
- Optional extra declarative view slots if panels need them; keep fixed slots.

**Done when**

- A Lua pack can add a ribbon button, a note-menu command and react to file or
  settings changes with the same permission checks as other actions.

## Bases requirement versions

Done (API v6, ADR-0041): `ActivePlugin { id, version }` is passed through
`RenderRequest`, `BaseViewRequest`, `RenderContext` and Lua
`ctx.plugin_versions`; `ctx.plugins` stays the active id list. The Bases plugin
checks `requires[].version` against active manifest versions with comma-separated
comparators (`>=`, `>`, `<=`, `<`, `=`, `==`, `^`, `~`), exact versions and `*`,
and reports missing, incompatible or invalid requirements explicitly. Active
plugin versions come only from plugins that activated, and `plugins.lock` drift
is compared against that active set.

## Out of scope / not planned

- Executing Obsidian `main.js` plugins or bundling a JS/Node runtime.
- Giving plugins `App`, DOM, CodeMirror or Electron access.
- Plugin-drawn settings tabs/custom DOM; settings stay host-rendered and
  declarative.
- Silent plugin updates or unsigned catalog replacement; optional GitHub
  sources remain explicit user actions.

## Verification habits

- Each slice adds target tests (usually `cargo test -p milly-kernel`,
  `cargo test -p milly-api`, and the relevant `aquilum-native` filters
  `ui::settings`, `app::tests::plugins`, `plugin_catalog`, `plugin_settings`).
- API/format changes get an ADR before or with the slice.
- Keep `API_VERSION` changes separate from additive defaults and update
  `LUA-PLUGINS.md`, `PLUGIN-CATALOG.md`, `PLUGIN-ROADMAP.md`, `STATUS.md` and
  `NEXT.md`.

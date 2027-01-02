# Vault profile, themes and plugin lock

Everything here lives inside the vault and travels with it (Syncthing, git, a
USB stick). The Milly installation and its `settings.json`/index/caches are
device-local.

## `.milly/vault.toml`

```toml
[appearance]
theme = "work"        # light | dark | night | system | a custom theme name
accent = "#e05a2b"
snippets = ["focus"]  # selected CSS snippets, applied in order

[plugins]
enabled = ["milly.bases", "milly.dataview", "milly.hello", "demo.lua"]
disabled = ["milly.speech", "milly.books"]
safe_mode = true

[plugins.grants]
"demo.lua" = ["network"]
```

- `enabled` empty means "all built-ins except `disabled`" for legacy profiles.
- A non-empty `enabled` is an allowlist.
- `disabled` always wins.
- `safe_mode = true` is written for brand-new vaults. Third-party packs stay
  installed but inactive until listed in `enabled` and their dangerous
  permissions (`vault_write`, `network`, `filesystem`, `microphone`, `git`) appear
  in `[plugins.grants]`. Profiles without `safe_mode` keep the legacy
  behaviour (`false`), so old and synced vaults keep working without
  reinstalling packs.
- Grants travel with the vault: opening a configured safe-mode vault on
  another device activates its packs immediately.
- The profile cannot make this device trust the vault: packs and plugins with
  the `git` permission wait for the answer stored in the app data directory
  (ADR-0024, "Trust in a vault").
- A catalog preset preserves the current `safe_mode`/grants and cannot
  silently enable a third-party pack.
- The profile is reloaded live when the file changes; plugins cannot write
  `.milly/**` through the plugin vault API (self-enabling guard).

## Built-in themes

`light`, `dark`, `night`, `paper`, `dusk` and `system` use the bundled token
sets. `accent` is a `#rrggbb` colour. Choosing any theme in a vault window saves
the name in `appearance.theme` of that vault, including built-in choices; the
global `ui.theme` setting is only the fallback for windows without a vault, so
two vault windows open at once keep their own themes.

## Custom themes

A custom theme is a folder:

```text
<vault>/.milly/themes/work/theme.toml
```

```toml
mode = "dark"          # light | dark

[colors]
bg_canvas = "#1e1e1e"
bg_surface = "#252526"
bg_surface_hover = "#2d2d30"
bg_surface_active = "#3a3a3d"
editor_bg = "#1e1e1e"
editor_text = "#d4d4d4"
text_primary = "#d4d4d4"
text_secondary = "#a0a0a0"
text_link = "#4daafc"
border_default = "#333333"
border_subtle = "#2a2a2a"
bg_accent = "#1471eb"
icon_primary = "#cccccc"
highlight_default = "#ebac02"
highlight_red = "#ff3c29"
highlight_orange = "#ff8400"
highlight_yellow = "#ffea00"
highlight_blue = "#1471eb"
highlight_green = "#03c500"
highlight_purple = "#9333ea"
```

- `mode` picks the bundled light/dark base; `[colors]` patches individual tokens,
  including the seven Markdown highlight tones used by editor paint, exports,
  the typing menu and Formatting -> Highlight swatches.
- Curated MIT-licensed adaptations of popular Obsidian themes (Minimal, Things,
  Catppuccin, Gruvbox) live in
  [`32odin/milly-extras/themes`](https://github.com/32odin/milly-extras/tree/main/themes);
  Milly's **Extensions** window can install/apply them directly from the
  catalog (with preview images), or copy the folder into
  `.milly/themes/<name>/` manually.
- Vault profile presets live in
  [`32odin/milly-extras/presets`](https://github.com/32odin/milly-extras/tree/main/presets).
  **Extensions -> Presets -> Apply profile** downloads the preset's
  `vault.toml` and replaces `<vault>/.milly/vault.toml`; the theme and plugin
  selection reload live. Presets contain only `[appearance]` and `[plugins]`.
- Custom themes are validated before applying: invalid `#rrggbb` colours and
  low-contrast explicit pairs (primary/editor text >= 4.5, secondary/link
  >= 3.0) are errors; omitted tokens are warnings because they inherit the
  built-in palette.
- Missing or unsafe theme files fall back to the built-in theme and report an
  error; they never block opening the vault.
- Theme files are watched live, like the profile.

Obsidian themes are imported read-only when no `.milly/themes/<name>/theme.toml`
exists:

```text
<vault>/.obsidian/themes/<name>/theme.css
```

Common variables are mapped: `--background-primary`, `--background-secondary`,
`--text-normal`, `--text-muted`, `--text-accent`, `--interactive-accent`,
`--background-modifier-border`. `.theme-dark`/`.theme-light` chooses the mode;
`var(...)` references, named colours and unsupported variables are ignored. Milly
never writes to `.obsidian/`.

## CSS snippets

Limited-scope CSS snippets override the resolved palette after the built-in
theme or custom vault theme:

```text
<vault>/.milly/snippets/<name>.css      # native, syncable with the vault
<vault>/.obsidian/snippets/<name>.css   # read-only Obsidian fallback
```

```css
/* only the supported custom properties are mapped */
--background-primary: #102030;
--text-accent: #123456;
--text-normal: #e6e6e6;
```

- Select snippets with `[appearance] snippets = ["focus", "readable"]` in
  `.milly/vault.toml` or toggle them in **Settings -> Appearance -> CSS
  snippets**; the list is built from both folders, native files win when the
  same name exists in both.
- Snippets are applied in selection order (last snippet wins), then colors are
  merged over the active custom or built-in theme. Only the same colour
  variables as the Obsidian theme import are mapped; selectors, arbitrary CSS
  properties, `var(...)`, `@import` and `url(...)` are ignored, so a snippet
  cannot load external resources or restyle widgets outside the palette.
- Invalid, missing or unsafe snippet names are reported without blocking the
  vault or the remaining snippets. Preset validation rejects path-like snippet
  names.
- `.milly/snippets/*.css` and `.obsidian/snippets/*.css` are watched live like
  the profile and theme files. Milly never writes to `.obsidian/`.

## `.milly/plugins.lock`

Pins the exact plugin set used by the vault:

```toml
[[plugin]]
id = "milly.bases"
version = "0.1.0"
source = "builtin"

[[plugin]]
id = "milly.calendar"
version = "0.2.1"
source = "server"
sha256 = "…"

[[plugin]]
id = "demo.lua"
version = "0.3.0"
source = "github"
sha256 = "…"
repo = "owner/repo"
tag = "v0.3.0"
commit = "0123456789abcdef0123456789abcdef01234567"
```

- `source` is `builtin`, `vault`, `server` or `github`.
- GitHub entries also keep `repo`, `tag` and `commit`; server entries keep the
  package SHA-256. Both let the app show provenance and restore the source on
  rollback.
- On open/switch, active `(id, version)` pairs are compared with the lock.
- A missing plugin or version mismatch is reported; it never changes the
  rendered base silently.
- Built-in, vault, server and GitHub sources are supported; server and GitHub
  installs pin the package SHA-256 (ADR-0024, ADR-0033).

## Plugin sources (ADR-0024)

| Source | Location | Notes |
| --- | --- | --- |
| Built-in | inside the app | broad default catalog, no download |
| Vault | `<vault>/.milly/plugins/<id>/` | portable, synced with the vault |
| Server | signed catalog → installed into the vault | optional, offline copy remains |

Vault packs are loaded as sandboxed Lua commands
([`LUA-PLUGINS.md`](LUA-PLUGINS.md)); server installation/signing and native
dylib/Obsidian-JS loading are not supported.

## Syncthing

- Sync the vault; do not sync the app data directory.
- `.milly/vault.toml`, `.milly/themes/*/theme.toml` and `.milly/plugins.lock`
  are watched and applied live.
- Per-device UI state (open tabs, window, index) stays in app data, so it does
  not create `workspace.json` conflicts.
- If a sync tool creates a conflict copy, it is ignored as a profile/theme.

# Plugin UI design guide

Milly plugins do not draw widgets or receive coordinates. A plugin describes
**semantics** — a static view body or a neutral scene — and the host renders it
with the same controls, theme tokens, focus rules and scaling as the rest of
the app. This keeps plugin UI consistent in light/dark/night themes, vault
themes, compact layouts and accessible trees.

Companion docs: [`LUA-PLUGINS.md`](LUA-PLUGINS.md) (registration API),
[`DESIGN.md`](DESIGN.md) (host design system), [`UI-AUDIT.md`](UI-AUDIT.md).

## Static views (`milly.view` / `ViewBody`)

Register a view with a stable id, slot, placement and declarative body:

```lua
milly.view("demo.view", "statusbar", "end", {
  row = {
    { text = "Lua" },
    { button = { id = "demo.poke", label = "Poke" } },
  },
})
```

The host maps each body element to a shared native control:

| `ViewBody` | Host rendering | Guidance |
| --- | --- | --- |
| `Text(String)` | `Label` with the muted small role | Keep it to a short status/label; it wraps at the available width |
| `Button { id, label }` | `TextButton` (`Variant::Link`) | `id` is stable and returned as `ViewEvent::hit`; label is a short action |
| `Row(Vec<ViewBody>)` | Horizontal `Flex`, centred, no wrap | Use 2–4 compact items; avoid long rows in narrow slots |

Slots (`Slot`): `Overlay`, `Toolbar`, `NoteHeader`, `Statusbar`, `Panel`.
`Placement` is `Start` or `End`; the current host renders views for a slot in
registration order. Updates replace the body by view id (`view_update` /
`ViewRegistrar::update`); clicks are routed as structured
`ViewEvent { view, hit, kind }`, never as pointer coordinates.

Rules:
- Use the host control; do not try to draw your own button in a scene when a
  static view button fits — it gets focus, Enter/Space, accessible labels and
  tooltips for free.
- Do not assume exact pixel widths. Statusbar and panel slots are laid out by
  the host and can be compact on a phone-width window.
- Keep view text secondary: the status bar is a quiet strip, not a dashboard.
- Views are declarative and side-effect free; perform work from commands and
  events and push a new body.

## Scene views (`milly.command` returning a `Scene`, `SceneItem`)

A command can return a `Scene` shown in the plugin view modal
(`ui/plugin_view.rs`). The host draws a card, fits the scene into the window
and handles closing.

### Plugin tabs

API v15 adds main-area plugin tabs (`milly.tab`, ADR-0067). The host owns the
tab strip, optional omnibox, scrolling, focus and background; a tab returns a
neutral `Scene` like a modal view but is embedded without a card, close button,
backdrop dismissal or Esc close. The host renders it at the page width (scaled
down when the window is narrow) and re-renders only the scene body when the
omnibox query changes, so the field keeps focus.

- Give the scene a useful heading (for example a greeting and date); the host
  does not add a duplicate page title.
- Use the same tokens and sizes as modal scenes; keep hit regions aligned with
  the drawn rows because the scene is centered and scaled as one unit.
- Declare `omnibox = "placeholder"` when the tab should search; read the query
  from `ctx.query`. When the query is non-empty, render the filtered results
  first so `Enter` opens the most relevant actionable hit.
- Supported tab hit ids: `open:<relative-path>` (opens in a new tab, keeping
  the plugin tab), `task:<path>|<line>` (undoable task toggle),
  `command:<registered-command-id>[|<argument>]` (runs the existing command
  through its permission/availability path; since API v18 the optional
  argument reaches Lua as `ctx.args.value`, ADR-0075) and `refresh` (redraw the
  scene). Put the `hits` table inside the returned `scene`, not beside it.
- Plugin tabs are vault-level: `ctx.document_path`/`ctx.links` are empty. Use
  `command:daily.open` (or another existing command) for today's note instead
  of creating a daily note in Lua.
- Plugin tabs are not restored after restart; provide a ribbon/toolbar command
  that returns `{ tab = "<id>" }` to reopen them.

### Layout and chrome

- The scene uses its own coordinate space (points, top-left origin). The host
  measures the union of drawn items and scales the whole scene down to fit the
  available room. It **never upscales**: a 320×140 scene stays 320×140 on a
  large window.
- Card padding is `SPACE_16`; outer viewport margin is `SPACE_24`; the card
  radius is `RADIUS_2XL`. An empty scene falls back to the host fallback size
  (`22.5rem × 10rem`).
- The host draws the card at `editor_bg` with a subtle bordered overlay behind
  it, plus a 32px close button at the top-right inset by `SPACE_8`.
- The view closes from the close button, a click on the backdrop or `Esc`.
  Clicks inside the card belong to the plugin scene (the host does not dismiss
  on them); a scene cannot place focusable controls or capture keyboard input.
  `Scene::hits` add clickable regions: a click emits a structured
  `PluginViewAction::Hit(id)`, a drag emits `PluginViewAction::Drag { id, dx,
  dy }` in scene-space units, and the host handles them (for file-backed views,
  `url:` opens a link, `open:` opens a vault note/file,
  `command:<id>|<arg>` runs a plugin command with an argument (API v18,
  ADR-0075), and canvas hits edit the
  board: `canvas:<node>|select` selects, `canvas:<node>|open:<file>` and
  `canvas:<node>|url:<url>` click to open or drag the whole card, and
  `canvas:action:*` runs toolbar actions; later hit regions win over earlier
  ones).
- Keep content inside the scene bounds (for example about 320×140 for a small
  card like `hello.card`). Text is single-line; the host does not wrap it.
- Fenced-block scenes can also declare clickable `hits` next to their items.
  The editor maps `task:<path>|<line>` to the existing undoable task toggle,
  `open:<vault-relative-path>` to opening a vault note, and since API v12 the
  inbox triage hits `move:<path>|<folder>`, `tag:<path>|<tag>`, `new:<folder>`
  and `undo:inbox` (ADR-0063), plus `review:<path>|<rating>` / `undo:fsrs`
  for FSRS cards (ADR-0064); other hit ids are ignored in fenced blocks
  (they remain available in file-backed plugin views such as Canvas/Bases).

### Scene items

| `SceneItem` | Support and guidance |
| --- | --- |
| `Rect { rect, radius, fill, stroke }` | Primary card/panel primitive; use tokens or theme-aware colours, small radii (`4`–`12`) for panels, larger for pills |
| `Path { segments, fill, stroke }` | Line/curve/icon art; round caps/joins are applied by the host, keep strokes 1–3 |
| `Text { spans, at, size, brush }` | One line; `at` is the text baseline/top-left in scene coordinates; prefer host UI font sizes 12–20, muted secondary text for descriptions |
| `Group { transform, clip, items }` | Use for layout/translation, clipping long content and grouping; transforms are affine `Transform::matrix` |
| `Image { source, rect }` | Inline `data:image/...`, an absolute local path / `file://` URL, or (in a file-backed view such as `.canvas`) a `vault:<relative>` attachment path resolved by the host; network URLs are never fetched while painting |
| `Glyphs(GlyphRun)` | Advanced text shaping; prefer `Text` unless embedding your own font run |

### Colour tokens

`Brush::Token(name)` resolves through the active theme (light, dark, night,
accent recolouring and vault themes). Only these names are supported; an
unknown name falls back to `text_primary` instead of failing, so typos are
silent — check this table:

| Token name | Host role |
| --- | --- |
| `text`, `text-primary`, `foreground` | Primary text/icon colour |
| `text-muted`, `text-secondary` | Muted secondary text and metadata |
| `accent` | Accent fill/edge (matches user accent recolouring) |
| `link` | Link/text-accent colour |
| `surface`, `surface-subtle` | Subtle panel/card fill over the background |
| `background` | Editor/background surface |
| `border`, `border-subtle` | Default and subtle hairline borders |
| `danger`, `success`, `warning`, `info` | Semantic status ink |

Rules:
- Prefer `Brush::Token` for text, panels and accents so scenes follow the
  active theme. `Brush::Color` is appropriate only for semantic art/content
  colours that are not part of the host chrome (charts, covers, syntax).
- Do not hard-code white/black backgrounds; use `surface` for panels/cards over
  `background` and `text`/`text-muted` so scenes remain readable in dark and
  light themes; use `border`/`border-subtle` for hairlines and the semantic
  status tokens for state colour.
- Use the same few colours as the host: accent for primary emphasis, secondary
  text for descriptions, subtle surface/edge for panels.

## Checklist for plugin authors

1. Start from the built-in `plugins/hello` example (`hello.card` scene) and
   the declarative static-view snippet above.
2. Static views use short labels and native `Text`/`Button`/`Row` bodies; no
   custom CSS or coordinates.
3. Scenes fit comfortably in ~320×140 (or scale down cleanly), use `Brush::Token`
   colours and stay single-line; no network images.
4. Update views by id; route actions through commands/events and return
   structured results, not coordinates.
5. Test in both light and dark themes and with a compact/phone-width window.

# Milly cookbook

Short recipes for common changes. Keep new code additive; do not move/reformat
upstream code.

## Add a plugin API capability

1. Add the trait/type to `aquilum-app/api/src/lib.rs` (default method returns
   `None` on `Host` when possible).
2. Implement it in `kernel/src/lib.rs` and a focused registry module.
3. Add a native adapter in `native/src/app/*` only if the host must provide it.
4. Add tests in `milly-kernel` and, for native behavior, `aquilum-native`.
5. Add/update an ADR in `docs/adr/` if the contract changes.

## Add a built-in plugin

1. Create `plugins/<name>` from `plugins/hello`.
2. Keep dependencies to `milly-api` (plus its own rendering engine if needed).
3. Add the crate to `[workspace].members` and `native/Cargo.toml`.
4. Register one line in `native/src/plugins.rs::register_builtins`.
5. Add `plugins` test + manifest test.
6. Update `docs/INDEX.md` if the entry point is non-obvious.

## Add a Lua pack

```text
<vault>/.milly/plugins/demo/manifest.toml
<vault>/.milly/plugins/demo/main.lua
<vault>/.milly/plugins/demo/assets/...
```

- `manifest.toml`: `id`, `name`, `version`, `api_version`, `entry`.
- `main.lua`: `milly.command(...)`, `milly.setting(...)`, `milly.view(...)`,
  `milly.tab(...)`, `milly.event(...)`, `milly.base_view(...)`,
  `milly.block(...)`.
- Pack assets live in `assets/**`. A portable `.millypack` is a ZIP with the
  same files plus optional root `signature.minisig` / `checksums.toml`.
- Keep source portable: no `os`, `io`, `require`, absolute paths.
- Test with `cargo test -p milly-kernel lua`; for a tab pack also return
  `{ tab = "<id>" }` from a command and assert the scene hits/query in a smoke
  test. The `milly-extras` `today.panel` pack is the reference example
  (`milly.tab("today", ...)` with `notes`, `tasks` and `omnibox`).

## Publish a pack on GitHub

1. Build a `.millypack` with `manifest.toml`, `main.lua` and `assets/**`.
2. Optionally sign the raw archive with minisign and attach the signature as
   `<name>.millypack.minisig`.
3. Create a GitHub Release with the `.millypack` (and optional signature) asset.
4. Users install it from **Settings → Plugins → GitHub** with `owner/repo` or a
   GitHub URL; updates stay explicit.
5. See [GITHUB-PLUGINS.md](GITHUB-PLUGINS.md) for tokens, signatures and limits.

## Add a declarative view

```rust
views.register(View {
    id: "demo.status".into(),
    slot: Slot::Statusbar,
    placement: Placement::End,
    body: ViewBody::Text("Demo".into()),
});
```

- Hits arrive as `ViewEvent { view, hit, kind }`.
- Native renders `Text`/`Button`/`Row`; update a static view from Lua with
  `view_update`.
- Add a `native/src/app/tests/plugins.rs` assertion when the view is part of the
  user-visible path.

## Add a base view type

1. Register with `host.base_views()`:
   `register_base_view("calendar".into(), Arc::new(render))`.
2. Parse `views: [{ type: calendar }]` in `plugins/bases`.
3. Return a neutral `Scene`; use `RenderRequest`/`BaseViewRequest` services.
4. Unknown type must show an explicit notice, never a silent fallback.

## Add or fix a Mermaid diagram renderer

1. Keep vendor Mermaid untouched; all syntax/model/layout work lives in
   `aquilum-app/mermaid` and adapters in
   `native/src/ui/editor/embed/mermaid/**`. The supported-family matrix and
   update routine live in `docs/MERMAID-COMPLIANCE.md`; the completed handoff
   is `docs/MERMAID-NEXT.md`. Classic was removed, so there is no second
   renderer or engine setting.
2. Paint with the shared Next Canvas (`Canvas::title` heading recipe, `style`
   tokens and `Tone`/`Hue`); draw icons as theme vector paths, not emoji or
   placeholder glyphs.
3. Add focused parser/layout/SVG/export/native tests and, for visual cases, a
   regression example in `vault_test/Notes/Галерея Mermaid.md` plus an official
   fixture when the syntax is documented. Unknown or invalid syntax stays a
   plain code block.
4. Keep the automated gallery checks green: every supported family must have an
   example and every block in the gallery must draw cleanly inside the card.

## Add an export

- Entry point: `native/src/app/note_page/export.rs`.
- Add `NoteCommand`, menu entry, `Picked` variant, `Confirmed` retry variant, and
  i18n key.
- Run the job with `jobs::deliver`, write through `Destination`.
- Pure markdown/format logic should eventually move to `milly-export`.
- Tests: HTML/DOCX tests read the produced bytes/zip.

## Add a setting

1. Add the field/default to `aquilum-app/core/src/settings/models.rs`.
2. Add a section/row in `native/src/ui/settings/schema/`.
3. Add the setter in the row (`|c, v| c... = text/flag/number(v)`).
4. Add i18n keys to both `aquilum-app/i18n/assets/locales/{en,ru}.json`.
5. Add a schema test; settings tests are slow, run only the new filter first.

## Add an interface language

1. Copy `aquilum-app/i18n/assets/locales/en.json` to
   `assets/locales/<code>.json` and translate the values; keep every key.
2. Add one `Language` entry to `LANGUAGES` in `aquilum-app/i18n/src/lib.rs`
   with the BCP-47 code, display names, direction, plural rule, number
   separators, speech model flag and `milly_time::Locale` data (month and
   weekday names plus date/time style flags).
3. Do not add language branches to `milly-time`, number formatting, templates
   or dictation: they read `Language` metadata from `current_language()`.
4. Keep `ui.language` automatic — the settings dropdown is generated from
   `LANGUAGES`.
5. On Android add `res/values-<locale>/strings.xml` with the six same resource
   names as `res/values/strings.xml` (see `aquilum-app/i18n/README.md`); use
   qualifiers such as `values-zh-rCN` or `values-b+sr+Latn` for region/script
   variants, and check font fallback/width for the new script.
6. Run `cargo test -p milly-i18n`, `cargo test -p milly-time`,
   `cargo test -p milly-cli i18n` and `milly-cli i18n check`.

## Captions and figures

- Insertion default: `![[img.png]]` (with `|width` only when wider than the column).
- Syntax: `![Caption|300|right](pic.png)` / `![[pic.png|300|right|Caption]]`
  and Obsidian forms `![[pic.png|Caption|150|left]]`; spaces are trimmed.
- Label: `![Caption {#fig:name}](pic.png)`; reference: `[[#fig:name]]`.
- Non-parameter tokens are caption; parameters are size/align/crop.
- Automatic figure numbering is removed end to end; captions and references show
  plain caption text in editor, PDF, HTML and DOCX.
- Right-click image -> Add/Edit/Remove caption opens `CaptionDialog`; saving is
  one undoable `TextEditor::set_media_caption` edit.
- Editor/PDF: `MediaView` caption - centered under the image frame, wrapped to
  its width, muted italic at 86% size; DOCX: caption line; HTML: `<figure>`.
- HTML/DOCX resolve `[[#fig:name]]` to the plain caption and append no figure
  list; HTML labeled figures keep `id="fig-name"` anchors.
- The right panel's **Figures** mode is off by default and lists captions
  without numbers; click jumps.
- See `docs/IMAGES.md`.

## Keep `vault_test` current

- `vault_test/` is Milly's living demo vault. When formatting features,
  behavior or display rules change or gain new options, update or extend the
  relevant example files and keep `vault_test/Notes/Правила форматирования.md`,
  `vault_test/00 Начало.md` and `vault_test/README.md` in sync.
- Keep frontmatter, Bases, JSON Canvas and wiki links valid when adding notes;
  run `milly-cli --vault vault_test search <term>` (or the link checker) and
  open the changed examples before committing.
- Do not hard-wrap prose at 80 columns in `vault_test` (or user-facing notes):
  the Milly editor is line-based and treats every source newline as a visible
  line break. Keep one paragraph or one list item per source line; only blank
  lines, headings, list items, tables, code fences and explicit hard breaks
  start a new line. `CHANGELOG.md` may stay wrapped because What's new rejoins
  soft-wrapped paragraphs and list continuations before rendering.

## Test recipes

```bash
cargo test -p milly-kernel lua
cargo test -p milly-plugin-bases
cargo test -p aquilum-native plugins
cargo test -p aquilum-native snapshot
cargo test -p aquilum-native html_export
cargo test -p aquilum-native docx_export
cargo test -p aquilum-native settings   # ~90 s; run only when settings changed
```

## Definition of done

- `cargo check -p <crate> --tests` green for the slice; `cargo check --workspace`
  at session/release gates.
- Targeted tests green; full suite at the end of a series of slices or before
  release, not every slice.
- Visual regression only if the change touches committed reference screens, once
  after the UI is frozen.
- `cargo deny check` green if dependencies changed (release/CI gate).
- `docs/STATUS.md` / `docs/NEXT.md` updated.
- One focused commit; no unrelated moves.

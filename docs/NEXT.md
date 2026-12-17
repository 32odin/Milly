# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Current handoff

- Last slice: **product vision + Obsidian-like settings and motion language**. Added `docs/VISION.ru.md` (assessment, principles, target product, motion types/profiles, roadmap); Settings now has fixed search across every section, four navigation groups (Core, Knowledge base, Connections, System), live results in the detail pane on wide windows and in the list on compact screens, `Reveal` fade/slide section transitions and animated active-item fill; `ui.motion` adds `swift` / `balanced` / `gentle` profiles over the existing `ui.animations` master switch. Verified locally on Windows: `cargo test --workspace --locked` passed (including the `aquilum-health` duplicate and architecture checks), targeted settings/search/motion/appearance tests and `ui::lint` are green, and visual regression passed 78/78 with the two settings-shortcuts references refreshed. The settings helpers were deduplicated so the full workspace gate stays green; the slice is committed on `feat/craft-settings-motion`.
- Previous slice: local Windows release trial (0.4.0) plus README refresh. The trial was launched from an isolated English/light demo profile and smoke-checked (startup, Markdown table/tasks note, file tree, tabs and global search); graph, tags and settings were exercised through the same render path. No application-code blockers were found. `README.md`/`README.ru.md` were rewritten as short standalone Milly pages with five fresh light-theme screenshots of the demo vault under `docs/assets/screenshots/readme/`. All seven GitHub Actions release secrets are present and were verified; their local copies also match the keystore certificate, key password and embedded updater public key. Next: publish the tag/GitHub Release and run the Release workflow when ready; continue UI-bound layout/widget extraction into `milly-editor-ui`; speech engine remains deferred by decision. The working tree is clean after the slice commit; start at home with `git pull --ff-only`.
- `UI-ROADMAP.md` has no open items: U1-U14, colored Markdown highlights and visual regression CI are complete. Plugin, catalog, multi-window, figure and reading roadmaps are also complete; the Bases version-constraint follow-up from ADR-0023 is now done. Pick the next feature or slice from `ROADMAP.md` / product backlog.
- Verified locally on Windows for this slice: `cargo test --workspace --locked` passed (native 1112 passed, 49 ignored; core 907 passed, 12 ignored); visual regression passed 78/78; the local release trial was launched and smoke-checked. Earlier sync/editor/content/native checks remain green.
- Recent highlight/UI polish commits: `3825409` live-preview custom picker with one-step undo, `59419f9` nested Highlight submenu keyboard navigation, `b166303` visual regression references + CI workflow, `c8496e1` bottom-edge edit menu test fix, `eb235cb` custom `#rrggbb` brace completion.
- Visual regression: 78 committed references in `aquilum-app/native/testdata/visual` (light/dark gallery and key app screens; system fonts disabled and live cover animation time frozen for reproducibility). Compare with `AQUILUM_VISUAL_OUT=../.artifacts/visual cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture`; refresh with `AQUILUM_VISUAL_UPDATE=1` in the same command. CI uploads actual/diff/report artifacts; if the Linux runner ever differs, run workflow_dispatch on **Visual regression** with `update-references` and commit the `visual-references` artifact.
- Test policy: per-slice targeted checks; full workspace and visual regression are session/release gates or CI, not per-push steps. Use `just test-slice <crate> <filter>` for the narrow loop and `just test-release` for the full workspace.

## Now

- UI slices U1–U14 are done: states/danger confirmations/headers/control
  chrome/empty state (U1); ui::lint token guards, tokenised metrics and shared
  border helpers (U2); platform appearance layer and per-OS token overrides
  (U3); settings controls and rows (U4: row share, 28px steppers, swatch
  colour, dropdown/switch focus, disabled states and field sizes, SecretField
  editing parity, unified InputBox find bar); typography scale (U5: explicit
  TextRole levels, shared heading primitive, UI-font-derived line heights and
  non-clipping controls 12–32, editor heading component tokens); dialogs and
  modals (U6: shared header/card chrome, one-action InfoDialog for errors,
  headerless lookup dialogs with accessible titles and footer close, plugin
  view close button, tokenised splash/fallback widths); feedback and errors
  (U7: queued notice channel for update bar/dictation/mutation failures,
  danger error notices, shared save/open retry size, graph notice real
  focusable button); keyboard and focus (U8: shared focus ring and
  Enter/Space activation for controls, arrow/Enter/Esc navigation for all
  popup menus); menus and popups (U9: Entry shortcut/checked data and builder,
  icon-bearing settings menus, 28px menu rows vs 32px list rows); screen
  polish (U10: read-only replace preview rows, one shared chip/pill primitive,
  tokenised icon metrics, consistent compact/touch size promotion and hidden
  control focus checks, regenerated gallery and visual review checklist);
  icon metric audit (U11: one base `ICON_*` table with component aliases and a
  `ui::lint` guard against numeric icon size/stroke literals); plugin UI
  design guide (U12: [`PLUGIN-UI.md`](PLUGIN-UI.md) with slots, view bodies,
  scene limits and host tokens kept in sync by a test); theme authoring kit
  (U13: export a complete starter `theme.toml` from the current palette and
  validate custom themes for invalid colours, contrast and missing tokens
  before applying); density profiles (U14: Comfortable / Compact named token
  scale factors selectable in Settings → Appearance with live rescale); visual
  regression in CI (78 committed light/dark gallery + key-screen references
  under `aquilum-app/native/testdata/visual`, pixel compare with diff artifacts
  and report, refresh via `AQUILUM_VISUAL_UPDATE=1` or workflow dispatch).
  Audit: [UI-AUDIT.md](UI-AUDIT.md), plan: [UI-ROADMAP.md](UI-ROADMAP.md); the
  UI roadmap is complete.
- Colored Markdown highlights are done: `==...==` accepts Obsidian emoji
  prefixes (`🔴🟠🟡🔵🟢🟣`), brace aliases (English/Russian plus `{#rrggbb}`),
  hides markers in live preview/reading, reveals them on edit, and exports to
  HTML/DOCX. Typing `==` wraps a selection or creates `====` with the caret
  inside and opens a theme-colored variant menu; `=={` opens brace completion
  for aliases and complete `#rrggbb` custom colors, Esc keeps defaults,
  Backspace on an empty pair removes it, code/math/
  frontmatter/link/prose cases are guarded, and pair + marker undo as one step.
  The menu shows each active-theme highlight token (`theme::highlight`) as its
  swatch. The editor context menu's Formatting menu also has Bold/Italic/
  Strikethrough/Inline code and a Formatting -> Highlight submenu with the same
  theme swatches, checked current color, in-place color change, toggle-off and
  a Custom color picker for `{#rrggbb}` with live document preview, one-step
  undo and Back cancellation; `Ctrl/Cmd+Shift+H` toggles the default highlight
  or removes an active one; Formatting → Highlight is fully keyboard-navigable
  (Up/Down, Enter/Right, Left/Esc); custom vault themes can override all seven
  `highlight_*` tokens. See `DESIGN.md` and the follow-up section in
  `UI-ROADMAP.md`.
- W7.58 local developer folder, catalog track (ADR-0035, delta refresh,
  cached packages, built-in production trust key), W7.59 safe extension
  points (API v5, ADR-0034) and active plugin versions for Bases requirements
  (API v6, ADR-0041) are done; the plugin roadmap is complete.
- W7.56 **GitHub plugin source** (ADR-0033) is done: install and explicitly
  update `.millypack` releases from `owner/repo` or a GitHub URL, with a masked
  app-level token, release/asset confirmation, ETag API caching and GitHub
  provenance in `plugins.lock` and rollback.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs,
  catalog, events, persistent settings, the settings plugin hub, richer
  declarative settings, app-level secret storage, the `.millypack` package
  format and the GitHub release source.

## Next in order

1. **Multi-window (ADR-0026)** — one window = one vault. Done through instance
   IPC, scoped themes, new/close window shortcuts, vault drag-and-drop,
   per-window panel layout, the figures panel and the window switcher
   (``Ctrl/Cmd+` ``, titlebar **Windows** menu).
2. **Figure labels + cross-references**
   - Source: `![Caption {#fig:name}](pic.png)`; reference `[[#fig:name]]`.
   - Done: parsing/round-trip, numbering, HTML/DOCX and editor/PDF resolution,
     the exported figure list, the Figures panel, and click-to-jump references.
3. **Reading polish**: paging, figure hover previews, dedicated reading
   typography and optional scroll progress are done. Annotations remain deferred
   by decision.
4. **Architecture extraction** (no mass moves):
   - `milly-content` — done.
   - `milly-export` — done.
   - `PluginRuntime` builder + deactivate — done.
   - `RenderContext` accessors migrated; API v1 typed ids (ADR-0027), API v2
     richer settings (ADR-0030), API v3 secrets (ADR-0031) and API v4 package
     metadata (ADR-0032) are done.
5. **Plugin platform expansion** — full plan and acceptance details in
   [`PLUGIN-ROADMAP.md`](PLUGIN-ROADMAP.md), in this order:
   - W7.55 — done: `.millypack` package format v2 with assets and manifest
     metadata;
   - W7.56 — done: GitHub plugin source with releases, `owner/repo`,
     lock/cache/rollback;
   - W7.57 — done: update preview, permissions diff, enable/disable and
     plugin health;
   - W7.58 — done: Lua hot reload and local developer folder;
   - W7.59 — done: safe extension points (ribbon, menus, file events,
     settings changed).
6. **Catalog track** — done (ADR-0035): conditional catalog refresh with
   ETag/Last-Modified, cached package reuse, built-in production minisign
   catalog key.
7. **UI consistency and usability** — audit in [UI-AUDIT.md](UI-AUDIT.md),
   ordered plan in [UI-ROADMAP.md](UI-ROADMAP.md): U1–U14, colored Markdown
   highlights and visual regression CI are done.
8. **Bases requirement versions** — done (ADR-0041, API v6): active plugin
   versions reach renderers and Lua contexts; `requires` validates version
   constraints; lock drift uses activated plugins only.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

## Before any public release

At the very end, complete the [release checklist](RELEASE.md). The feed/key and
release branding are now Milly-owned; still to do: add the Milly signing key and
Android certificate digest to repository secrets, choose the first Milly
version/tag, run the release build and signature checks, and test clean
install/update/uninstall plus Aquilum data migration.

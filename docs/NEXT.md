# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: UI slice U1 (design-system audit and first unification):
  shared hover/selected row states, danger confirmations (`Variant::Danger`,
  `ConfirmDialog::danger`), semibold dialog/settings headers, 32px segmented
  control and field-styled dropdown, 24px chips, shared empty-state
  geometry. Audit: [UI-AUDIT.md](UI-AUDIT.md), plan: [UI-ROADMAP.md](UI-ROADMAP.md).
  U2 is done: ui::lint guards raw visual values and legacy ROUNDED_ aliases;
  editor/table/media/graph metrics use tokens; shared inside_border/outside_border
  helpers replace hand-inset border shapes. U3 platform appearance layer is
  done: ui::platform profile centralises OS shell decisions and build.rs
  compiles assets/styles/platform/<os>.tokens per target. Next UI slice: U4
  settings controls and rows (U4 part 1 done: row share, stepper, swatch
  colour, dropdown/switch focus and keyboard; part 2 remains).
- W7.58 local developer folder, catalog track (ADR-0035, delta refresh,
  cached packages, built-in production trust key) and W7.59 safe extension
  points (API v5, ADR-0034) are done; the plugin roadmap is complete.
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
   ordered plan in [UI-ROADMAP.md](UI-ROADMAP.md): U1 done, then U2 token
   hygiene and lint, U3 settings controls, U4 typography, U5 dialogs, U6
   feedback, U7 keyboard/focus, U8 menus, U9 screen polish.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

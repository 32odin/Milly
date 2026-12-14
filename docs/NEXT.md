# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: W7.54 **secret storage** (ADR-0031, API v3): app-level encrypted
  secret store, masked Secret setting with Save/Clear, `ctx.secrets` and
  `secret:<key>` references; `plugin-settings.json` never holds secret values.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs,
  catalog, events, persistent settings, the settings plugin hub, richer
  declarative settings and app-level secret storage.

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
     richer settings (ADR-0030) and API v3 secrets (ADR-0031) are done.
5. **Plugin platform expansion** — full plan and acceptance details in
   [`PLUGIN-ROADMAP.md`](PLUGIN-ROADMAP.md), in this order:
   - W7.55 — `.millypack` package format v2 with assets and manifest metadata;
   - W7.56 — GitHub plugin source: releases, `owner/repo`, lock/cache/rollback;
   - W7.57 — update preview, permissions diff, enable/disable and plugin health;
   - W7.58 — Lua hot reload and local developer source;
   - W7.59 — safe extension points (ribbon, menus, file events, settings changed).
6. **Catalog track** — delta updates and the production minisign trust key remain
   (W7.56 can reuse the catalog cache/rollback but is a separate source).

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

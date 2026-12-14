# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: W7.51 **persistent plugin settings** (ADR-0029); W7.50 mutating
  event actions (ADR-0028) and W7.49 window switcher are in place.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs,
  catalog, events and persistent settings.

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
   - `RenderContext` accessors migrated; the API v1 typed-id slice is done
     (ADR-0027).
5. **Plugin platform expansion** — full plan and acceptance details in
   [`PLUGIN-ROADMAP.md`](PLUGIN-ROADMAP.md), in this order:
   - W7.52 — plugin hub: installed list, per-plugin page, all-settings search;
   - W7.53 — richer declarative settings (description, select, groups,
     validation, show-if);
   - W7.54 — encrypted secret storage + secret setting control;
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

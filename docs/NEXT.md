# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: **RenderContext request accessors** (ADR-0025); figures, the
  figures panel and multi-window are in place.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs, catalog
  and exports.

## Next in order

1. **Multi-window (ADR-0026)** — one window = one vault. Done through instance
   IPC, scoped themes, the new-window shortcut, vault drag-and-drop, per-window
   panel layout and the figures panel. Next: window menu/hotkey polish.
2. **Figure labels + cross-references**
   - Source: `![Caption {#fig:name}](pic.png)`; reference `[[#fig:name]]`.
   - Done: parsing/round-trip, numbering, HTML/DOCX and editor/PDF resolution,
     the exported figure list, the Figures panel, and click-to-jump references.
3. **Reading polish**: Space / Shift+Space paging, figure hover previews and
   dedicated reading typography (font, line height, column width) are done.
   Annotations remain, by decision not to store them yet.
4. **Architecture extraction** (no mass moves):
   - `milly-content` — done.
   - `milly-export` — done.
   - `PluginRuntime` builder + deactivate — done.
   - `RenderContext` accessors migrated; the API v1 typed-id slice is done
     (ADR-0027). Next: reading polish.
5. **Lua host-mutating events / richer Scene** if needed.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

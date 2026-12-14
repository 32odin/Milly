# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: **multi-window session window ids** (ADR-0026); content/export
  extraction and plugin runtime are done.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs, catalog
  and exports.

## Next in order

1. **Multi-window (ADR-0026)** — one window = one vault. Done: session window ids,
   `WindowHost`, window map with per-`WindowId` dispatch, one shared `Core` +
   `EventHub` fan-out, multi-root watcher, per-window window state,
   **Open in a new window**, instance-IPC vault/note requests, scoped
   per-window themes, `Ctrl/Cmd+Shift+N`, vault drag-and-drop and per-window
   panel layout. Next: native window tabs, window menu/hotkey polish.
2. **Figure labels + cross-references**
   - Source: `![Caption {#fig:name}](pic.png)`; reference `[[#fig:name]]`.
   - Done: label parsing/round-trip, `FigureIndex` numbering/reference rewrite,
     HTML/DOCX and editor/PDF resolve to "Рис. N" / "Figure N"; selecting a
     reference reveals its source; HTML/DOCX append a figure list.
   - Next: an in-app figure panel (optional).
3. **Reading polish** (typography, scroll, annotations as agreed).
4. **Architecture extraction** (no mass moves):
   - `milly-content` — done.
   - `milly-export` — done.
   - `PluginRuntime` builder + deactivate — done.
   - `RenderContext` + typed ids — foundations added; call-site migration next.
5. **Lua host-mutating events / richer Scene** if needed.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

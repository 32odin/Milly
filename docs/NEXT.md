# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: **milly-content extraction** (image syntax, captions, figure
  counter) after W7.17.
- Working tree should be clean; `main` tracks `origin/main`.
- Plugin platform is complete through views, bases, documents, Lua packs, catalog
  and exports; next work is labels/reading polish and further extraction.

## Next in order

1. **Figure labels + cross-references**
   - Syntax to decide: label token in the alt/label (keep params and caption).
   - `[[#fig:…]]` → auto "Рис. N" / "Figure N"; renumber on reorder.
   - Centralize figure numbering so editor/DOCX/HTML cannot drift.
2. **Reading polish** (typography, scroll, annotations as agreed).
3. **Architecture extraction** (no mass moves):
   - `milly-content` — done.
   - `milly-export` — HTML/DOCX pure logic (next).
   - `PluginRuntime` builder — done; full deactivation remains.
   - `RenderContext` + typed ids after extraction.
4. **Lua host-mutating events / richer Scene** if needed.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

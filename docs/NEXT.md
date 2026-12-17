# Milly — next

Short continuation point. Full history: [`STATUS.md`](STATUS.md). Map:
[`INDEX.md`](INDEX.md). Recipes: [`COOKBOOK.md`](COOKBOOK.md).

## Now

- Last slice: **Settings section intro cards** — each settings section opens
  with a short localized page description and up to two contextual quick
  actions via `schema::intro` + `layout::intro_widget` (open folder, create
  templates, refresh/reload plugins, check updates, export theme, open trash,
  dictation download/cancel); plugin detail pages skip the generic card.
- Previous feature slice: **Guided empty states and hints** (commit `ee662f54`
  on `main`) — bases, templates and plugins show a shared “What can you do
  here” block with concrete examples via `search::empty_state_guided`; plugin
  settings add `Control::Note` guidance and empty states for the catalog,
  installed plugins, plugin settings and empty search matches.
- Earlier feature slice: **Find a setting command** (commit `a4b5506f` on
  `main`) — `Ctrl/Cmd+,` opens Settings with search focused from anywhere, and
  `Ctrl/Cmd+Shift+,` refocuses/jumps to Settings search (including compact
  detail → list); physical comma works on any layout.
- Earlier feature slice: **settings search, grouped navigation and motion
  profiles** (commit `7342be26` on `main`). Settings search covers every
  section, sections are grouped into four groups, the detail pane/list shows
  live results, and `Reveal` + item-fill motion profiles (`swift` / `balanced`
  / `gentle`) sit over the existing `ui.animations` switch. Product vision is in
  [`VISION.ru.md`](VISION.ru.md).
- Repo housekeeping: local branches were consolidated into `main`; Craft
  Anything artifacts are removed and ignored; app icons (Windows `.ico`, macOS
  `.icns`, Linux/Android PNGs, window icon) use Milly's brand icon instead of
  the old Aquilum icon; agent instructions are consolidated in `AGENTS.md` and
  `docs/DESIGN.md` (duplicate skill wrappers removed).
- Status: plugin platform W7.52–W7.59 and the catalog track are done; UI
  roadmap U1–U14, colored Markdown highlights and visual regression CI are
  complete (78 committed references under `native/testdata/visual`). Working
  tree should be clean; `main` tracks `origin/main`.

## Next in order

1. **Public release**: work through [`RELEASE.md`](RELEASE.md) — tag/GitHub
   Release, release workflow, clean-install/update checks and Aquilum data
   migration.
2. **Next product/UI slice**: pick from [`ROADMAP.md`](ROADMAP.md) and
   [`VISION.ru.md`](VISION.ru.md) (e.g. motion audit, plugin settings subpages,
   remaining P1 items).
3. **Test policy**: narrow per-slice checks; full workspace and visual
   regression at session/release gates or in CI. Use
   `just test-slice <crate> <filter>` and `just test-release`.

## Do not

- Do not move/rename `aquilum-*` or patch `native/vendor/*`.
- Do not run full workspace tests or visual regression for a one-file change.
- Do not change AGPL/API_VERSION without an ADR.

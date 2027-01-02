# Milly context index

Read only what the task needs. Start with [`NEXT.md`](NEXT.md), then this map.
Test tiers: [`TESTING.md`](TESTING.md); recipes: [`COOKBOOK.md`](COOKBOOK.md).
Do not read `native/vendor/**`, `.artifacts/**`, or the full history unless the
task explicitly needs it.

## Fast path

| Task | Read first | Then | Tests |
| --- | --- | --- | --- |
| Backlog / remarks 18.12.2026 + first post-0.5.0 batch 19.12.2026 | `docs/BACKLOG.md` (§8 for the 10 prioritized 0.5.0 review items) | affected modules listed per item | per-item tests |
| Security audit 25.12.2026: evaluation and follow-up plan | `docs/SECURITY-AUDIT-2026-12-25.md` | `docs/BACKLOG.md` §12, affected modules per finding | targeted tests per slice (not run in audit) |
| Future roadmap and core / built-in plugin / `milly_extras` split (21.12.2026) | `docs/ROADMAP.md` §18 | `docs/BACKLOG.md` §9–§10 (AI interaction language added 21.12.2026, see ROADMAP §18.6), `docs/BASES.md`, `docs/UI-ROADMAP.md` | docs checks; targeted tests per slice |
| Architecture boundaries / debt | `docs/ARCHITECTURE.md` | `health/tests/architecture.rs`, `docs/ROADMAP.md` §14C | `cargo test -p aquilum-health --test architecture --test dependencies` |
| Vendored forks / vendor allowlist | `docs/VENDOR.md` | `health/tests/vendor.rs`, workspace `[patch]` tables | `cargo test -p aquilum-health --test vendor` |
| Plugin contract / host API | `aquilum-app/api/src/lib.rs` | `kernel/src/lib.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel` |
| Plugin system (runtime/packages/profile/lock/cache/catalog/GitHub/update permission diff) | `aquilum-app/plugin-system/src/lib.rs` | `native/src/plugin_*.rs` adapters (e.g. `plugin_update.rs` labels), `native/src/plugins.rs` wrapper | `cargo test -p milly-plugin-system`, `cargo test -p aquilum-native plugins` |
| Editor pure primitives (change/history/document indexes+checkpoints/table/highlight/markdown inline+blocks/regex patterns) | `aquilum-app/editor/src/lib.rs` | `native/src/ui/editor/{change,history,caret}.rs`, `native/src/ui/editor/document/{lines,blocks,heights,sparse,checkpoints,scan,estimate,window,ranges,align}.rs`, `native/src/ui/editor/widget/ime.rs` excerpt call, `native/src/ui/editor/table/*.rs`, `native/src/ui/editor/table/session/*.rs`, `native/src/ui/editor/highlight/mod.rs`, `native/src/ui/editor/widget/suggest/highlight.rs`, `native/src/ui/editor/markdown/{inline,mark,reveal}.rs`, `native/src/ui/editor/markdown/blocks/*.rs`, `native/src/ui/editor/widget/pairs.rs`, `native/src/ui/editor/widget/suggest/context.rs`, `native/src/ui/editor/widget/outline/{item,indent,paste,numbering,newline}.rs` adapters, `native/src/patterns.rs` regex adapter | `cargo test -p milly-editor`, `cargo test -p aquilum-native --lib ui::editor::`, `cargo test -p aquilum-native app::tests::replace` |
| Commands / events / settings registry | `kernel/src/{command,event,settings}.rs` | `api/src/lib.rs` | `cargo test -p milly-kernel` |
| Built-in plugin | `native/src/plugins.rs` | `native/src/app/{init,plugins}.rs` | `cargo test -p aquilum-native plugins` |
| Vault Lua pack | `kernel/src/lua.rs` | `native/src/plugins.rs`, `docs/LUA-PLUGINS.md` | `cargo test -p milly-kernel lua`, `cargo test -p aquilum-native a_lua_pack` |
| View slots / hits | `kernel/src/views.rs`, `api/src/lib.rs` | `native/src/app/root_ui.rs`, `native/src/ui/shell.rs`, `docs/PLUGIN-UI.md` | `snapshot`, `plugins` |
| Plugin tabs / omnibox (API v15, E2) | `docs/adr/ADR-0067-plugin-tabs-and-omnibox.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua}.rs`, `native/src/app/plugin_tabs.rs`, `native/src/ui/plugin_view.rs`, `milly-extras/plugins/today.panel` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib app::tests::plugin_tabs`, `cargo test -p aquilum-native --lib ui::plugin_view` |
| Base view / requires | `plugins/bases/src/{base,lib,table}.rs` | `kernel/src/base_views.rs`, `docs/BASES.md` | `cargo test -p milly-plugin-bases`, `kernel views` |
| Vault profile / lock | `native/src/{vault_profile,plugin_lock}.rs` | `native/src/app/{init,plugins}.rs`, `docs/VAULT-PROFILE.md` | `vault_profile`, `plugin_lock`, `plugins` |
| Custom / Obsidian theme | `native/src/vault_theme.rs` | `native/src/ui/theme/*`, `docs/VAULT-PROFILE.md` | `cargo test -p aquilum-native vault_theme` |
| Catalog / install | `native/src/plugin_catalog.rs` | `native/src/app/settings/catalog.rs`, `docs/PLUGIN-CATALOG.md` | `plugin_catalog`, `settings` |
| Editor UI presentation primitives (`Fonts`, frame layout, paint geometry, media line model) | `aquilum-app/editor-ui/src/lib.rs` | `native/src/ui/editor/markdown/{metrics,blocks/frame,paint}.rs`, `native/src/ui/editor/embed/media/{markdown,format}.rs` adapters | `cargo test -p milly-editor-ui` |
| Mermaid syntax compliance and future updates | `docs/MERMAID-COMPLIANCE.md`, `docs/MERMAID-NEXT.md` | `native/src/ui/editor/embed/mermaid/**`, `export/src/rich.rs`, `vault_test/Notes/Галерея Mermaid.md`, `vault_test/Notes/Mermaid — новые семейства.md` | `cargo test -p aquilum-native --lib ui::editor::embed::mermaid`, `cargo test -p milly-export` |
| Note graph primitives (snapshot decode, queries, camera, raster) | `aquilum-app/graph/src/lib.rs` | `native/src/graph.rs` adapter, `native/src/ui/graph/*`, `native/src/app/graph_page/*` | `cargo test -p milly-graph`, `cargo test -p aquilum-native graph` |
| Fling / touch inertia physics (trail, spline, Windows glide) | `aquilum-app/fling/src/lib.rs` | `native/src/fling.rs` adapter, `native/src/host/touch/detector.rs`, `native/src/touchpad/*` | `cargo test -p milly-fling`, `cargo test -p aquilum-native host::touch` |
| Android IME synchronization state (mirror, session, neutral edits) | `aquilum-app/ime/src/lib.rs` | `native/src/ime_sync.rs` adapter, `native/src/android/ime.rs`, `native/src/host/ime.rs` | `cargo test -p milly-ime`, `cargo test -p aquilum-native ime_sync` |
| Date/time formatting, calendar names and template placeholders | `aquilum-app/time/src/lib.rs` | `native/src/{dates,placeholders}.rs` locale adapters, `core/src/text/mod.rs` calendar re-export | `cargo test -p milly-time`, `cargo test -p aquilum-core --lib dateformat` |
| Keyboard/pointer/gesture command mapping | `aquilum-app/keymap/src/lib.rs` | `native/src/ui/keymap.rs` adapter, `native/src/host/{keyboard,pointer,touch}`, `native/src/ui/settings/schema/data.rs` | `cargo test -p milly-keymap`, `cargo test -p aquilum-native --lib ui::keymap` |
| Encrypted app-level secret store (envelope, platform keys, MCP/cloud token sealing) | `aquilum-app/secrets/src/lib.rs` | `native/src/secrets.rs` re-export adapter, `native/src/app/{init,plugins}.rs`, `native/src/app/settings/github.rs`, `core/src/settings/manager.rs`, `sync/src/account.rs`, `core/src/mcp/stdio.rs` | `cargo test -p milly-secrets`, `cargo test -p aquilum-native secret`, `cargo test -p aquilum-core settings::manager`, `cargo test -p milly-sync oauth` |
| Book parsing / reading flow (DOM, FB2/EPUB/MOBI, CFI, hyphenation) | `aquilum-app/reader/src/lib.rs` | `native/src/reader/mod.rs` adapter, `native/src/reader/{page,pdf,quotes,session}/*` | `cargo test -p milly-reader`, `cargo test -p aquilum-native reader` |
| Cover pattern model/rasterizer/motion/selection (colors, calc, gradients, catalogue, tiling, city/dreams/tunnel, pattern ids) | `aquilum-app/cover/src/lib.rs` | `native/src/cover/{raster,motion}.rs` adapters, `native/src/cover/{mod,jobs}.rs`, `native/src/render/mod.rs` pixel helpers | `cargo test -p milly-cover`, `cargo test -p aquilum-native cover` |
| Per-vault custom theme and profiles (TOML, Obsidian import, validation, contrast/density) | `aquilum-app/theme/src/lib.rs` | `native/src/vault_theme.rs` adapter, `native/src/ui/theme/{colors,contrast,density}.rs`, `docs/VAULT-PROFILE.md` | `cargo test -p milly-theme`, `cargo test -p aquilum-native vault_theme` |
| UI animation profiles (Style, duration/travel scaling, progress helpers) | `aquilum-app/motion/src/lib.rs` | `native/src/ui/motion.rs` adapter + design-token timings, `native/src/ui/widgets/*`, `native/src/ui/settings/*` | `cargo test -p milly-motion`, `cargo test -p aquilum-native --lib ui::motion` |
| Frame metrics, summary and replay scenarios (mean/percentiles, metrics JSON, scroll/fling/graph/focus) | `aquilum-app/replay/src/lib.rs` | `native/src/{replay,stats,metrics}.rs` adapters, `native/src/args.rs`, `native/src/host/*`, `scripts/` | `cargo test -p milly-replay` |
| Localization runtime and embedded locales (ru/en, plurals, interpolation; planned language-extensibility refactor in `BACKLOG.md` §9) | `aquilum-app/i18n/src/lib.rs` | `i18n/assets/locales/{en,ru}.json`, `native/src/i18n.rs` adapter (test lock), `native/src/ui/*` | `cargo test -p milly-i18n`, `cargo test -p aquilum-native ui::keymap` |
| Standalone note transfer into a vault (plan and filesystem execution) | `aquilum-app/core/src/files/transfer.rs` | `native/src/transfer.rs` adapter (cleanup warnings), `native/src/app/note_page/transfer.rs` | `cargo test -p aquilum-core files::transfer`, `cargo test -p aquilum-native app::tests::notes::transfer` |
| Vault path helpers (join/relative/absolute/percent decode/Android tree folders) | `aquilum-app/core/src/paths.rs` | `native/src/paths.rs` adapter, `native/src/{navigation,session,vault_files}.rs`, `native/src/android/documents.rs` | `cargo test -p aquilum-core paths::` |
| Query ranking (prefix-first, case-insensitive) | `aquilum-app/core/src/text/rank.rs` | `native/src/rank.rs` adapter, `native/src/{cover\mod,ui\menu\layer}.rs`, `core/src/frontmatter\mod.rs` | `cargo test -p aquilum-core text::rank` |
| Vault frontmatter keys, field parsing/setters, templates and page parsing | `aquilum-app/core/src/frontmatter/{mod,fields}.rs` | `native/src/frontmatter.rs` adapter, `native/src/app/{book,reader,note_page,templates}/*`, `native/src/ui/editor/*` | `cargo test -p aquilum-core frontmatter` |
| History diff presentation (line changes, hunk expansion) | `aquilum-app/core/src/history/diff.rs` | `native/src/history/diff.rs` adapter, `native/src/app/history/version.rs`, `native/src/ui/backlinks/version.rs` | `cargo test -p aquilum-core history::diff` |
| Unlinked mentions in Backlinks | `aquilum-app/core/src/search/wiki/mentions.rs` | `native/src/links/panel.rs`, `native/src/ui/backlinks/list.rs`, `native/src/app/panel/{mod,open,outline}.rs` | `cargo test -p aquilum-core --lib search::wiki::mentions`, `cargo test -p aquilum-native --lib links::panel`, `cargo test -p aquilum-native --lib app::tests::panels::links` |
| MCP action journal and confirmations | `aquilum-app/core/src/mcp/{journal.rs,tools/mod.rs,mod.rs}` | `core/src/app_core.rs` (`CoreEvent::McpConfirmation`, `McpJournalChanged`), `native/src/ui/settings/schema/mcp.rs`, `native/src/app/{core_events,confirm}.rs`, `native/src/app/settings/{action,apply,mod}.rs` | `cargo test -p aquilum-core --lib mcp::`, `cargo test -p aquilum-native --lib app::tests::mcp`, `cargo test -p aquilum-native --lib ui::settings::schema::tests` |
| Companion CLI and agent skill (E12) | `aquilum-app/cli/src/lib.rs`, `docs/CLI.md` | `skills/milly/SKILL.md`, core `mcp::invoke_confirmed` | `cargo test -p milly-cli`, `cargo clippy -p milly-cli --no-deps --locked -- -D warnings` |
| Quick capture / browser clipper (E4) | `aquilum-app/core/src/capture.rs`, `docs/CAPTURE.md` | `native/src/{args,instance,uri_scheme}.rs`, `native/src/app/capture.rs`, `native/src/host/{launch,manager}.rs`, `milly-extras/browser-extension` | `cargo test -p aquilum-core --lib capture`, `cargo test -p aquilum-native --lib a_quick_capture` |
| Editable Bases (table/list, formulas, summaries, groupBy, lossless YAML edit, commands, cell properties) | `aquilum-app/plugins/bases/src/{base,edit,list,table,filter}.rs` | `native/src/app/{plugins,tabs/open}.rs`, `native/src/ui/plugin_view.rs`, `docs/BASES.md` | `cargo test -p milly-plugin-bases`, `cargo test -p aquilum-native --lib an_editable_base_file`, `cargo test -p aquilum-native --lib a_base_with_formulas`, `cargo test -p aquilum-native --lib a_fenced_base_command`, `cargo test -p milly-kernel --lib views` |
| JSON Canvas preview and editing | `aquilum-app/plugins/canvas/src/{parse,scene,edit,lib}.rs` | `native/src/ui/plugin_view.rs`, `native/src/app/{tabs/open,plugins,file_menu,core_events}.rs`, `native/src/plugins.rs`, `native/src/ui/settings/schema/plugins.rs` | `cargo test -p milly-plugin-canvas`, `cargo test -p aquilum-native --lib a_canvas`, `cargo test -p aquilum-native --lib canvas_editing_moves`, `cargo test -p aquilum-native --lib ui::plugin_view` |
| Plugin safe mode, permission confirmations and journal | `aquilum-app/plugin-system/src/{plugin_policy,plugin_journal,vault_profile,plugin_runtime,plugin_catalog}.rs` | `native/src/plugins.rs`, `native/src/ui/settings/schema/plugins.rs`, `native/src/app/{plugins,extensions,confirm}.rs`, `native/src/app/settings/{catalog,github,apply,action}.rs`, `kernel/src/vault.rs` | `cargo test -p milly-plugin-system --lib`, `cargo test -p milly-kernel --lib`, `cargo test -p aquilum-native --lib plugin`, `cargo test -p aquilum-native --lib app::tests::{plugins,extensions}` |
| Atomic JSON state files (load, save with error reporting) | `aquilum-app/core/src/state_file.rs` | `native/src/state_file.rs` adapter (`report!` wrapper), `native/src/{navigation,window_state}.rs`, `native/src/interface/mod.rs`, `native/src/updater/attempts.rs` | `cargo test -p aquilum-core state_file`, `cargo test -p aquilum-native navigation::tests` |
| File/folder naming, attachment paths and rename targets (sanitize, reserved names, extension preservation, folder normalization, relative/URL resolution) | `aquilum-app/core/src/files/names.rs` | `native/src/file_ops.rs` and `native/src/vault_files.rs` re-exports, `native/src/app/*` | `cargo test -p aquilum-core files::names` |
| Pure sync protocol primitives | `aquilum-app/sync/src/lib.rs` | `core/src/sync/{remote,decide,progress,records,view,scan,oauth,account,dropbox,yandex}.rs`, `core/src/lib.rs` server alias; `core/src/search/note_date.rs` time delegate, `core/src/sync/dropbox/hash.rs` re-exports/adapters (remote contract/errors, HTTP retry/dialect and SQLite records store included) | `cargo test -p milly-sync`, `cargo test -p aquilum-core --lib sync::` |
| Byte-content abstraction / hashing | `aquilum-app/content/src/content.rs` | `core/src/text/mod.rs` re-export, `native/src/rope.rs` Content impl | `cargo test -p milly-content`, `cargo test -p aquilum-core text::` |
| Image captions / figures | `content/src/lib.rs` | `native/src/ui/editor/embed/media/*`, `native/src/ui/editor/document/embeds.rs`, `docs/IMAGES.md` | `cargo test -p milly-content`, `cargo test -p aquilum-native embed::media` |
| HTML/DOCX export | `export/src/lib.rs` | `native/src/app/note_page/export.rs`, `native/src/app/note_page/menu.rs` | `cargo test -p milly-export`, native `html_export`/`docx_export` filters |
| Settings UI | `native/src/ui/settings/schema/*` | `native/src/app/settings/*`, `docs/VISION.ru.md` | `cargo test -p aquilum-native settings` |
| Product vision / settings motion | `docs/VISION.ru.md` | `native/src/ui/settings/*`, `native/src/ui/motion.rs`, `native/src/ui/widgets/reveal.rs` | `cargo test -p aquilum-native --lib ui::motion`, `ui::lint`, `dialogs::settings_search` |
| Reader / books (quotes, source links, panel) | `native/src/app/reader/*`, `native/src/reader/{quotes,sources,session,pdf}/*` | `native/src/ui/reader/*`, `aquilum-app/plugins/books/src/lib.rs` | `cargo test -p aquilum-native --lib app::tests::reader`, `cargo test -p aquilum-native --lib reader::sources`, `cargo test -p milly-reader` |
| Multi-window / vault per window | `docs/adr/ADR-0026-multi-window.md` | `native/src/host/*`, `native/src/workspace.rs`, `native/src/session.rs`, `native/src/instance.rs` | `cargo test -p aquilum-native session` / `workspace::tests` / `instance::tests` |
| Plugin API v1 / typed ids | `docs/adr/ADR-0027-api-v1-typed-ids.md` | `api/src/*`, `kernel/src/*`, `plugins/*` | `cargo test -p milly-api`, `cargo test -p milly-kernel` |
| Mutating plugin events | `docs/adr/ADR-0028-mutating-events.md` | `api/src/*`, `kernel/src/event.rs`, `kernel/src/lib.rs`, `kernel/src/lua.rs` | `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib app::tests::plugins` |
| Persistent plugin settings | `docs/adr/ADR-0029-plugin-settings.md` | `kernel/src/settings.rs`, `native/src/plugin_settings.rs`, `native/src/app/settings/*` | `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib plugin_settings`, `cargo test -p aquilum-native --lib ui::settings` |
| Richer declarative settings (API v2) | `docs/adr/ADR-0030-richer-plugin-settings.md` | `api/src/lib.rs`, `kernel/src/settings.rs`, `kernel/src/lua.rs`, `native/src/ui/settings/schema/plugins.rs`, `native/src/app/settings/apply.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib plugin`, `cargo test -p aquilum-native --lib ui::settings` |
| Secret storage (API v3) | `docs/adr/ADR-0031-secret-storage.md` | `api/src/lib.rs`, `kernel/src/settings.rs`, `kernel/src/lua.rs`, `native/src/secrets.rs`, `native/src/ui/settings/controls/secret.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib secret` |
| Owner-scoped plugin secrets (API v16) | `docs/adr/ADR-0069-owner-scoped-secrets.md` | `kernel/src/{settings,lib,lua}.rs`, `docs/LUA-PLUGINS.md` | `cargo test -p milly-kernel --lib`, `cargo test -p milly-api` |
| Versioned vault writes (API v17) | `docs/adr/ADR-0070-versioned-vault-writes.md` | `api/src/lib.rs`, `kernel/src/vault.rs`, `plugins/bases/src/lib.rs`, `native/src/plugins.rs` | `cargo test -p milly-kernel --lib`, `cargo test -p milly-plugin-bases --lib` |
| Command hit arguments (API v18) | `docs/adr/ADR-0075-command-hit-arguments.md` | `api/src/lib.rs`, `kernel/src/{lib,lua}.rs`, `native/src/app/plugins.rs` | `cargo test -p milly-kernel --lib lua`, `cargo test -p aquilum-native --lib a_scene_command_hit` |
| Plugin package v2 / assets | `docs/adr/ADR-0032-plugin-package-v2.md` | `api/src/manifest.rs`, `native/src/plugin_package.rs`, `native/src/plugin_catalog.rs` | `cargo test -p milly-api`, `cargo test -p aquilum-native --lib plugin_package`, `cargo test -p aquilum-native --lib plugin_catalog` |
| GitHub plugin source (W7.56) | `docs/adr/ADR-0033-github-plugin-source.md` | `native/src/plugin_github.rs`, `native/src/app/settings/github.rs`, `native/src/ui/settings/schema/plugins.rs`, `docs/GITHUB-PLUGINS.md` | `cargo test -p aquilum-native --lib plugin_github`, `cargo test -p aquilum-native --lib github` |
| Plugin platform expansion (W7.57+) | `docs/PLUGIN-ROADMAP.md` | `docs/NEXT.md` | per-slice filters (`ui::settings`, `app::tests::plugins`, `plugin_catalog`, `plugin_settings`) |
| Inline tags / tag panel | `docs/adr/ADR-0036-inline-tags.md` | `content/src/tags.rs`, `native/src/links/tags.rs`, `native/src/links/panel.rs`, `native/src/app/panel/open.rs` | `cargo test -p milly-content`, `cargo test -p aquilum-native --lib links::tags` |
| Regex search | `docs/adr/ADR-0037-regex-search.md` | `native/src/app/search/regex.rs`, `native/src/app/search/render.rs`, `native/src/ui/search/input.rs` | `cargo test -p aquilum-native --lib app::tests::panels::search`, `cargo test -p aquilum-native --lib app::search::regex::tests` |
| Regex replace | `docs/adr/ADR-0038-regex-replace.md` | `native/src/app/replace.rs`, `native/src/ui/editor/widget/find.rs` | `cargo test -p aquilum-native --lib app::tests::replace_folder` |
| Regex find | `docs/adr/ADR-0039-regex-find.md` | `native/src/ui/editor/widget/find.rs`, `native/src/app/find.rs`, `native/src/patterns.rs` | `cargo test -p aquilum-native --lib app::tests::notes::find` |
| Multi-select tabs | `docs/adr/ADR-0040-multi-select-tabs.md` | `native/src/tabs/mod.rs`, `native/src/ui/titlebar/tab.rs`, `native/src/app/tabs/titlebar.rs` | `cargo test -p aquilum-native --lib app::tests::dialogs::tabs`, `cargo test -p aquilum-native --lib tabs::tests` |
| Active plugin versions (API v6) | `docs/adr/ADR-0041-active-plugin-versions.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua,base_views}.rs`, `plugins/bases/src/{base,table}.rs`, `native/src/plugins.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p milly-plugin-bases`, `cargo test -p aquilum-native --lib app::tests::plugins::a_base_requirement` |
| Render context wrapper (API v7) | `docs/adr/ADR-0042-render-context-wrapper.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua,base_views}.rs`, `plugins/*/src/lib.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p milly-plugin-bases` |
| Cancellable subscriptions (API v8) | `docs/adr/ADR-0043-cancellable-subscriptions.md` | `api/src/lib.rs`, `kernel/src/{command,event,settings,views,base_views,renderer,speech}.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel` |
| Task blocks and scene hits (API v9) | `docs/adr/ADR-0060-task-blocks-and-scene-hits.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua,tasks}.rs`, `native/src/app/embeds/{mod,resolver}.rs`, `native/src/ui/editor/embed/scene.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib task` |
| Neighbor links and open hits (API v10) | `docs/adr/ADR-0061-neighbor-links.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua,links}.rs`, `native/src/app/embeds/resolver.rs`, `native/src/ui/editor/embed/scene.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel`, `cargo test -p aquilum-native --lib task_hits` |
| Today clock and note mtime (API v11) | `docs/adr/ADR-0062-today-clock-and-note-mtime.md` | `api/src/lib.rs`, `kernel/src/{renderer,lua,notes}.rs`, `native/src/app/embeds/resolver.rs` | `cargo test -p milly-api`, `cargo test -p milly-kernel` |
| Inbox triage block actions (API v12) | `docs/adr/ADR-0063-inbox-triage-block-actions.md` | `core/src/inbox.rs`, `native/src/app/inbox.rs`, `native/src/ui/editor/embed/scene.rs`, `milly-extras/plugins/inbox.panel` | `cargo test -p aquilum-core --lib inbox`, `cargo test -p aquilum-native --lib inbox_triage` |
| FSRS card review hits (API v13) | `docs/adr/ADR-0064-fsrs-card-review-hits.md` | `core/src/fsrs.rs`, `native/src/app/fsrs.rs`, `native/src/ui/editor/embed/scene.rs`, `milly-extras/plugins/fsrs.panel` | `cargo test -p aquilum-core --lib fsrs`, `cargo test -p aquilum-native --lib card_review` |
| Vim mode (E5) | `docs/VIM.md` | `editor/src/vim.rs`, `native/src/ui/editor/widget/vim.rs`, `native/src/app/vim.rs`, `native/src/plugins.rs` | `cargo test -p milly-editor --lib vim`, `cargo test -p aquilum-native --lib vim_mode_is_opt_in` |
| Git capability/panel (API v14, E6) | `docs/adr/ADR-0065-git-plugin-capability.md` | `core/src/git.rs`, `kernel/src/vault.rs`, `plugins/git/src/lib.rs`, `native/src/plugins.rs`, `docs/GIT.md` | `cargo test -p aquilum-core --lib git`, `cargo test -p milly-plugin-git`, `cargo test -p milly-kernel --lib git_operations`, `cargo test -p aquilum-native --lib panels::git` |
| Local semantic search (E8) | `docs/SEMANTIC.md` | `core/src/semantic.rs`, `native/src/app/search/**`, `cli/src/lib.rs`, `docs/CLI.md` | `cargo test -p aquilum-core --lib semantic`, `cargo test -p milly-cli --locked semantic`, `cargo test -p aquilum-native --lib panels::search`, `cargo test -p aquilum-native --lib semantic_settings` |
| OCR and local transcription (E9) | `docs/INGEST.md` | `core/src/ingest.rs`, `speech/src/file.rs`, `cli/src/lib.rs`, `docs/CLI.md` | `cargo test -p aquilum-core --lib ingest`, `cargo test -p milly-speech file`, `cargo test -p milly-cli --locked ingest` |
| Localization metadata and locale fallback (BACKLOG §9) | `docs/adr/ADR-0066-language-locale-metadata.md` | `i18n/src/lib.rs`, `time/src/locale.rs`, `native/src/{dates,placeholders}.rs`, `cli/src/lib.rs` | `cargo test -p milly-i18n`, `cargo test -p milly-time`, `cargo test -p milly-cli i18n` |
| Speech engine crate and model/plugin contracts | `docs/adr/ADR-0068-speech-crate-and-model-contracts.md` | `speech/src/*`, `core/src/speech/*`, `native/src/dictation/*` | `cargo test -p milly-speech`, `cargo test -p aquilum-core --lib speech` |
| Public release preparation | `docs/RELEASE.md` | `docs/NEXT.md` | manual release checklist |
| Passive discoverability / directory submissions | `docs/DISCOVERABILITY.md` | README / README.ru | checklist only |
| Core file/search behavior | `aquilum-app/core/src/**` | only if changing core | `cargo test -p aquilum-core` |
| Design system for agents | `docs/DESIGN.md` | `docs/UI-AUDIT.md`, `docs/UI-ROADMAP.md` | `cargo test -p aquilum-native --lib ui::lint` |
| Syncthing conflict copies (detection, notice, banner actions, undo) | `docs/SYNCTHING.md` | `native/src/app/note_page/syncthing.rs`, `core/src/files/names.rs`, `native/src/ui/note/error.rs` | `cargo test -p aquilum-core --lib files::names`, `cargo test -p aquilum-native --lib app::tests::syncthing` |
| UX scenarios and 0.7.x -> 0.8.0 UX line | `docs/UX-AUDIT.md`, `docs/UX-ROADMAP.md` | `docs/DESIGN.md`, command palette (`native/src/app/palette.rs`, `keymap/src/table.rs`) | `cargo test -p milly-keymap`, `cargo test -p aquilum-native --lib app::tests::palette` |

## Commands

```bash
cd aquilum-app

# Fast compile feedback
cargo check -p milly-api -p milly-kernel -p milly-plugin-bases

# Targeted tests
cargo test -p milly-kernel lua
cargo test -p milly-cli
cargo test -p aquilum-native plugins
cargo test -p aquilum-native --lib plugin_github
cargo test -p aquilum-native html_export
cargo test -p aquilum-native docx_export
cargo test -p aquilum-native snapshot

# Before push
cargo check --workspace
cargo deny check
```

## Do not

- Do not read `native/vendor/**` or patch vendor crates.
- Do not rename/move `aquilum-*` crates or reformat upstream code.
- Do not run the full workspace test suite for a one-file change; use a filter.
- Do not add a new dependency before checking `[workspace.dependencies]`.

## Invariants

- `api` → `kernel` → `native`; plugins depend only on `api`.
- AGPL-3.0-only; no MIT SDK or §7 exception.
- `API_VERSION` changes only with an ADR.
- New code comments are English. Existing Russian comments are not translated.
- Every plugin id is unique; built-in ids are reserved.

## Known debt

- `native` is still a large monolith. Extract pure logic into focused crates
  (`milly-content` / `milly-export` / `milly-graph` / `milly-fling` /
  `milly-ime` / `milly-time` / `milly-keymap` / `milly-secrets` /
  `milly-reader` / `milly-cover` / `milly-theme` / `milly-motion` /
  `milly-replay` / `milly-i18n` / `milly-plugin-system`) alongside it, not by
  mass moves;
  `native/src/{graph,fling,ime_sync,dates,placeholders,secrets,vault_theme,replay,stats,metrics,i18n,paths,rank,frontmatter,state_file}.rs`,
  `native/src/ui/{keymap,motion}.rs`, `native/src/history/diff.rs`,
  `native/src/reader/mod.rs` and `native/src/cover/{raster,motion}.rs` are the
  thin adapters for the extracted crates.
- Plugin lifecycle/subscriptions are owned by `milly-plugin-system` and the
  kernel registries; subscriptions are cancellable tokens (API v8, ADR-0043).
  API v9 adds indexed Markdown tasks to render contexts, Lua block needs,
  `ctx.tasks`/`ctx.dataview`, scene `hits`, and task hit toggles in fenced
  blocks (ADR-0060). API v10 adds active-note `document_path` and
  incoming/outgoing `links` plus `open:` hits in fenced blocks (ADR-0061).
  API v11 adds local `today`/`hour` context and `modified_ms` note metadata
  (ADR-0062).

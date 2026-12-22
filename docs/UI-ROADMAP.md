# UI roadmap — consistency and usability

Plan that follows the audit in [`UI-AUDIT.md`](UI-AUDIT.md). Each slice is one
focused commit with targeted tests; visual checks use the snapshot gallery and
the ignored `AQ_OUT` tests. The look is layered and platform-aware (see U3):
new designs and OS differences are added as token/profile layers.

## Order at a glance

| Slice | Task | Size | Status |
| --- | --- | --- | --- |
| U1 | States, danger confirmations, dialog headers, control chrome, shared empty state | M | done |
| U2 | Token hygiene: raw metrics/colours to tokens, border helper, token lint test | L | done |
| U3 | Platform appearance layer: `ui::platform` profile, per-OS token overrides, layered-look rules | S | done |
| U4 | Settings controls and rows: one trailing scale, field parity, steppers, switch focus | M | done |
| U5 | Typography scale: headings, captions, line heights that follow UI font size | M | done |
| U6 | Dialogs and modals: lookup titles, info/error dialog, widths, plugin view close, outside-click rules | M | done |
| U7 | Feedback and errors: queued notices, prominent errors, log-only failures surfaced | M | done |
| U8 | Keyboard and focus: focusable controls, focus rings, arrow-key menus | L | done |
| U9 | Menus and popups: entry data (shortcut/checked), icons in settings menus, row rhythm | S | done |
| U10 | Screen polish: inert replace rows, chips/icon metrics, compact-mode sizes, gallery review | M | done |
| U11 | Icon metric audit: base icon tokens and lint enforcement | S | done |
| U12 | Public design guide for plugin UI: slots, view bodies, scenes, tokens, limits | S | done |
| U13 | Theme authoring kit: starter export from current palette, validation before applying | M | done |
| U14 | Density profiles: Comfortable / Compact named token-scale layer in Settings | S | done |

## U1 — States, danger confirmations, headers, control chrome (done)

- Shared `ui::widgets::row_fill(hovered, selected)`: hover uses neutral
  `bg_surface_hover`, selected uses `bg_accent_subtle`; applied to
  `ItemButton` (plus accent icon/text when active), `DocumentItem`, file-tree
  rows, `ResultCard`.
- Counters/score captions use `text_muted` instead of ad-hoc `× 0.4` alpha.
- `TextButton` gains `Variant::Danger` (`paint_danger`, danger fill + red edge);
  `ConfirmDialog::danger` used for delete (files, workspaces), wipe
  (history/trash), plugin rollback and clear cache, graph reset.
- Dialog header and settings sub-header titles: primary text, semibold, shared
  leading.
- `Segmented` is 32px high (24px segment + 4px pad); `DropdownButton` uses the
  same surface/border as `InputBox` and a focus border when open; shared `Chip`
  is 24px (8px horizontal padding) with accent-tint selection.
- File-tree empty state matches the shared empty-state geometry (48px icon,
  centred text, token gap/padding); templates no longer double padding.
- Snapshot gallery covers `Variant::Danger`; unit test locks hover ≠ selected.

## U2 — Token hygiene and lint (done)

Part 1: added ui::lint tests (forbidden numeric Length::px, Stroke::new, multiply_alpha/with_alpha, literal Color::from_rgb* outside the painting whitelist; legacy size::ROUNDED_* banned) and tokenised the editor markdown/embed/table/media metrics, embed panel icons, backlinks version paddings, tab weight, graph label gap/settings width and picker spacing. Part 2: added style::inside_border/outside_border and replaced ~10 hand-inset border shapes (dialogs, update splash, reader toolbar, search cards, workspace rows, file-tree drop ring, book cover/thumb/action bar, focus rings); page-cover frame uses border_accent_subtle. Viewport-relative CSS tokens (search height 70vh, book cover clamp, editor max width 65ch) stay code-computed like the token engine does for dynamic units. Remaining raw paint lives only in whitelisted art/diagram/overlay modules.

- Replace the 128 non-diagram numeric constants (`editor/markdown/metrics.rs`,
  `editor/embed/metrics.rs`, media controls, table, dictation chips/segments,
  book/star/graph/search/plugin view) with `size::*`/`number::*` or component
  tokens; add missing token references so `build.rs` emits them.
- Pull editor typography from component tokens (heading 1/2 sizes, max width,
  list indent/padding, code radius) and use `--q-graph-settings-width`,
  `--q-search-height`, `--q-book-*` where re-implemented.
- Replace literal alpha derivations with semantic tokens where they exist
  (`text_muted`, `bg_accent_subtle`, `icon_muted`, ...); keep colour picker
  math, brand art and the Mermaid shading table on an explicit whitelist.
- Add one shared inside-border helper (rect inset −0.5, radius −0.5, 1px
  stroke) and use it at the 12 duplicated sites.
- Collapse `ROUNDED_*` usages into `RADIUS_*` (keep aliases generated), fix
  stale `variables.json`/`tokens:sync` comments or add the generator note.
- Add a unit test scanning non-test `src/ui`/`src/app` sources for forbidden
  raw colours/strokes/literal constants with a documented whitelist; wire into
  the native test tier.

## U3 — Platform appearance layer (done)

- Added `ui::platform::Platform` (`Windows`, `MacOs`, `Linux`, `Android`,
  `Other`) with `Platform::CURRENT` and profile methods: `window_chrome`,
  `own_window_controls`, `window_list_in_titlebar`, `primary_selection`,
  `is_mobile`, `is_mac`; OS-dependent shell checks in `titlebar/window.rs`,
  `header.rs` and `keymap/chord.rs` now go through the profile.
- `build.rs` compiles optional `assets/styles/platform/<os>.tokens` for the
  target OS only (`:root` overrides base tokens, `[data-theme="dark"]`
  adds dark-only values); seed files for windows/macos/linux/android mark
  the extension point without changing the current look.
- Documented the layered appearance model in `UI-AUDIT.md` so future looks
  and OS differences are token/profile layers, not widget rewrites.

## U4 — Settings controls and rows (done)

Part 1: SettingRow keeps controls beside the label up to half the row width; stepper buttons are 28px and sit beside a 32px field instead of inside it; Swatch shows the current colour with hover/focus; DropdownButton and Switch accept focus, open/toggle with Enter/Space (and Space character), show a focus ring.

Part 2: Switch track uses the 36x20 token size (16px handle, 2px inset); Switch and DropdownButton honour disabled state from `ctx.is_disabled()` (no focus/open/toggle, 50% opacity, disabled accessibility and default cursor) and `Switch::locked` wraps a disabled switch. `IconButton::stepper` keeps the 28px stepper while field `.inline()` clears stay at field content size. SecretField gained single-line editing parity: caret by char/word/home/end, Shift/pointer selection, select all, replace selection, Backspace/Delete, paste/IME and horizontal caret scrolling; selection/caret paint with tokens and the masked value never leaks plaintext. The note find bar uses one InputBox-based field builder for both find and replace rows (32px, shared icon/padding) while lookup `find_box` dialogs keep their 48px search field.

- One 32px trailing column for inputs, dropdowns, buttons, segmented and
  switches; stepper buttons at least 28px; remove the zig-zag when a 186px
  control falls under the label.
- `DropdownButton`: focusability, disabled state, keyboard opening, shared
  field chrome tokens (`INPUT_WIDTH` as a token).
- `Switch` token size/alignment and focus ring; `SecretField` text editing
  parity (selection/caret) or consistent focus ring; `Swatch` shows the current
  colour and hover/focus state.
- Unify `find_bar` (InputBox-based) with the other fields where practical.

## U5 — Typography scale (done)

- Added explicit `ui::text::TextRole` levels (`Title`, `Label`, `Description`,
  `Caption`, `Error`) exposed through `Label::role`; one `text::heading`
  primitive now drives dialog/settings/backlinks/workspaces section headings
  (semibold primary). Settings row labels are primary base, descriptions
  muted, captions small, errors danger (including the open-error page).
  Panel/list titles, menu items, workspace rows and search result titles use
  the label role; secondary text is reserved for secondary actions.
- Free-standing text line heights now derive from the configured UI font size
  (`Label` default/roles, `Caption` small scale, search marked layouts and
  snippets). Control line heights use `text::control_line_height` with token
  minimums; buttons, fields, dropdowns/segmented, menus, chips, document and
  workspace rows, search cards and file-tree rows grow instead of clipping
  across the 12–32 UI font-size range.
- Editor markdown headings read `EDITOR_HEADING_*_SIZE` component tokens
  scaled by the configured editor font size, locked by a metrics test.

## U6 — Dialogs and modals (done)

Part 1: PluginView closes only on the backdrop or Esc; clicks inside the scene card belong to the plugin.

Part 2: `dialog::header_with` is the one dialog/settings header (optional leading control, heading title, optional trailing close); `dialog::paint_card` is the shared card chrome used by both `Modal` and `Splash`. `InfoDialog` (role `Dialog`/`AlertDialog`, single primary action, header close) replaces the confirm layout for export, transfer and manual-update messages; confirmations keep cancel + confirm through `ConfirmDialog::{new,danger}` and the same `CONFIRM_DIALOG_WIDTH`. Lookup dialogs (Search, Goto Anything/Files, Replace, Templates) stay headerless search cards with an accessible modal title, a visible footer close button and their 48px search field. `PluginView` paints a close button and closes from it, the backdrop or Esc only; card clicks stay with the plugin. `Splash` uses a `--q-splash-width` token, `WorkspaceRow` uses `size::SIZE_24`, and plugin-view fallbacks use component tokens. Close affordances and outside-click rules are documented in `DESIGN.md`.

- One dialog header everywhere (settings sub-header uses shared header).
- Lookup dialogs keep the headerless search pattern but gain a consistent
  accessible title and optional close; document the pattern.
- Add a one-action info/error dialog (title + message + single close/retry)
  and move export/transfer/update failure dialogs there; keep confirmations
  separate with cancel + confirm.
- Confirm dialogs: consistent width token, no accidental outside-close for
  destructive forms if needed; close affordance rules.
- `PluginView`: close only via Esc, its close button or backdrop (not clicks
  inside the card). `Splash` reuses the dialog card chrome; `WorkspaceRow` and
  other fixed widths move to component tokens.

## U7 — Feedback and errors (done)

Part 1: the in-note save-error banner uses danger-coloured body text instead of a 12px tertiary caption.

Part 2: `app::notice::Notices` is one queued notice channel for the update bar, dictation errors and mutation failures; error notices use the danger text role and a 32px close action, and closing an error returns a queued update bar instead of clearing it. Save and open error pages share one `ControlSize::S` retry button. Mutation failures from note/folder creation, settings writes, trash/restore/wipe, book and cover import, replace-in-folder, background note saves and dictation device changes now produce visible notices (via `App::fail`/`queue_fail`) while still logging. The graph failure/filtered notice uses a real focusable `TextButton` child (Enter/Space and Click submit `GraphAction::Retry`/`ShowAll`), no longer a painted rectangle.

- Single queued notice/toast channel; update bar and dictation errors no
  longer overwrite each other.
- Save/open error banners use readable error text and one retry button size.
- Surface mutation failures that only hit the log (workspace actions, trash,
  export/import, settings writes) as notices.
- Graph failure notice uses a real button widget (focusable/accessible).

## U8 - Keyboard and focus (done)

Part 1: TextButton and IconButton accept keyboard focus (Tab/AT), activate with Enter or Space and draw the shared focus ring; click handling stays unchanged so dialogs keep Esc.

Part 2: one `widgets::focus_ring` helper and `widgets::activates_key` key check drive `TextButton`, `IconButton`, `DropdownButton`, `Switch`, `Swatch`, `ItemButton`, `DocumentItem`, shared and dictation `Chip`, `WorkspaceRow` and `WindowButton` (Enter/Space activation; non-interactive chips stay unfocusable). `Swatch` and `WindowButton` gained tooltips, `DropdownButton` and `Swatch` accessible labels. `Menu` now tracks enabled items and the current highlight for plain menus too (arrows wrap and skip disabled items; Enter chooses an item or opens a submenu; Esc closes). The host routes Up/Down/Enter to file, tab, sort, windows, settings and workspaces menus, and the focused `Menu` widget submits `MenuChoice::{Next,Previous,Open}` for direct key delivery; tests cover arrow stepping, disabled skipping, file/sort/tabs/windows/settings/workspaces menus and focus activation of every listed control.

- Focusable controls with one focus ring: `TextButton`, `IconButton`,
  `ItemButton`, `DocumentItem`, `DropdownButton`, `Switch`, `Chip`,
  `WorkspaceRow`, `WindowButton`; Enter/Space activation.
- Arrow-key navigation (Up/Down/Enter/Esc) for every popup menu kind (file,
  tab, sort, windows, dropdown lists, settings menus, workspaces).
- Tooltips for icon-only/truncated controls; accessibility roles/labels audit.

## U9 - Menus and popups (done)

Part 1: settings Action::Menu items use Menu::entries with their icons and disabled state.

Part 2: `Entry` gains optional `shortcut` and `checked` data plus a builder (`Entry::new(...).icon(...).disabled(...).divided(...).shortcut(...).checked(...)`) used by file, note, book, editor, panel, dictation, workspace and settings menus in place of parallel tuple reshaping; per-row checked marks render in the shared check column and shortcuts draw as muted captions at the right edge. Menu rows use the `MENU_ROW_HEIGHT` component token (28px; `SUGGEST_ROW_HEIGHT` aligned to 28px), while list rows stay 32px, and the rule is documented in `DESIGN.md`.

- Extend `Entry` with optional shortcut and checked fields; map settings
  `Action::Menu` to icon-bearing entries; unify menu row height (28px) vs
  list rows (32px) and document the rule.
- Remove parallel tuple reshaping in note/file/editor menus where a shared
  entry builder fits.

## U10 - Screen polish (done)

Part 1: replace-in-folder preview rows use the new read-only `DocumentItem::plain`: no hover fill, no pointer cursor, no focus target, no Enter/Space/click/context actions or accessibility Click action. `DocumentItem::heading` is read-only too; interactive rows stay `DocumentItem::new`/`with_selection`. Tests cover widget actions and the live replace dialog (clicking a preview row keeps the dialog unchanged).

Part 2: `ui::widgets::Chip` is the single pill primitive for filter chips (`Chip::new`) and the dictation capsule (`Chip::warning` for the non-interactive warning pill, `Chip::link` for the focusable accent link), replacing the deleted `ui/dictation/chip.rs`. All pills are 24px high with shared `CHIP_HEIGHT`/`CHIP_PADDING_X`/`CHIP_ICON_SIZE`/`CHIP_ICON_STROKE` tokens; markdown tag pills use the same height and horizontal padding. Icon glyphs use component tokens per family: tab and tab-close `TAB_ICON_*` (16/1.6), window controls `WINDOW_ICON_*` (12/1.2), reader page navigation `READER_PAGE_ICON_*` (24/2), graph notice `GRAPH_NOTICE_ICON_*` (24/1.6), dictation capsule `DICTATION_ICON_*` (16 desktop / 20 large, stroke 2), chip icons `CHIP_ICON_*` (16/1.6).

Part 3: compact/touch sizes promote through `ControlSize::fit()/touch_target`: small icon buttons promote via `Xs.fit()` (40px on touch), steppers keep 28px on desktop and get a 40px touch box, switches keep the 36x20 track inside a 40x40 touch box, segmented controls derive their height from `ControlSize::S.fit()` (40px on touch), swatches follow the field content (24px on touch), and the new `ControlSize::touch_target` documents the desktop-preserving promotion. Compact layout hides controls by stashing them; a test verifies hidden compact tab-list/window-list/focus-mode controls are stashed and refuse forced focus, and regain focus when the layout expands.

Part 4: regenerated the snapshot gallery in light/dark (local ignored `screenshots/after/u10/`) and added the visual review checklist below.

- Read-only list rows without hover/pointer/focus/action affordance for
  replace previews.
- One shared chip/pill primitive and metrics for filters, markdown tags and
  dictation chips.
- Icon glyph sizes/strokes per control family tokenised and documented.
- Compact/mobile sizes promote consistently; hidden controls stay unfocusable;
  touch targets checked.
- Snapshot gallery regenerated; visual review checklist maintained below.

## Visual review checklist (UI slices)

- Run `cargo test -p aquilum-native --lib ui::lint` and targeted widget/screen
  tests before rendering.
- Render the gallery into gitignored `screenshots/after/<slice>/`
  (`AQUILUM_SNAPSHOTS=<dir> cargo test -p aquilum-native snapshot_tree_menu_dialog -- --ignored --nocapture`)
  and review both light and dark themes, including the 1.75/1.84 scale shots.
- Check shell/titlebar/tabs (icons, close affordance), sidebar/file tree, panel
  chips and rows, settings controls (switch, segmented, swatch, stepper,
  dropdown, secret field), dialogs (Confirm/Info/lookup), dictation capsule and
  replace preview/empty states.
- States: idle, hover, selected/current, focus ring and disabled are visually
  distinct; menus are 28px rows, lists 32px, chips/tags 24px.
- Text: role/contrast hierarchy, truncation and wrapping at UI font sizes
  12-32 without clipping fixed-height controls.
- Compact/phone width: drawer/scrim behavior, hidden controls stashed, touch
  targets at least 40px where promoted, no clipped controls; also verify
  platform-specific window chrome decisions through `ui::platform`.
- Keep review screenshots local only (`screenshots/before/` and
  `screenshots/after/` are gitignored); never commit images other than the
  visual-regression references under `aquilum-app/native/testdata/visual/`.
- Full `visual_regression` is a gate only when the changed screen is covered by
  committed reference frames; freeze the UI and run it once (compare or refresh,
  not both). Popups/dialogs outside the reference frames need a targeted snapshot
  or app test instead.

## U11 - Icon metric audit (done)

Part 1: `components.tokens` now declares one base icon metric table (`ICON_XS/S/M/M_STRONG/L/XL` size and stroke tokens, plus `FIELD_ICON_STROKE`, `EMPTY_STATE_ICON_STROKE`). Component tokens (`WINDOW_ICON_*`, `TAB_ICON_*`, `CHIP_ICON_*`, `ICON_BUTTON_ICON_*`, `BUTTON_ICON_*`, `READER_PAGE_ICON_*`, `GRAPH_NOTICE_ICON_*`, `INPUT_ICON_SIZE`, `EMPTY_STATE_ICON_SIZE`, `SIDEBAR_ICON_SIZE`) alias the base table where they match. Remaining direct icon metrics in file-tree rows, item buttons, menu icons/checks, metadata toggles, search cards/results, settings indicators, workspace rows, find/search field icons and note error icons now use the same tokens instead of literals.

Part 2: `ui::lint::icon_sizes_and_strokes_come_from_tokens` scans every `IconView::new(...)` and `.draw(painter, ...)` call in non-test UI/app code and fails when the size or stroke argument contains a numeric literal. Unit tests lock the base table values and component aliases; the existing token lint stays green.

- One base icon size/stroke table in `components.tokens`; component tokens
  alias it.
- No literal sizes/strokes in `IconView::new` or icon draw calls; enforced by
  `ui::lint`.
- Icon metrics documented in `DESIGN.md` and `UI-AUDIT.md`.

## U12 - Public design guide for plugin UI (done)

Added [`PLUGIN-UI.md`](PLUGIN-UI.md): static view bodies (`Text`/`Button`/`Row`), slots and structured `ViewEvent` hits, scene layout/chrome limits from `ui/plugin_view.rs` (margin, padding, card radius, no upscaling, close button/backdrop/Esc), supported `SceneItem` kinds, image rules (inline/absolute local, no network), and the exact `Brush::Token` palette accepted by `ui/scene_paint.rs`. `scene_paint::HOST_UI_TOKENS` is the canonical token list and a test keeps it in sync with the guide; `DESIGN.md`, `LUA-PLUGINS.md` and `INDEX.md` link to it.

- Plugin author guide covering slots, scenes, view bodies and host tokens.
- Scene token list has one source (`HOST_UI_TOKENS`) checked against the guide.
- Linked from the design guide, Lua plugin docs and docs index.

## U13 - Theme authoring kit (done)

Part 1: `VaultTheme::starter(dark, palette)` captures every supported colour from the current light/dark resolved palette (including accent recolouring) into `.milly/themes/<name>/theme.toml`; `VaultTheme::save` validates and writes the file atomically. Settings -> Appearance adds **Export starter theme**, which writes `.milly/themes/starter/theme.toml` and confirms the path in the queued notice channel.

Part 2: `VaultTheme::validate` checks custom themes before applying: invalid colour values are errors, low-contrast text pairs (primary/editor >= 4.5, secondary/link >= 3.0 when both sides are explicit) are errors, and missing tokens are warnings because they inherit the built-in palette. `VaultTheme::load` now runs validation and returns diagnostics alongside the readable theme; the settings export refuses invalid themes. Tests cover starter completeness for both palettes, validation diagnostics, save/load round-trips, unsafe/built-in names and the live Settings action.

- Starter theme export from the current light/dark palette with all colour tokens filled in.
- Custom theme validation for invalid colours, contrast and missing tokens before applying.
- Settings -> Appearance export action with a queued info confirmation.

## U14 - Density profiles (done)

Added `ui::theme::Density` with two named profiles backed by component tokens (`DENSITY_COMFORTABLE = 1`, `DENSITY_COMPACT = 0.9`). The profile is stored in `UiSettings.density` and chosen in Settings -> Appearance as a segmented control (Comfortable / Compact, localized). `App::scale()` applies the profile factor once on top of the interface scale, so spacing and control sizes derived from tokens scale together with no per-widget overrides; changing the profile restyles and requests a window rescale, while Comfortable remains the default to preserve existing layout and touch targets. Tests lock the token factors, the settings row and the rescale outcome.

- Named Comfortable / Compact density profiles on top of tokens, not widget tweaks.
- User setting in Settings -> Appearance with live rescale after applying.
- Token factor test, settings schema test and app rescale test.

## Follow-up - Reopen closed tab (done)

Added a `ReopenTab` global command bound to `Ctrl/Cmd+Shift+T` (listed and
rebindable in Settings -> Shortcuts). `Tabs` keeps the last 20 closed non-empty
tabs; reopening works LIFO, replaces an active empty tab, focuses an equivalent
already-open note/graph/feed/plugin tab instead of duplicating it, and skips
notes/books whose files disappeared or plugin tabs whose plugin is disabled.
Both note-tab and non-note-tab context menus list **Reopen closed tab** with the
shortcut hint and disable it when the closed stack is empty. Tests cover the
keymap binding, tab-stack behavior, the native command path and both tab
context menus.

## Follow-up - Colored Markdown highlights (done)

Added colored highlight syntax shared by editor and exporters through `milly-content::highlight`: Obsidian emoji prefixes, brace aliases (English/Russian aliases and `{#rrggbb}`), marker hiding/reveal in live preview/reading, source-mode raw Markdown, and protected regions (code fences, inline code, math, frontmatter, links). Six `--q-highlight-*` component tokens define light/dark highlight colors and paint through the existing soft highlight alpha; HTML and DOCX exports use the same resolved colors.

Interactive assist reuses `widget/suggest`: typing `==` over a selection wraps it, an empty selection inserts `====` with the caret inside, and both open the variant menu; `=={` opens brace completion for named aliases and complete `#rrggbb` custom colors; Esc leaves defaults; Backspace on an empty pair removes both pairs; guards skip code/math/frontmatter/links and prose comparisons; pair + chosen marker collapse to one undo step. The suggestion menu uses `Entry::swatch` with the active theme's `theme::highlight` color for each of the seven options (default and six named colors), with a seven-row cap so all are visible. The editor context menu also has a Formatting entry with Bold/Italic/Strikethrough/Inline code and a nested Highlight color submenu using the same active-theme swatches plus a checked current color; choosing a color changes or unwraps an existing highlight and uses the same guards/undo behavior. The submenu's Custom color item opens the shared color picker seeded with the current highlight color and previews `{#rrggbb}` live while dragging; closing commits one undo step and Back restores the original highlight. `VaultTheme` now exports and accepts all seven `highlight_*` tokens. `Ctrl/Cmd+Shift+H` toggles the default highlight on a selection or word under the caret and removes any active colored highlight. Menus with submenus support full keyboard navigation: Up/Down moves inside an open submenu, Enter/Right enters a submenu or activates its focused item, and Left/Esc backs out one level before closing. Back only removes a highlight picker when that picker is the active popup, so vault menu and rename dialogs keep their state. Tests cover parser aliases/fallbacks/protected ranges, reveal behavior, distinct theme renders, auto-pair/selection/brace and custom-hex/Esc/Backspace/guards/undo, menu swatches matching the active theme tokens, Formatting -> Highlight apply/change/toggle/custom-picker actions, keyboard navigation through the color submenu, the highlight shortcut, custom-theme highlight overrides, HTML/DOCX export, and Back over the highlight picker and vault dialogs.

## Visual regression in CI (done)

`visual_regression` renders the full design-system gallery and key app screens
(Chrome normal/focus/after, tree toolbar + sort menu, shortcuts settings,
search footer, Markdown editor/caret/end) in dark and light themes, comparing
all 78 frames against committed references in
`aquilum-app/native/testdata/visual`. Live cover animation time is frozen for
the gallery run, so frames are reproducible. Changed frames produce red-on-grey
diff PNGs, a per-frame report and failed test; CI uploads actual frames, diffs
and the report as the `visual-snapshots` artifact and writes the report to the
job summary. `AQUILUM_VISUAL_UPDATE=1` refreshes the committed references;
manual `workflow_dispatch` can render and upload fresh references for
cross-platform updates.

- Committed light/dark references for the gallery and key app screens.
- Pixel comparison test with channel tolerance, diff images and report.
- Dedicated CI workflow on UI-affecting paths plus a refresh path.

## Follow-up - Interface review polish (done)

Closed the three static findings from the better-interface pilot. The new-tab
page now uses the shared empty state: a document icon, a short title and hint,
one primary `Create note` action, one secondary `Open file…` action, and no
redundant `Close` link (the tab strip still closes the tab). The links panel
shows its mode heading and `backlinks.loading` while the first listing request
is in flight; a `panel_loading` flag is cleared when the matching result
arrives. Settings → AI agents (MCP) now uses `icons::NETWORK` instead of sharing
the Plugins plug icon. Tests: `the_links_panel_reports_loading_until_the_first_listing`;
the affected light/dark visual references were refreshed.

## Follow-up - Scroll regions and test repairs (done)

`ScrollArea` now forgets its published damage region when Masonry stashes it,
so a hidden compact settings pane cannot claim the visible detail pane's scroll
clip. Optimized scrolling in the settings dialog works again at narrow
high-DPI layouts, including the 2.625x audit case.

The density-profile row (U14) also exposed stale test assumptions: the color
picker and animations tests now scroll their controls into view, and the
night-theme test finds the theme segmented control by its option labels rather
than the first `Binding::Choice`. The quote line-box test now accepts a
selection that crosses a paragraph end (at least two full-width lines plus a
shorter line), matching the real layout. The Lua settings/event test counts
`settings_changed` events and checks the final value instead of comparing the
whole accumulated log, so a late file-watcher event cannot make it flaky.

## Follow-up - Regex search (done)

`Ctrl+O` now has a `Regex` toggle in the search field. It scans saved Markdown
bodies in the current scope in a background worker, skips YAML frontmatter and
defaults to case-insensitive multiline matching with inline flags. Results show
highlighted matches and open at the first match; an invalid pattern shows a
dedicated error state. The search index is not used in this mode. The gallery
search fixture uses the same search box.

## Follow-up - Regex replace in folder (done)

Replace in folder (`Ctrl+H`) reuses the same `Regex` toggle in its find field.
Preview counts regex matches, replacements expand captures (`$1`, `${name}`),
and invalid patterns show the shared invalid-regex state. The open note is
replaced through the editor as one undo step; other notes use the file gate and
undo journal. This reuses the existing lookup-dialog layout and the shared
search box toggle.

## Follow-up - Regex in the in-note find bar (done)

The in-note find bar (`Ctrl+F`) has the same `Regex` toggle beside the match
counter. Regex matches drive stepping and paragraph/table highlighting;
`Replace` and `Replace all` expand capture groups and remain one editor undo
step. An invalid pattern shows a short regex-error label in the counter. Regex
compilation and replacement now live in the shared `patterns` module.

## Follow-up - Multi-select tabs (done)

Ctrl/Cmd-click toggles a tab in the selection and Shift-click extends the range
from the anchor; modified clicks leave the active tab unchanged. Non-active
selected tabs use the accent-subtle surface, and selected tabs use accent
text/icon; the tab menu offers **Close selected tabs** and **Close other tabs**,
including on graph, book and empty tabs. A plain click clears the selection,
bulk close clears it and activates a surviving neighbour. The selection is
transient and is not saved in sessions.

## Follow-up - Guided empty states and hints (done)

The shared `search::empty_state_guided` component adds a left-aligned “What can
you do here” tips panel inside centered empty states and uses the
`EMPTY_STATE_GUIDE_WIDTH` token. The no-vault page, empty knowledge-base dialog
and empty templates dialog now explain concrete next steps. Settings gains a
non-interactive `Control::Note` row used by the Plugins guidance block and empty
states for an empty catalog, no loaded plugins, no plugin settings and no
matching plugin settings. Targeted app/schema tests and the light/dark
`no-vault` visual references were updated.

## Follow-up - Settings section intro cards (done)

Each settings section now opens with a shared intro card (`schema::intro` and
`layout::intro_widget`) containing a short localized page description and up to
two contextual quick actions. Actions cover opening the knowledge-base folder
(new `Action::OpenVaultFolder`), creating starter templates, refreshing/reloading
plugins, opening the trash folder, checking updates, exporting a starter theme
and dictation model download/cancel; plugin detail pages skip the generic card.
Schema tests check both languages, action states and platform conditions, app
tests cover quick-action execution, and the Settings shortcut visual references
were refreshed.

## Follow-up - Motion audit (done)

Menu rows and icon submenus animate hover/current highlight, workspace rows
fade their hover surface, and tabs fade hover and close controls using
`motion::FAST` and the master motion switch. Dialog lift uses
`motion::travel(SPACE_8)`; graph fades/camera settle and the busy spinner use
motion tokens. A new `ui::lint::animations_use_motion_tokens` check rejects raw
`Duration::from_*` literals and numeric animation timings/distances, with a
small explicit whitelist for gesture thresholds, timers, caret/copy feedback and
test snapshots.

## Follow-up - Plugin settings subpages (done)

The Plugins settings section is now a hub for catalog, GitHub and developer
controls, with a dedicated Installed plugins subpage. Its search filters
plugins by name/id/description/source and by their settings, naming matching
settings in the row; plugin detail pages filter and group their own settings
with the same query. `schema::breadcrumbs` renders `Plugins / Installed plugins
/ name` trails with `PluginHome` and `PluginInstalled` actions, and compact
back navigation follows hub → installed list → plugin detail.

## Follow-up - Settings groups and built-in plugins (done)

The Settings sidebar groups app sections under Settings, adds a Built-in
plugins group with a dedicated list page (search, state tags, toggles, and a
gear only for enabled plugins with native settings pages) and keeps the old
Available/Advanced plugin catalog under Third-party plugins. Speech owns the
Dictation page and Books owns the Reader page; enabled pages appear under the
Built-in plugins group and vanish when the plugin is disabled. The demo Hello
plugin was removed from the runtime and dependencies; Milly core stays hidden
from the list. Visual references for the settings screens were refreshed.

## Follow-up - Visual fixes (done)

App icons were regenerated from `docs/assets/branding/milly-app-icon.svg` with
transparent rounded corners (native PNGs, multi-size ICO, PNG-based ICNS and
branding previews). The built-in hello plugin no longer registers the demo
`hello.status` status-bar view. Right-panel mode buttons now wrap inside the
space left by the window-controls inset, so no icon is clipped in half and all
modes stay visible; the visual references were refreshed for the new header
and status bar.

## Follow-up - Available plugins and Advanced tab (done)

The Plugins section opens with two tabs (`Available` / `Advanced`). `Available`
merges installed plugins and catalog entries with state tags (enabled, disabled,
error, not installed), search across metadata and settings, an inline
enable/disable switch and a Settings button per installed row; catalog-only rows
offer Install/Update/Rollback. `Advanced` groups the GitHub source, catalog URL,
trust key, signature policy, developer folder, cache and reload controls. Plugin
detail pages use `Available / name` breadcrumbs, group settings without owner/key
noise (with the secret note once per group) and move id, source, permissions and
health into a Details block.

## Follow-up - Onboarding list (removed)

The first-run onboarding card was removed as unnecessary: the new tab always
shows the shared plain empty state with create/open actions. Its step state,
locale keys, `--q-onboarding-width` token and tests are gone; old interface
files remain compatible because unknown JSON fields are ignored.

## Follow-up - Reading presets and high-contrast profile (done)

Settings -> Reading opens with a preset dropdown (Compact / Balanced / Calm /
Custom) that applies text size, line height and column width while keeping the
font family and weight; manually edited values report Custom. Settings ->
Appearance adds Standard / High contrast (`ui.contrast`), backed by
`ui::theme::Contrast` and `--q-contrast-*` tokens applied after accent
recolouring and custom theme overrides; text, icons, borders and component
text/border tokens are strengthened for light and dark without changing the
standard palette or committed references. Tests cover preset selection and
custom state, live reading typography, schema/search rows, contrast ratios,
custom themes and the live toggle.

## Follow-up - Plugin lists and detail overview (done)

Plugin rows in Built-in plugins and Available use tokenised `PluginTile`
icons with semantic tones, real icons for the runtime built-ins and source
fallbacks for other plugins; state tags render as shared non-interactive
`Chip::badge` pills and errors remain red under the description. The plugin
detail page opens with an untitled overview card (large tile, name, status,
description, switch), a separate Actions row for catalog/GitHub/source
actions, grouped settings and Details on real manifest data. All existing
settings sections, the Available/Advanced install path and the two real
built-in settings pages stay in place; visual references for affected
settings screens were refreshed.

## Follow-up - Editor display and input options (done)

Settings -> Editor gains switches for line numbers, indent guides, inline title,
word/character counter, YAML properties (Visible / Hidden / Source), double
line break, auto-pair brackets and quotes, and spellcheck, while keeping the
existing font, width, highlighting and autocomplete rows. Line numbers use a
tokenised gutter that shifts layout and hit-testing; the counter is a
pointer-transparent bottom-right overlay showing words and characters excluding
frontmatter; YAML hidden/source and inline title/counter changes rebuild the
note live; spellcheck drives the system IME hint. Visual references for the
editor settings page and note screens were refreshed.

## Follow-up - Calm colour themes (done)

Appearance adds two built-in calm palettes: **Paper** (warm paper light) and
**Dusk** (muted green-slate dark). They override the semantic surface tokens
(canvas, surfaces, sidebar, tabs, dialog, blocks, code, settings panel, solid
and table borders) while keeping accent recolouring, high-contrast profiles
and explicit light/dark behaviour. The theme selector is now a six-option
dropdown so it fits compact screens; tests cover token differences, contrast,
accent recolouring, high contrast and live selection from Appearance.

## Follow-up - What's new dialog (done)

Settings → System adds a What's new button that opens a scrollable modal with
the latest non-empty section of the embedded `CHANGELOG.md`. Section headings
are localized, deferred items are omitted, and the dialog closes from its Done
button, header close or Escape; tests cover the changelog section selection,
localization, opening from Settings and both close paths.

## Follow-up - Daily notes feed (done)

The left rail gains a calendar button when the built-in Daily notes plugin is
enabled. It opens a separate Feed tab (`Content::Feed` / `Page::Feed`) listing
`YYYY-MM-DD*.md` notes from the vault root grouped by date newest-first, with
localized date headings, body previews as rows, click-to-open in a new tab and
a Today's note button backed by the `daily.open` plugin command; an empty state
explains how to start. Feed tabs persist via `TabKind::Feed`, and disabling the
plugin closes them and hides the rail button.

## New ideas / deepening (after U10)

- No open items: UI roadmap U1-U14, colored Markdown highlights, interface
  review polish, scroll-damage/test repairs and visual regression CI are
  complete.

# Milly design system — guide for AI agents

Mandatory reading before any UI change (widgets in `aquilum-app/native/src/ui/**`
and `src/app/**`). Companion docs: [`UI-AUDIT.md`](UI-AUDIT.md) (findings and
decisions), [`UI-ROADMAP.md`](UI-ROADMAP.md) (ordered slices U1-U14),
[`PLUGIN-UI.md`](PLUGIN-UI.md) (host look for plugin views and scenes).

## Appearance is layered

1. Base design tokens (`native/assets/styles/tokens/*.tokens`, compiled by
   `native/build.rs` into `ui::tokens`).
2. Dark theme (`themes/dark.tokens`).
3. Accent recolouring (`theme::recolor`).
4. Per-platform token overrides (`assets/styles/platform/<os>.tokens`,
   compiled only for the target OS).
5. Scoped vault theme and Obsidian import; UI scale, fonts and reading
   typography.
6. Selected vault CSS snippets (limited to the supported colour variables,
   layered over the resolved theme; toggles live in Appearance when the vault
   has snippet files).

A new look or an OS difference is a new token/theme layer or a platform
profile change — never a rewrite of screens or `cfg(target_os)` branches in
widgets.

## Hard rules

- **Tokens only.** Use `ui::tokens::{size, number, motion}` and `Theme` roles
  (`bg_*`, `text_*`, `icon_*`, `border_*`, `shadow_*`, component tokens).
  Raw numeric `Length::px`, `Stroke::new`, `multiply_alpha`/`with_alpha` on
  literals and literal `Color::from_rgb*` are forbidden outside the whitelist
  in `ui/lint.rs` (diagram engines, book art, media overlays and a few
  custom-painted editor/table details). General UI modules — plugin view,
  scene paint, player paint, file-tree ghost, window chrome, colour-picker
  paint and brand logos — stay inside the lint. `ui::lint` tests must stay
  green; do not widen the whitelist for new code.
- **Colour literals have their own guard.** `ui::lint::colours_and_alphas_come_from_tokens`
  rejects `Color::WHITE`/`Color::BLACK`, numeric `Color::from_rgb*`, literal
  `with_alpha`/`multiply_alpha` arguments and quoted `#rrggbb`/`#rrggbbaa`
  values outside diagram/editor paint modules, generated book art, brand logos
  and snapshot fixtures. Named calm theme palettes live in `semantic.tokens`
  (`--q-calm-paper-*`, `--q-calm-dusk-*`), picker chrome in
  `--q-color-picker-*`, plugin-view overlays in `--q-plugin-view-*`; screens
  never hard-code a colour.
- **Matte floating surfaces.** Menus, the compact editor capsule and
  dictation use the shared matte layer: `--q-matte-opacity` (96%) mixed over
  the surface colour in `--q-menu-bg`, `--q-capsule-bg` and `--q-dictation-bg`.
  Content-heavy dialogs keep a solid `--q-dialog-bg` (canvas in light,
  gray-750 in dark) so text never ghosts through; calm and custom vault themes
  keep the same split through `number::MATTE_OPACITY` and the shared
  `theme::apply_floating_surfaces` helper, and high contrast turns the
  translucent surfaces and `plugin_view_backdrop` opaque through the same
  helper with opacity 1.0. The editor
  canvas, sidebars and content panels stay opaque. Action buttons are flat
  matte: solid accent/danger fill with a token hover colour and hairline inner
  edge (`--q-button-primary-hover`, `--q-button-danger-hover`,
  `--q-button-edge`), no gloss gradients; floating shadows use the quieter
  two-layer `--q-elevation-float` and `--q-shadow-action*` tokens.
- **Legacy aliases:** use `size::RADIUS_*`, never `size::ROUNDED_*`
  (the lint fails on it).
- **Borders/rings:** use `style::inside_border(rect, radius)` and
  `style::outside_border(rect, radius)` instead of hand-inset shapes.
- **States are distinct:** use `widgets::row_fill(hovered, selected)` — hover
  is neutral `bg_surface_hover`, selected/current is `bg_accent_subtle`
  (disabled controls are inert: no pointer/keyboard activation, default cursor,
  `IconButton`, `TextButton` and `Segmented` expose disabled/toggled state to
  accessibility, and disabled buttons dim consistently, including white icon
  buttons; segmented controls use the shared 2px `focus_ring`, expose a
  `RadioGroup` with one `RadioButton` child per option (label, toggled state,
  bounds and disabled propagation), choose only on a segment press and ignore
  clicks outside their segments)
  (plus accent text/icon where it reads as selection). Destructive actions use
  `TextButton` `Variant::Danger` / `ConfirmDialog::danger`.
- **Platform profile:** OS-dependent shell decisions go through
  `ui::platform::Platform::CURRENT` (`window_chrome`, `own_window_controls`,
  `window_list_in_titlebar`, `primary_selection`, `is_mobile`,
  `is_mac`); density uses `ControlSize::fit()/touch()`. Do not add new
  `cfg(target_os)` checks for appearance.
- **Shared controls first:** before building a button, row, input, switch,
  dropdown, dialog, menu or empty state, reuse the shared widget from
  `ui/widgets/*`, `ui/settings/controls/*`, `ui/dialog/*`, `ui/menu/*`,
  `search::empty_state_with`. Empty states that explain a feature use
  `search::empty_state_guided` (title, description, shared “What can you do
  here” tips panel, optional action); settings-only guidance uses
  `Control::Note` rows in a block. New variants belong in the shared widget, not
  in a screen.
- **Right panel header:** its mode buttons wrap into rows inside the space left
  by the window-controls inset (`ui::controls_width`) instead of scrolling or
  clipping an icon in half; the header height follows its content.
- **Control scale:** fields/buttons/segmented are 32px high (`ControlSize::M/S`
  field metrics); chips/tags are 24px; icon buttons are 32px (small 24px,
  inline steppers 28px). Settings rows keep controls beside the label when
  they fit in half the row. Dense property-panel rows use 20px compact chips
  (`PROPERTY_CHIP_*` tokens), 24px dense fields (`PROPERTY_FIELD_*`) and
  `PROPERTY_ROW_PADDING` card padding; their add-value field sizes to its hint
  instead of a fixed box, and long values ellipsize.
- **Chips and pills:** use the shared `ui::widgets::Chip` (`Chip::new` for
  filter/toggle chips, `Chip::warning` for a non-interactive warning pill,
  `Chip::link` for a focusable accent link with a trailing arrow). Pills are
  24px high with `CHIP_PADDING_X` horizontal padding and `CHIP_ICON_*` icon
  metrics; inline markdown tag pills share `CHIP_HEIGHT`/`CHIP_PADDING_X`.
  Non-interactive chips never take focus, show a pointer cursor or draw a
  focus ring.
- **Floating capsules:** use the shared `ui::widgets::Capsule` inside
  `ui::widgets::FloatingDock` for floating action pills (pill radius, subtle
  `capsule_shadow`, `capsule_bg`, `capsule_padding_*`, `capsule_gap` and
  `capsule_divider` tokens; the dock is pointer-transparent outside the
  capsule). The compact/touch note page shows one restrained bottom-centered
  capsule: a Live/Source/Reading mode switcher plus a divider-gated edit group
  with Bold, Italic, note-link brackets and image upload. In Reading view only
  the mode switcher stays, and task checkboxes keep text selection rather than
  a pointer cursor or toggle affordance. The desktop note page keeps a small top-right
  capsule in the note toolbar with Live/Source/Reading icons plus a divider
  and the Focus mode icon (no text label outside the capsule and no duplicate
  formatting commands); mode switches are not repeated in the note actions
  menu, while keyboard shortcuts remain available. The active mode (and an
  active Focus toggle) uses `bg_accent_subtle` with `icon_accent`; inactive
  mode buttons stay muted. The reader toolbar uses the same Focus icon button.
  Do not grow either capsule into a crowded toolbar or duplicate desktop
  shortcuts on phones (shortcut hints stay hidden on touch and in compact
  editor, file and tab menus). On compact/touch layouts scrolling the note down
  hides the app titlebar, the note toolbar and the bottom capsule together;
  scrolling up, returning to the top or switching mode/tab restores them.
  Desktop never auto-hides the top navigation chrome.
- **Icon metrics:** one base table in `components.tokens` defines icon
  size/stroke pairs: `ICON_XS` 12/1.2, `ICON_S` 16/1.6, `ICON_M` 20/1.2
  (`ICON_M_STRONG` 20/1.6 for checks/metadata), `ICON_L` 24/2, `ICON_XL`
  48/1.4, plus `FIELD_ICON_STROKE` 1.4 and `EMPTY_STATE_ICON_STROKE` 1.4.
  Component tokens alias the table where they match: titlebar tab/close
  `TAB_ICON_*` (S), window controls `WINDOW_ICON_*` (XS), chip `CHIP_ICON_*`
  (S), icon button `ICON_BUTTON_ICON_*` (S), button `BUTTON_ICON_*` (M),
  reader page navigation `READER_PAGE_ICON_*` (L), graph notice
  `GRAPH_NOTICE_ICON_*` (L); dictation capsule keeps `DICTATION_ICON_*`
  (16px desktop / 20px large, stroke 2). Buttons and icon buttons keep
  `ControlSize::glyph` and their existing tokens. Never pass numeric size or
  stroke literals to `IconView::new` or an icon's `draw(painter, ...)` call;
  `ui::lint` enforces this.
- **Menus and lists:** menu rows are compact 28px (`MENU_ROW_HEIGHT`,
  `SUGGEST_ROW_HEIGHT`); list rows (settings, documents, file tree) are 32px.
  Build menu entries with `menu::Entry::new(...)` and its icon/disabled/
  divided/shortcut/checked builder methods; checked marks share one right-hand
  column and shortcuts use the muted small style. File and tab context menus
  share one `FileCommand` metadata source (labels, groups, disabled and
  shortcut resolution) instead of parallel command enums or magic row indices.
  Submenu vertical offsets come from the same `row_top` metrics helper that
  accounts for panel padding, row height, gaps and dividers, and a menu test
  compares the offset with the actual laid-out row position. Focusable rows
  (file tree, tabs, workspace rows) show the shared focus ring, handle
  Enter/Space activation, and open their context menu from the Menu key or
  Shift+F10; the editor and its title do the same at the caret/selection and
  expose `ShowContextMenu` to assistive technology together with tree rows,
  tabs and workspace rows.
- **Read-only preview rows:** lists of affected files in lookup dialogs
  (replace-in-folder) use `DocumentItem::plain`: no hover fill, pointer cursor,
  focus target or click/Enter/context actions. Only rows that actually navigate
  use interactive `DocumentItem::new`.
- **Settings navigation and plugin-owned settings:** the Settings navigation
  is built from rounded cards with uppercase section captions, divider-
  separated rows and trailing disclosure chevrons. The main **Settings** card
  lists application sections with **System** first plus **Built-in plugins**
  and **Third-party plugins** rows; those rows open the unified **Plugins**
  section in the matching scope (Built-in / Third-party). Below it, **Built-in
  plugins** and **Third-party plugins** cards list every enabled installed
  plugin except the hidden internal core (with or without settings); disabling
  a plugin removes its row and enabling it adds the row back. Each row opens
  that plugin's detail page with its overview, native intro and settings blocks
  (or registered settings) under the parent scope heading (`Built-in plugins` /
  `Third-party plugins`) with a back arrow in the detail header; no breadcrumb
  row repeats the plugin name. Pressing the Settings gear on
  a plugin row moves the navigation cursor to that plugin's entry in the
  sidebar plugin card and scrolls the sidebar so the plugin name is visible;
  the plugin-scope row (Built-in/Third-party plugins) is deactivated while a
  plugin page is open, and the detail pane switches to that plugin page with a
  back-arrow drill-down in the detail header on both wide and compact layouts.
  Global settings search skips
  plugin-owned sections and the plugin-list rows; plugin pages keep their own
  settings search. The Built-in / Third-party scope is chosen only from the
  Settings navigation rows, so the Plugins pages do not render a duplicate
  scope switch; the third-party page keeps its Available / Advanced tabs and
  the built-in page has no top tabs. Legacy saved `reading` opens Editor (Reading view follows
  editor typography); legacy `dictation`/`reader` reopen their plugin page
  when enabled; saved `builtin-plugins`/`third-party-plugins` open that scope.
  The internal core plugin stays hidden and the demo Hello plugin is no longer
  registered.
- **Settings window and controls:** on desktop Settings opens as its own
  resizable OS window (filled by the settings card, no extra move-grip button
  in the header). Dragging the header moves the OS window anywhere, including
  outside the main Milly window and across monitors; resizing the window
  reflows the two-column/compact panes live. In the wide two-column layout the
  header is split on the shared header line: the sidebar header keeps
  `Настройки` within the navigation column and the detail header shows the
  active page title (plugin-scope list name on plugin lists, plugin name on
  its page) with the close button within the detail column; both headers drag
  the window. The Settings header uses compact 4px vertical padding (40px tall
  on desktop) instead of the shared dialog header height so the title strip
  stays slim. Compact mode keeps the back arrow, title and close button in the
  detail header. Reading view uses the Editor font,
  line height and column width; the old Reading section is gone and the app has
  only the two shared font selectors (UI and Editor) plus the reader plugin's
  book font. Book progress is a Books plugin setting and the note progress
  caption appears only while that plugin is enabled. Numeric fields apply on
  Enter or focus loss (steppers and arrow keys apply immediately); spellcheck
  has a user exception dictionary in Editor settings
  (`editor.spellcheckExceptions`, matched case-insensitively and applied live).
- **Settings and motion:** Settings uses a fixed search field over grouped
  navigation. Wide windows show
  matching rows in the detail pane; compact windows replace the section list with
  results. Switching sections fades and slides the pane through `Reveal` using
  `motion::NORMAL` and `motion::travel(SPACE_8)`. Motion is governed by the
  `ui.animations` master switch plus the `ui.motion` profile (`swift`, `balanced`,
  `gentle`) applied through `motion::apply`; new transitions must use `motion::travel`
  and the motion tokens, never raw milliseconds. `ui::lint` rejects raw duration
  literals and numeric animation timings/distances outside the explicit timer,
  gesture and feedback whitelist; menu/row/tab hover responses use the FAST
  motion token and respect the master switch, and line-delta wheel scrolling
  jumps directly to its target when motion is off. The motion segmented thumb keeps
  advancing on a zero-length first frame and under the gentle profile so
  selecting "Мягкий"/"Soft" never sticks. Search results do not replay
  transitions on each keystroke. `Ctrl/Cmd+,` opens Settings with search focused;
  `Ctrl/Cmd+Shift+,` refocuses search (keeping the query and revealing the list
  pane on compact screens). Each section page opens with the shared intro card
  (`schema::intro` + `layout::intro_widget`): a short localized description and
  up to two contextual quick actions bound like ordinary settings buttons.
  Plugin scope (`Built-in` / `Third-party`) is chosen from the Settings
  navigation rows; third-party has `Available` / `Advanced` tabs. `Built-in` lists user-facing built-in plugins
  with state tags, an inline enable switch and a Settings button on enabled
  plugins that contribute settings. `Available` is one unified list of
  installed third-party and catalog plugins with state tags (enabled, disabled,
  error, not installed), an inline enable switch and a Settings button only on
  installed plugins that contribute settings; catalog-only rows offer
  Install/Update/Rollback. `Advanced` holds GitHub install plus catalog URL,
  trust key, signature policy, developer folder, cache and reload controls. The Plugins intro opens the
  separate **Extensions** window (`Open extension catalog`) with Plugins,
  Themes and Presets sections from the catalog: plugin rows offer Install/Update,
  theme rows show a 128x72 rounded preview image when the catalog preview has
  been cached and offer Install/Apply (installing a theme writes
  `.milly/themes/<id>/theme.toml` and selects it in the vault profile), and
  preset rows offer Apply profile (downloads `vault.toml` and replaces the
  vault profile, applying its theme and plugin selection live).
  Normal users never need to edit the catalog URL, trust key or refresh
  manually; the window refreshes on open and shows loading/error feedback.
  Plugin pages are reached from `Built-in` or `Available`, keep the parent
  scope heading and a compact back arrow in the detail header, group that
  plugin's settings without repeated owner/key metadata (secrets are explained
  once per group) and keep id, source, permissions and health in a separate
  Details block.
- **Loose-note transfer:** saving a separately opened `.md` into a vault uses
  the in-app searchable menu of the real vault's folder structure (or a vault
  chooser first when the window is single-file and several vaults are known);
  the note's own folder is never presented as a vault, OS folder pickers are
  not used for this action, and with no known vault the app asks to open or
  create one first. Single-file scopes keep their folder for attachments but
  do not register it as a known workspace.
- **Compact and touch:** explicit control sizes promote through
  `ControlSize::fit()/touch()/touch_target()`: small icon buttons promote to the
  40px touch control size, steppers keep 28px on desktop and get a 40px touch
  box, switches keep their 36x20 track inside a 40x40 touch box, segmented
  controls and fields follow the promoted control height, and swatches follow
  field content. Menu rows, file-tree rows, document/list rows and item rows
  use `ControlSize::Xs.fit()` as a height floor so desktop keeps 28/32px and
  touch reaches 40px. Controls hidden by compact/focus layouts are stashed and
  must not accept focus; never hide a control by zeroing its size. Compact and
  touch layouts hide desktop key hints in menus, command palette rows and
  lookup footers (the shortcut cheat sheet stays an explicit key reference).
- **Density profiles:** `ui::theme::Density::Comfortable` (1.0) and
  `Density::Compact` (0.9) are named scale factors backed by
  `DENSITY_COMFORTABLE`/`DENSITY_COMPACT` tokens and selected per user in
  Settings -> Appearance. The host applies the factor once on top of the
  interface scale (`App::scale()`), so spacing and control sizes scale together
  without per-widget branches; switching requests a window rescale. Keep
  Comfortable as the default on touch platforms. Do not implement density by
  editing individual widgets or spacing constants.
- **Contrast profiles:** `ui.contrast` selects `standard` (default) or `high`
  via `ui::theme::Contrast` and the Appearance segmented row. High contrast
  applies the `--q-contrast-*` text/editor/icon/border tokens after light/dark
  accent recolouring and custom vault theme overrides, strengthening the
  resolved theme without mutating the standard palette; changing it restyles
  live. Reading view reuses the Editor font selector and editor metrics; there
  is no separate Reading settings section.
- **Plugin rows and overview:** Settings plugin rows lead with a tokenised
  `ui::widgets::PluginTile` (32px; 40px on the detail overview) with a real
  icon and one of the semantic `PluginTone` tints (no raw colour literals;
  tile and ink tokens live in `components.tokens`). Built-in mappings cover the
  actual runtime plugins (Daily notes, Mermaid, Math, Bases, Dataview, Speech,
  Books); other sources fall back to package/source icons. State tags (`Enabled`,
  `Disabled`, `Error`, `Not installed`) render through the non-interactive
  `Chip::badge`, and load errors stay red under the description. The plugin
  detail page opens with an untitled compact overview card (no duplicated
  heading): large tile, name, state chip, description, overview switch and a
  separate `Actions` row for update/rollback/source actions; the plugin
  settings search lives in its own untitled card, followed by grouped settings
  and the `Details` block (id, source, version, health, permissions). The
  settings dialog header stays slim: small icon actions and 14px medium title
  labels, and plugin pages keep the parent scope heading instead of repeating
  the plugin name already shown in the sidebar and overview card. Only real
  plugin manifests and settings feed these rows; the sidebar lists settings
  pages only for enabled built-ins that actually own one.
- **Editor reading typography:** the live-preview editor uses soft standard
  ink (`--q-editor-text-opacity` = 80% of `text_primary`, full contrast token
  in the high-contrast profile) and comfortable 1.65 line height
  (`--q-editor-line-height`). Heading sizes come from
  `--q-editor-heading-{1..6}-size` (24/20/18/17/16/15 over 14 relative to the
  editor size, strictly decreasing so every level stands apart from body
  text). H1–H3 breathe through scaled component tokens
  (`--q-editor-heading-{1,2,3}-space-{top,bottom}`, 16/8, 12/6, 8/4 at
  default size; a heading at the very start/end of the note drops the outer
  margin), H4–H6 keep the plain line rhythm. Keep heading margins modest: the
  line height already separates blocks, headings should not form large empty
  gaps. List items use the existing
  `--q-editor-list-indent-width`/`--q-editor-list-padding-inline-start` tokens
  (24/16) plus a small `--q-editor-list-item-gap` (4) above and below each
  marker line; nested/continuation lines stay aligned with the hanging indent.
- **Editor options:** Settings -> Editor exposes line numbers, indent guides,
  inline title, the word/character counter, optional reading time, YAML
  properties (Visible / Hidden / Source), auto-pairing, spellcheck with its
  user exception dictionary, and double line break plus the existing input
  switches. Line numbers draw in a left gutter using
  `EDITOR_LINE_NUMBER_GAP` and `editor_line_number_color` and shift text, caret
  and hit-testing by the gutter width. The counter is the non-interactive
  `ui::note::Counter` overlay pinned to the bottom-right corner of the note
  (words / characters count the whole note text including frontmatter and line
  breaks, pointer-transparent). Enabling
  reading time appends `~N min read` (200 words per minute, rounded up) to the
  same overlay; it defaults off and is hidden with the counter on compact
  screens. YAML
  `visible` keeps the collapsible metadata toggle, `hidden` removes frontmatter
  from live preview and `source` shows the raw YAML block. Double line break
  off collapses empty lines in Markdown preview; on keeps them as vertical
  spacing between paragraphs (Source mode always shows raw lines). Spellcheck
  marks misspelled words with a subtle danger-coloured wavy underline in live
  preview and source mode and offers up to five corrections at the top of the
  editor context menu (clicking one replaces the word as an undoable edit).
  Headings and visible paragraphs are checked; frontmatter, code blocks and
  folded/embedded source lines (rendered tables, embeds) are skipped so hidden
  source text never draws underlines over the rendered block. User exception
  words are matched case-insensitively and applied live.
  On Windows the backend uses the system Spell Checking API with the installed
  Russian/English dictionaries; it still drives the system IME hint. Vertical
  arrow and page navigation skips embedded tables and media blocks
  (`skip_tables`/`skip_media`), so the caret never gets stuck inside a tall
  image; source-revealed image lines still navigate normally. Inserting an
  image on an empty paragraph or at the edge of a plain text line gives it its
  own block and leaves the caret on a fresh paragraph below it, so continued
  typing starts under the picture instead of extending the hidden image source
  line; inline list, quote and table-cell insertion keeps the caret after the
  inserted media. Right-clicking an image offers **Add/Edit caption** and
  **Remove caption**; caption text is edited in a small modal input dialog
  (Enter/Save applies one undoable line rewrite, Esc cancels, source stays
  hidden). In live preview and reading view captions render under the image
  frame, centered on the image width, wrapped there, in muted italic editor text
  at 86% size (minimum 10px), as plain caption text with no automatic figure
  number; image alignment moves image and caption together. Insertion writes
  the Obsidian `![[img.png]]` embed (only adding `|width` when the image is
  wider than the column), and `[[#fig:name]]` references show the plain caption
  in the editor and HTML/DOCX exports; figure lists are not appended. The note
  actions menu offers
  **Insert today's photos** only for dated daily notes in the configured
  Daily notes folder (and the legacy root daily note for the default folder):
  a multi-select image picker imports every chosen file through the existing
  attachment flow and inserts all image blocks in one edit (Android falls back
  to its single-file picker). A whole-line `![[note]]` embed renders as a framed page card
  with a clickable accent title and a short rendered excerpt: headings, bullets,
  tasks and internal links stay readable and links inside the excerpt navigate
  to their targets (frontmatter excluded, cached and invalidated when the
  referenced note changes). Non-media note embeds resolve synchronously so the
  live editor does not flash between a pending media probe and the card; a
  target that is not a note or does not resolve stays visible as its source.
  Auto-pairing
  off disables bracket/quote pairing while `==` highlight pairs still work.
- **Focus-mode navigators:** focus mode can use the free left/right page
  margins for two translucent overlays (`ui::note::focus_nav`): a chapter
  outline on the left (indented headings with `H1`-`H6` level badges, active
  chapter by scroll position, wheel scrolling when many headings, click to
  jump the heading to the top with the caret at line end) and a miniature
  rendered document map on the right (heading/paragraph/list/task/quote/callout/
  code/table/image/rule/formula/diagram blocks instead of raw Markdown text, a
  translucent viewport band when scrollable, click/drag to seek). Both use
  `bg_surface_overlay`/`border_subtle` panels, `text_tertiary`/`text_accent`
  ink and never cover the editor column; they hide in full-width mode or when
  the margin cannot fit them. Both navigators share one fixed group opacity
  (`focus_nav_opacity`, default 60%) so the note text stays visually dominant;
  there is no opacity slider in the note menu. The note menu shows checked
  **Chapter outline** and **Document map** toggles only in focus mode. All
  preferences persist in `interface.json`; old profiles get the default values
  (an older saved opacity is kept and clamped for compatibility). The outline
  hides when the note has no headings.
- **Paragraph and sentence focus:** two optional, off-by-default reading aids
  in the note menu (**Focus on paragraph**, **Focus on sentence**) dim the
  text outside the caret's paragraph or sentence to 32% ink without editing
  the file or animating (reduced-motion safe). Sentence boundaries come from
  `milly_editor::sentence::around` (`.`, `!`, `?`, `…` plus trailing
  terminators/quotes, followed by whitespace or paragraph end); paragraph focus
  keeps the whole caret line. The active mode shows a check mark; choosing it
  again or choosing the other mode updates the editor live, and the preference
  persists in `interface.json` (`focusScope`). It is disabled for single-line
  fields and skips dimming when the caret line is partially loaded.
- **Outline heading levels:** the focus-mode outline and the right-panel
  **Outline** tab show a `H1`-`H6` badge (`text::heading_level`,
  `heading_level_style`: 12px medium, 16px line) in a fixed 24px slot before
  each title while keeping relative-depth indentation and tree guides.
  `links::Item.level` preserves the original markdown heading level, and outline
  rows rebuild when the level changes.
- **Properties editor rows:** each frontmatter row is one framed card
  (`bg_surface`, `border_subtle`, `RADIUS_XL`, `SPACE_8` padding and gap); the
  key cell is a plain icon plus medium secondary label at `PROPERTY_KEY_WIDTH`
  with no nested frame, value inputs are unfilled compact fields, and the
  add-property form stretches across the panel (key picker, value field,
  submit/cancel) inside the same horizontal inset as the list so controls
  never overlap in the compact drawer. List chips wrap inside the available
  width (a long chip ellipsizes instead of overflowing), and nested mappings /
  block scalars (`key:` followed by indented mapping or `key: |` text) render
  as read-only rows with the `properties.editInSource` hint because the
  one-line scalar writer would flatten them; `note_fields` skips indented
  mapping lines so nested keys never appear as duplicate top-level rows.
  Indented block lists keep their block style when items are added or removed
  from the panel (an emptied list becomes inline `[]`), and the YAML writer
  replaces the whole continuation block without leaking old item lines.
- **Folder decor:** folder colors and icons live in
  `<vault>/.milly/folder-decor.json` (relative paths), so they travel with the
  vault across synced devices; the old app-data decor remains only as a
  fallback when the vault file is absent. The watcher reloads an open tree when
  that file changes, and folder renames/moves rewrite the relative paths.
- **Footnotes tab:** the right-sidebar **Footnotes** tab (`Mode::Footnotes`,
  `links::footnotes`) lists `[^id]: text` definitions outside frontmatter and
  fenced code, joins indented continuation lines, shows the `[^id]` reference
  in the row counter, and jumps/flashes the definition on activation. Its empty
  state uses `backlinks.footnotesEmpty`; tab visibility follows the configurable
  panel tabs (`footnotes` key), with a one-time migration from the previous
  default tab list (`panel_tabs_rev`).
- **Backlinks unlinked mentions:** the **Backlinks** tab lists linked mentions
  first, then an **Unlinked mentions** section for notes where the current
  title or frontmatter alias appears as plain text outside code, math, HTML,
  Markdown links/images, frontmatter and existing `[[...]]` links. Each row is
  a normal interactive `DocumentItem` (opens the source at the mention) with a
  trailing `IconButton` using `icons::LINK` and `backlinks.convertMention`;
  activating it opens the source and replaces the occurrence with `[[Title]]`
  or `[[Title|matched]]` as one undoable editor edit.
- **MCP confirmations, diff review and journal:** dangerous MCP tool calls with
  a textual proposal surface in a native window-sized review panel
  (`ui::dialog::diff`, not a plugin view), standalone or layered above the
  open Settings dialog. It shows the tool/files/workspace summary, every
  affected file with a change badge (changed/new/deleted) and each diff
  fragment with its line range, removed/added lines and an accept `Switch`
  (all fragments start accepted). Applying with some fragments off sends only
  the selected fragment ids, which are hash-checked against the proposed
  files; accepting all runs the tool's normal merge-safe path; Esc, backdrop
  or Cancel denies the call and an external edit conflicts instead of being
  overwritten. Operations without a textual preview (moves, renames, version
  naming, trash) keep the compact `ConfirmDialog::danger` fallback with the
  tool name, affected files and workspace. Settings -> MCP adds **Ask before
  changes** (`mcp.confirmWrites`) and an **Action journal** block: one
  read-only `Row` per recent call (monospace-free tool name as label,
  `time · workspace · files · error` description) with a `Row.tag` status chip
  (`Tone::Success` for ok, `Tone::Secondary` for pending, `Tone::Danger` for
  failed/denied), a **Roll back** button (hash-checked rollback snapshots for
  applied actions, cleared after rollback or on conflict) and a **Clear
  journal** button. Empty journals use a `Control::Note` row and
  `settings.mcp.journalEmpty`; all copy lives in the locale files.
- **Plugin safe mode and confirmations:** requesting dangerous plugin
  permissions uses the shared `ConfirmDialog::danger` (mounted in Settings or
  Extensions, or standalone) via `app::confirm::add_confirm_dialog`; cancelling
  grants nothing. Settings -> Plugins -> Advanced adds the **Safe mode**
  switch (`Setter::PluginSafeMode`) and a **Plugin journal** block with the
  same read-only rows/status tags/clear pattern as the MCP journal. Plugins
  missing grants show a **Needs permissions** `Row.tag` and an **Allow
  permissions** button (`Action::PluginGrant`); the plugin detail lists the
  missing permissions. Catalog/GitHub installs show one confirmation only when
  dangerous permissions are requested or added.
- **Editable Bases hits:** the built-in Bases scene keeps `Table` / `List`
  labels at the bottom with `HitRegion`s `base:view:*` (active view uses the
  `accent` token, inactive `text-muted`); table/list cells use
  `open:<note>` and `property:<note>:<key>` hits so clicking a value (including
  `formula.*` cells) opens the note in the shared Properties panel. Group
  headings span the table in `accent` and summary rows use `text` with a
  subtle grey row fill; list view uses `accent` group headings and `text-muted`
  summary lines. Errors use the same `notice` surface style with an accent
  border and an actionable hint.
- **Reader quotes/sources and contents panel:** an overlay sheet anchored inside
  the reader on `bg_surface` with `border_subtle` and `elevation_md`; the title
  uses `text_primary`, quote rows `text_secondary`, source and contents rows
  `text_accent`, and the empty state `text_tertiary`. Rows are single-line
  ellipsized (`ui::text::Line`) and keep the panel open after jumping. The
  reader actions menu toggles **Quotes and sources** (`reader.sources`) and,
  for flow books, **Contents** (`reader.contents`, chapters by heading or
  `Chapter N` fallback; PDFs omit it); link actions stay disabled until the
  reader knows a page/chapter/timestamp and everything stays behind the Books
  plugin gate.
- **Note graph:** nodes are draggable with mouse or touch: dragging a node
  moves it in graph coordinates without panning the camera, connected
  neighbours follow elastically with a decaying pull (two hops), hit-testing
  follows the moved position, and a plain click still opens the note
  (empty-space drags keep panning, wheel/pinch zoom is unchanged). Dragged
  nodes are rendered from their live positions instead of the baked original
  rows, so moving them never clips at invisible top/bottom bands. Dragged
  positions are remembered by note path across graph refreshes, view
  recreation and app restarts (stored in the window interface state and
  restored before the first frame); double-click still glides back to fit the
  graph, and **Reset graph settings** clears the saved positions and returns
  nodes to the default layout with a fit glide.
- **JSON Canvas editing:** canvas node cards use `surface`/`text`/`accent`
  tokens plus JSON Canvas colours; note cards show `status:` in `accent` and
  `#tags` in `text-muted`. A bottom toolbar row (`+ Text`, `+ Note`, `+ Link`,
  `Edge`, `Delete`, `Undo`, `Redo`, `text-muted`) exposes `canvas:action:*`
  hits; whole node cards are clickable/draggable (file and link cards open on
  click and move on drag) and edge midpoints use `canvas:edge:<id>|select` for
  selection. The selected node/edge gets an `accent` outline; canvas files open
  as regular editor-area preview tabs via the embedded `PluginView` (no modal
  overlay), so the sidebar/tabs stay usable while browsing files.
- **Attachments and new tabs:** clicking an image/video attachment in the file
  tree or following a wiki/relative attachment link opens it as a preview tab
  inside the editor area (embedded `Viewer`; the modal viewer remains only for
  path-less editor requests). Embedded images focus on open, zoom with the
  wheel around the pointer (0.25×–8×), pan by dragging and reset on double
  click; embedded video keeps player controls and its expand button opens the
  full-window player, returning focus to the editor preview on close. `.base`
  queries and `.canvas` boards are listed in the file tree by filename (next
  to Markdown notes and attachments) and likewise open as embedded
  editor-area preview tabs, so the sidebar and tab strip never disappear and
  the next vault file can be selected immediately; disabling the owning
  plugin closes its preview tab. Goto Anything lists every visible vault file
  (Markdown notes, attachments, `.base` and `.canvas`) so quick open matches
  the file tree. Escape/Back closes the active preview tab, and
  preview tabs follow renames, close on deletion and can be reopened. Non-media
  files still open with the OS handler. Middle-clicking a note or preview in
  the tree, search card or DocumentItem opens it in a new tab; double clicking
  an empty spot in the tab strip opens a new tab.
- **Dialogs:** shared `dialog::header_with` (optional leading control, primary
  semibold title, optional close) and `dialog::paint_card` (radius 12,
  `dialog_border`, float shadow; also used by `Splash`). `Modal::floating`
  skips the backdrop dim and outside-click dismissal and exposes
  `DialogMoved` via a `WindowDragArea` for in-window dialogs; desktop Settings
  instead uses `CardSize::Fill` in its own resizable OS window. Window card geometry
  comes from component tokens (`--q-dialog-window-max-width/-height`,
  `--q-dialog-window-{width,height}-ratio`, `--q-dialog-compact-height-ratio`,
  `--q-dialog-scale-shrink`); Settings and Search cards use
  `--q-settings-{width,height}-ratio`, `--q-settings-max-*` and
  `--q-search-height-ratio`/`--q-search-width`. Confirmations use
  `ConfirmDialog::{new,danger}` with cancel + confirm (no header close; Esc and
  the backdrop cancel, never confirm) and the `CONFIRM_DIALOG_WIDTH` token.
  Confirmation dialogs open with focus on **Cancel** (`DialogIds::cancel()`;
  Enter cancels instead of confirming), and `Variant::Danger` disables the
  modal-layer Enter shortcut (`enter_confirms = false`) so only an explicitly
  focused Confirm button can approve a destructive action; callers focus
  `ids.cancel()` after adding the layer. Two-way non-destructive choices use
  `ChoiceDialog` (cancel + secondary + primary, `CHOICE_DIALOG_WIDTH`, focus on
  Cancel, layer Enter disabled) so a destination is selected only from an
  explicitly focused action button; Esc/backdrop cancels. Switching vaults from
  a non-empty desktop window uses that dialog (**Open in this window** primary,
  **Open in a new window** secondary); empty windows, compact layouts and
  Android open directly in place, and a vault already shown in another window
  focuses that window with an info notice instead of duplicating it. `Modal::describe`
  attaches the body text as the dialog's accessible description, and
  Confirm/Info/Choice dialogs set it automatically.
  Info/error messages use `InfoDialog` (header close + one primary
  close/retry/download action; `Role::AlertDialog` for errors) and never reuse
  the confirm layout. Spotlight-style lookup dialogs (Search, Goto, Replace,
  Templates, Command palette) stay headerless (search box + footer hints) but
  keep an accessible modal title and a footer close button. The command palette
  lists app global commands, active plugin commands, formatting marks and
  editor actions (Upload image, Insert table, Insert frontmatter, Undo/Redo
  when history allows) for an editable note (not in Reading view/readers), and
  settings-section jumps as
  `ResultCard::command` rows with a leading icon, category caption and current
  shortcut on the right; typing filters by name, category or shortcut,
  disabled/context-free commands and plugin-gated settings pages are hidden,
  and running a command closes the palette before dispatching it.
  The shortcut cheat sheet (`Ctrl/Cmd+/`) reuses the same dialog shell in a
  read-only mode built from `keymap::groups()` so user overrides are always
  current; rows are inert (Enter/click keep the sheet open) and the footer only
  advertises navigation and close. `PluginView` closes from its close
  button, the backdrop or Esc, never from clicks inside the card. Modal layers
  trap Tab and Shift+Tab among their own focusable descendants (wrapping at
  both ends) so focus never reaches the window behind them; transient menus
  keep their own keyboard dismissal instead.
- **Typography:** use the explicit `text::TextRole` levels via `Label::role` /
  `text::heading` / `text::section`: **Title** is 16px semibold primary for
  dialog and screen titles; **Section** is 12px semibold secondary for block
  and side-panel headings (`text::section`); row labels are base (14px)
  primary; descriptions are muted; captions are small (12px scale); errors use
  danger text, never muted or caption styles. All roles scale with the
  configured UI font size (`Scale::Large`/`Base`/`Small`); free-standing line
  heights derive from it, and fixed-height controls use token minimums and
  grow instead of clipping (12–32). Descriptions and informational muted copy
  use `text_tertiary` (4.5:1+); `text_muted` stays for quiet decoration such as
  editor markers/graph heat. Resolved built-in and vault themes pass semantic
  accent/link/danger/success/warning text and icons through a contrast guard
  (4.5:1 text, 3:1 icons on canvas, surfaces, dialogs and subtle tints).
  Editor markdown headings use `EDITOR_HEADING_*_SIZE` component tokens.
- **Air in dialogs and settings:** dialog header/footer padding is 16px with a
  12px gap (`--q-dialog-padding`/`--q-dialog-gap`) and window bodies keep 24px
  side/bottom margins; Settings pages use 24px outer padding, cards and the
  intro use 20px inner padding, block titles align with card content, and
  label/description stacks get a 6px gap. Dense editor panels keep their
  existing rhythm; whitespace is added around content, never by shrinking
  controls or touch targets.
- **Color picker:** `ColorPicker` is a focused `ColorWell` layer with the
  shared `focus_ring`, accessible label/hint (`colorPicker.label/hint`) and
  hex value, and full keyboard control: keys 1–6 choose accent presets,
  arrows change saturation/brightness (Shift = fine step), Shift+Left/Right
  or Page Up/Down rotate hue, Enter applies and Esc closes. Its geometry, swatch size, gap, knob and hue bar come
  from `--q-color-picker-*` tokens; presets are the only colour data and still
  come from `accent_preset_*` tokens.
- **Focus and keyboard:** interactive controls are focusable, show the one
  shared `widgets::focus_ring` (`outside_border` + `border_focus_ring`), and
  activate with Enter/Space (`widgets::activates_key`); non-interactive chips
  do not take focus. Settings and menu sliders use the shared ring around the
  track; disabled sliders ignore pointer/keyboard/access actions, report
  disabled state and dim with the standard disabled look. Text fields and
  dropdowns keep the focused border plus the same shared outer ring. Titlebar tabs, the metadata toggle and dictation round
  buttons follow the same focus/Enter/Space contract. Every popup menu (file,
  tab, sort, windows, dropdowns, settings, workspaces) supports
  Up/Down/Enter/Esc with wrapping, skipping disabled items. Searchable menus
  keep displayed rows and keyboard-selectable rows separate: filtering skips
  disabled matches, the first selectable match is highlighted and scrolled
  into view immediately, and Enter always activates the visibly highlighted
  row (no matches means no Enter target). Menu items expose disabled state,
  checkable/selected state and their shortcut text to accessibility (disabled
  rows drop the click action and dim their check/chevron icon). Icon-only
  controls keep accessible labels and tooltips. Modal dialogs wrap Tab and
  Shift+Tab inside the dialog; Do not steal dialog focus on pointer down (Esc
  must keep closing the dialog).
- **Feedback:** inline/status errors for forms; one queued notice channel for
  global errors, update offers and mutation failures (errors use
  `TextRole::Error` and never clear a queued update bar); blocking failures use
  the one-action `InfoDialog`; save/open error retries use the same
  `ControlSize::S`; graph notice actions are real focusable buttons. File
  mutations (trash, move, wrap, rename, duplicate, dissolve, inbox move) push
  an undo notice with a `ControlSize::S` **Undo** action bound to the journal
  version observed before scheduling; Undo waits for queued disk work and
  ignores stale or failed operations so it cannot revert an earlier change.
  Plugin
  and catalog failures keep their reason visible and expose a **Retry** button
  (`PluginReload` / `CatalogRefresh`); Extensions marks failed plugin/theme
  rows with the failed indicator and inline reason while keeping the row
  action available to retry. Never report a failure only to the log when the
  user acted.

## Markdown highlights

- **Callouts:** typed `> [!type]` callouts render as tone-tinted rounded panels
  with an icon header, subtle divider and bold accent title; list callouts use
  the shared `RADIUS_MD` backdrop with a bold tone-coloured marker. Unknown
  types fall back to the note tone.
- Plain `==text==` is the default highlight. Colored highlights carry a marker
  immediately after the opening `==`: Obsidian-style emoji
  (`==🔴text==`, `==🟠text==`, `==🟡text==`, `==🔵text==`, `==🟢text==`,
  `==🟣text==`) or brace aliases (`=={default}text==`, `=={red}text==`,
  `=={orange}text==`, `=={yellow}text==`, `=={blue}text==`,
  `=={green}text==`, `=={purple}text==`). English and Russian aliases
  (`{красный}`, `{оранжевый}`, `{желтый}`/`{жёлтый}`, `{синий}`,
  `{зеленый}`/`{зелёный}`, `{фиолетовый}`) and `{#rrggbb}` are accepted.
- Markers are metadata and are hidden in live preview and reading mode; raw
  Markdown stays in source mode and all markers are revealed while the caret
  or selection touches the highlight. Unknown or unclosed markers fall back to
  the default highlight with their text visible.
- The parser skips code fences, inline code, math, frontmatter and links.
  Nested `**bold**`/`*italic*` inside a highlight keep their own spans.
- The seven highlight tones resolve through the active theme: six new
  `--q-highlight-*` component tokens (light 500, dark 400 ramps; yellow uses
  the shared yellow token) plus the existing `--q-list-callout-highlight` for
  the default tone. Paint uses the token at the shared soft alpha; HTML and
  DOCX exports and menu swatches use the same resolved values.
- Colored highlights are shared between editor and exporters through
  `milly-content::highlight` (marker syntax, aliases and the line scanner).
- Typing `==` over selected text wraps the selection (`==text==`) and opens
  the Highlight variant menu; on an empty selection it inserts `====` with the
  caret inside and opens the same menu. Esc leaves the default highlight,
  Enter/click inserts the chosen marker (emoji style by default), and Backspace
  on an empty pair removes both pairs. Typing `=={` inside the pair opens
  brace-style completion filtered by English/Russian aliases; choosing an
  option closes the brace and inserts the canonical alias. A complete
  six-digit `#rrggbb` query offers the matching custom color (with its resolved
  swatch); choosing it closes the brace and inserts the lowercase hex marker,
  keeping the pair and marker as one undo step. Code fences, inline
  code, math, frontmatter, links and prose comparisons like `a == b` never
  auto-trigger.
- The variant menu is the shared suggestion menu built from `Entry::swatch`:
  each option carries the active theme's `theme::highlight(color)` token as a
  color swatch, so light/dark tokens (and custom theme overrides) are visible
  directly in the menu. The menu allows seven rows so all tones are visible
  without scrolling. Pair creation, completion and the chosen marker collapse
  into one undo step; base auto-pairing and the marker selection use the same
  suggestion keyboard contract (arrows, PageUp/Down, Enter, Esc).
- The editor context menu appends **Formatting** in Markdown editors. It opens
  the formatting flyout **beside** the parent context menu (right, flipping
  left at the window edge) while the parent stays open; choosing an option
  closes both, and Esc backs out of the Highlight submenu, then the flyout,
  then the parent menu. The flyout holds Bold, Italic, Strikethrough, Inline
  code, Highlight, where Highlight carries a nested color submenu with the same
  active-theme swatches and a check next to the current highlight color. Choosing another
  color changes the marker in place (preserving emoji or brace style); choosing
  the active color unwraps the highlight. Highlighting a selection or the word
  under the caret uses the same code/math/frontmatter/link guards as typing
  assist and stays one undo step. Menu rows that open another menu use a
  disclosure chevron and a normal click/tap action so opening the context menu
  under the pointer never auto-opens the next level.
- The Highlight submenu ends with **Custom color…**, which opens the shared
  `ColorPicker` beside the menu seeded with the current highlight color. The
  editor previews `=={#rrggbb}text==` live while the picker changes; closing
  commits the final color as one undo step and Back cancels/restores the
  original highlight. Reopening the menu shows that custom color and check on
  the custom row. Custom themes also accept all seven `highlight_*` colors;
  starter export includes them.
- `Ctrl/Cmd+Shift+H` in the Markdown editor toggles the default highlight on the
  selection or word under the caret; pressing it inside any existing highlight
  (default, named, custom) removes the highlight. It is listed in Settings ->
  Shortcuts as Highlight / Подсветка.
- **Shortcut capture:** clicking a Settings -> Shortcuts button switches it to
  the primary capture button; while modifiers are held it shows the unfinished
  chord prefix (`Ctrl + Alt + …`, localized), replacing `Press keys…` until a
  complete key arrives. Escape cancels, a conflicting chord keeps capture active
  with the standard notice, and modifier changes update the prefix without
  stealing the next key from capture.
- Menus with submenus are fully keyboard-navigable: Up/Down moves the active
  list (main menu, or the open submenu once entered), Enter/Right opens a
  submenu or activates the focused color, and Left/Esc backs out of a submenu
  before a second Esc closes the menu. A submenu opens on its checked item (or
  the first row) and shows the keyboard highlight on the focused row.

## Before you finish a UI change

1. `cargo test -p aquilum-native --lib ui::lint` is green (tokens, aliases and
   icon size/stroke literals are guarded).
2. Targeted tests for touched widgets/screens pass
   (`ui::settings`, `ui::widgets`, `app::tests::dialogs`, etc.).
3. Visual check: render the snapshot gallery or relevant `AQ_OUT` snapshots
   (`AQUILUM_SNAPSHOTS=<dir> cargo test -p aquilum-native snapshot_tree_menu_dialog -- --ignored --nocapture`)
   and look at light and dark themes, desktop and compact. Keep before/after
   images on the local machine in the gitignored `screenshots/before/` and
   `screenshots/after/` folders at the repo root; never commit local review
   screenshots.
4. Visual regression: the committed reference frames live only in
   `aquilum-app/native/testdata/visual/` (gallery plus key app screens in both
   themes). CI runs `visual_regression`, compares pixels against them and
   uploads `actual/`, red-marked `diff/` images and `report.txt`. After an
   intentional UI change, refresh references with
   `AQUILUM_VISUAL_UPDATE=1 cargo test -p aquilum-native --lib visual_regression -- --ignored --nocapture`
   and commit the changed PNGs with the UI change. Run visual regression only
   when the change touches committed reference frames; freeze the UI first and
   run it once (compare or refresh, not both).
5. Update `docs/UI-ROADMAP.md` (slice status/notes) and, when a rule changes,
   this file and `UI-AUDIT.md` in the same commit.

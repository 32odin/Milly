# UI audit and design-system rules

Audit of the Milly desktop interface: token system, controls, screens,
dialogs, states and feedback. Companion plan: [`UI-ROADMAP.md`](UI-ROADMAP.md).
Sources: design tokens in `aquilum-app/native/assets/styles/tokens/*.tokens`
(compiled by `native/build.rs` into `ui::tokens::{Theme, size, number, motion}`),
widgets in `native/src/ui/widgets/`, screens in `native/src/ui/*` and
`native/src/app/*`.

## What already works

- A mature token pipeline: ~227 theme colours/shadows, spacing/radius/size
  scales, typography, motion and elevation tokens; light/dark themes and
  accent recolouring; scoped per-vault themes.
- Shared primitives exist and are used by the majority of screens:
  `TextButton`/`IconButton` with `ControlSize`, `Modal`/`ConfirmDialog`/
  `InfoDialog`, `Menu`, `ScrollArea`, `Label`/`Caption`/`kbd`, `Tip`,
  `Slot`/`Collapse`.
- Most layout spacing already references `size::SPACE_*`/`GAP_*` — literal
  `Length::px(<number>)` appears only three times outside tests.
- Visual token tests cover motion values, accent presets and theme contrast.

## Priority findings

1. **Hover and selection collapse into one state.**
   `sidebar-item-hover-bg` and `sidebar-item-active-bg` are the same token
   (`components.tokens`), so `ItemButton` and `DocumentItem` show identical
   hover and active rows. The file tree uses a third treatment (`bg_accent`
   × 0.1), `ResultCard` uses `search_result_bg_hover` for both hover and
   keyboard selection, and `WorkspaceRow`/menu items have their own.
2. **No destructive style, inconsistent confirmations.**
   `ConfirmDialog` always uses the accent `Primary` button for confirm, even
   for delete/wipe/rollback/clear-cache; several destructive actions have no
   confirmation at all (forget workspace, dissolve folder, clear token), and
   error/info dialogs reuse `ConfirmDialog`.
3. **Chip/tag scales and duplicate chip types (resolved in U10).**
   Shared `Chip` is now the one pill primitive (filters and dictation
   warning/link), 24px high with shared padding/icon tokens; markdown tag pills
   use the same height and padding; the separate dictation chip implementation
   was removed.
4. **Controls do not share one field/row rhythm.**
   Settings trailing controls are 32px (`InputBox`, `TextButton`), 30px
   (`Segmented`), 22px (`Switch`) or 20px (`IconButton::inline` stepper,
   swatch); `DropdownButton` looks different from `InputBox` (filled overlay
   vs surface + border, no focus/disabled state). Text inputs appear at 48,
   32 and 28px heights (search box, `InputBox`, filter box).
5. **A parallel raw-metrics layer bypasses tokens.**
   128 numeric visual constants outside the diagram engine (284 including
   Mermaid/math), e.g. `editor/markdown/metrics.rs` redefines spacing, radii
   and heading sizes that tokens already provide; 31 literal alpha
   multipliers (`multiply_alpha(0.4)`, ×0.1, ×0.15) instead of semantic roles;
   20 numeric strokes and 12 copies of the `inset(-0.5)` border pattern.
   Several component tokens are re-implemented in code (editor heading sizes,
   `--q-graph-settings-width`, `--q-search-height`, `--q-editor-max-width`).
6. **Typography hierarchy is flat and line heights ignore the UI font size.**
   Dialog and settings titles are 14px regular; section headings are 14px/600;
   panel headings 14px/500. Most one-line controls hard-code line height 20
   (`Style::ui(SIZE_20)`) while the UI font size is configurable 12–32.
7. **Dialog patterns differ.** Settings has a shared header plus a hand-built
   sub-header (56px vs 44px, different gaps/paddings); lookups are headerless
   search cards; confirm dialogs have no close button; error dialogs reuse the
   confirm layout; `Splash` and `PluginView` hand-paint dialog-like cards;
   `PluginView` closes on any pointer down inside.
8. **Empty and error states are fragmented.** Shared search empty state
   (48/48 icon, centred text, max width 250) vs file-tree empty state
   (40/28, non-centred) vs new-tab links vs open-error page (`Caption`
   tertiary text for errors); templates add a second 24px padding; save errors
   are a 12px tertiary caption; update bar and dictation error share one
   notice slot and clear each other.
9. **Keyboard/focus coverage is uneven.** Only a few controls accept focus and
   keys (`TextEditor`, `Menu`, `Slider`, `Segmented`, `Modal`, `SecretField`).
   Buttons, switches, dropdowns, chips and rows have no visible focus ring and
   cannot be reached by Tab; arrow-key navigation exists only for the main
   `Popup::Menu`, not for file/tab/sort/windows/dropdown menus.
10. **Menu/entry data is fragmented.** `Entry { label, icon, disabled, divided }`
    has no shortcut/checked fields; settings action menus open icon-less
    `Menu::new`; several callers reshape parallel vectors.
11. **Icon metrics vary by control family (resolved in U10/U11).** One base icon
    table (`ICON_XS` 12/1.2, `ICON_S` 16/1.6, `ICON_M` 20/1.2 with strong
    20/1.6, `ICON_L` 24/2, `ICON_XL` 48/1.4, field/empty stroke 1.4) drives
    component tokens: tab/tab-close 16/1.6, window controls 12/1.2, chips
    16/1.6, dictation 16 desktop / 20 large (stroke 2), reader page navigation
    24/2, graph notice 24/2; buttons/icon buttons keep `ControlSize::glyph` and
    their tokens. `ui::lint` rejects numeric size/stroke literals in
    `IconView::new` and icon draw calls.
12. **Design-system documentation and lint.** Addressed in U2/U3: `docs/DESIGN.md`
    is the mandatory agent guide, `ui::lint` guards raw colour/size constants and
    legacy aliases; the token headers still mention a `variables.json` generator
    that is not in this repository.

## Design rules (decisions)

- **States are distinct.** Every row/card/menu-like item: idle = transparent;
  hover = neutral surface hover; selected/current = accent tint
  (`bg_accent_subtle`) and accent text/icon where appropriate; destructive =
  danger fill. Use the shared `ui::widgets::row_fill(hovered, selected)`.
- **One control scale.** Trailing settings controls are 32px high (`ControlSize::M`
  field metrics); fields share the same surface, 1px border, radius 8, focus
  ring and disabled look. Chips/tags are 24px high and use the shared
  `ui::widgets::Chip` primitives (`CHIP_HEIGHT`, `CHIP_PADDING_X`,
  `CHIP_ICON_*`); inline markdown tags share the same chip height/padding.
  Icon glyphs follow the base `ICON_XS/S/M/M_STRONG/L/XL` table in
  `components.tokens` and the family aliases in `DESIGN.md` (tab/close 16/1.6,
  window 12/1.2, reader 24/2, graph notice 24/2, dictation 16 desktop / 20
  large with stroke 2, chip 16/1.6); numeric literals in `IconView::new` and
  icon draw calls are rejected by `ui::lint`. Read-only replace preview rows
  use `DocumentItem::plain` with no hover, pointer, focus or action affordance.
- **Compact and touch.** Explicit sizes promote through
  `ControlSize::fit()/touch()/touch_target()`; hidden compact/focus controls are
  stashed and refuse focus; touch targets promote to at least 40px (small icon
  buttons, steppers, switches, segmented controls).
- **Dialogs:** one shared header (`dialog::header_with`: optional leading, primary
  semibold title, optional close) and shared card (`dialog::paint_card`, radius 12,
  `dialog_border`, float shadow). Destructive confirmations use
  `ConfirmDialog::danger` (danger confirm button), confirmations keep cancel +
  confirm, and informational/error dialogs use `InfoDialog` (header close + one
  primary action). Esc/backdrop cancel confirmations, never confirm them.
- **Typography:** dialog/section titles are semibold primary text; labels are
  14px base; captions are the 12px small scale; error text never uses muted or
  caption styles. Line heights derive from the configured UI font size for
  free-standing text; fixed-height rows keep their token heights and clip only
  at the supported maximum.
- **Empty states:** one shared composition (`search::empty_state_with`): 48px
  icon, centred title/description (max width `EMPTY_STATE_WIDTH`), 12px gap,
  24px vertical padding, optional single primary action.
- **Feedback:** one notice channel with a queue (update bar and transient
  errors never clear each other); error notices use the readable danger text
  role; form/row errors stay inline; blocking failures use one error dialog
  with one dismiss action; mutation failures surface as notices while still
  logging; graph notice actions are real focusable buttons.
- **Tokens first:** visual values come from `ui::tokens` or component tokens.
  Raw colours/sizes/strokes are allowed only in the diagram engines
  (`editor/embed/mermaid/**`, `editor/embed/math/**`), brand/art modules
  (`icons/logos.rs`, `book/draw.rs`, `book/thumb.rs`, `book/star.rs`, colour
  picker math) and are guarded by a lint test.
- **Keyboard parity:** every interactive control is focusable, shows the one
  shared focus ring, and supports Enter/Space; all popup menus (file, tab,
  sort, windows, dropdowns, settings, workspaces) support Up/Down/Enter/Esc
  and skip disabled items; icon-only controls have labels and tooltips.
  Closed tabs can be reopened with `Ctrl/Cmd+Shift+T` (up to 20, skipping
  deleted files and disabled plugins; an already-open equivalent is focused).
- **Menus and lists:** menu entries carry icon, disabled, divided, shortcut
  and checked state through `Entry`'s builder; menu rows are 28px and list
  rows 32px; settings action menus use icon-bearing entries.
- **Intentional patterns are documented:** Spotlight-like headerless lookup
  dialogs (Search, Goto, Replace, Templates) stay headerless with a search box,
  footer hint row and footer close button, and keep a consistent accessible
  modal title.
- **Appearance is layered, not hard-coded.** The look of the app is assembled
  from ordered layers: base semantic tokens -> dark theme -> accent recolour ->
  per-platform token overrides (`assets/styles/platform/<os>.tokens`, compiled
  by `build.rs` for the target OS only) -> scoped vault theme -> UI scale,
  fonts and reading typography. Widgets consume semantic tokens and the
  shared control profile; they never branch on the OS for colours or spacing.
  A future redesign should be a new token/theme layer or a new control profile,
  not a rewrite of every screen.
- **Platform profile is explicit.** OS-dependent shell decisions (own window
  chrome, window list in the title bar, primary-selection conventions, mobile
  density hints) live in `ui::platform::Platform`; density differences use
  `ControlSize::fit()/touch()` rather than one-off sizes. Named density
  profiles (`Density::Comfortable` = 1.0, `Density::Compact` = 0.9) are token
  scale factors applied once through `App::scale()` and selected per user in
  Settings -> Appearance, not per-widget tweaks. Linux, macOS, Windows and
  Android may differ in chrome, density and tokens while sharing widgets.

## Measurements

- `ui`/`app` non-test Rust: 920 `size::*` references, 42 `number::*`, 241
  `Length::px(...)` (136 token, 102 computed, 3 numeric).
- 31 `multiply_alpha(<literal>)`/`with_alpha(<literal>)`, 27 raw
  `Color::WHITE/BLACK/TRANSPARENT`, 20 `Stroke::new(<numeric>)` (18 production),
  12 copies of the `inset/inflate(-0.5)` inside-border pattern.
- 17 dedicated ignored PNG-snapshot tests plus ~20 opportunistic `Harness::snapshot`
  tests (when `AQ_OUT` is set); gallery: `cargo test -p aquilum-native
  snapshot_tree_menu_dialog -- --ignored --nocapture` with `AQUILUM_SNAPSHOTS`.

# Milly design system — guide for AI agents

Mandatory reading before any UI change (widgets in `aquilum-app/native/src/ui/**`
and `src/app/**`). Companion docs: [`UI-AUDIT.md`](UI-AUDIT.md) (findings and
decisions), [`UI-ROADMAP.md`](UI-ROADMAP.md) (ordered slices U1–U10).

## Appearance is layered

1. Base design tokens (`native/assets/styles/tokens/*.tokens`, compiled by
   `native/build.rs` into `ui::tokens`).
2. Dark theme (`themes/dark.tokens`).
3. Accent recolouring (`theme::recolor`).
4. Per-platform token overrides (`assets/styles/platform/<os>.tokens`,
   compiled only for the target OS).
5. Scoped vault theme and Obsidian import; UI scale, fonts and reading
   typography.

A new look or an OS difference is a new token/theme layer or a platform
profile change — never a rewrite of screens or `cfg(target_os)` branches in
widgets.

## Hard rules

- **Tokens only.** Use `ui::tokens::{size, number, motion}` and `Theme` roles
  (`bg_*`, `text_*`, `icon_*`, `border_*`, `shadow_*`, component tokens).
  Raw numeric `Length::px`, `Stroke::new`, `multiply_alpha`/`with_alpha` on
  literals and literal `Color::from_rgb*` are forbidden outside the whitelist
  in `ui/lint.rs` (diagram engines, brand art, colour-picker math, media
  overlays, a few custom-painted editor/table details). `ui::lint` tests must
  stay green; do not widen the whitelist for new code.
- **Legacy aliases:** use `size::RADIUS_*`, never `size::ROUNDED_*`
  (the lint fails on it).
- **Borders/rings:** use `style::inside_border(rect, radius)` and
  `style::outside_border(rect, radius)` instead of hand-inset shapes.
- **States are distinct:** use `widgets::row_fill(hovered, selected)` — hover
  is neutral `bg_surface_hover`, selected/current is `bg_accent_subtle`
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
  `search::empty_state_with`. New variants belong in the shared widget, not in
  a screen.
- **Control scale:** fields/buttons/segmented are 32px high (`ControlSize::M/S`
  field metrics); chips/tags are 24px; icon buttons are 32px (small 24px,
  inline steppers 28px). Settings rows keep controls beside the label when
  they fit in half the row.
- **Menus and lists:** menu rows are compact 28px (`MENU_ROW_HEIGHT`,
  `SUGGEST_ROW_HEIGHT`); list rows (settings, documents, file tree) are 32px.
  Build menu entries with `menu::Entry::new(...)` and its icon/disabled/
  divided/shortcut/checked builder methods; checked marks share one right-hand
  column and shortcuts use the muted small style.
- **Dialogs:** shared `dialog::header_with` (optional leading control, primary
  semibold title, optional close) and `dialog::paint_card` (radius 12,
  `dialog_border`, float shadow; also used by `Splash`). Confirmations use
  `ConfirmDialog::{new,danger}` with cancel + confirm (no header close; Esc and
  the backdrop cancel, never confirm) and the `CONFIRM_DIALOG_WIDTH` token.
  Info/error messages use `InfoDialog` (header close + one primary
  close/retry/download action; `Role::AlertDialog` for errors) and never reuse
  the confirm layout. Spotlight-style lookup dialogs (Search, Goto, Replace,
  Templates) stay headerless (search box + footer hints) but keep an accessible
  modal title and a footer close button. `PluginView` closes from its close
  button, the backdrop or Esc, never from clicks inside the card.
- **Typography:** use the explicit `text::TextRole` levels via
  `Label::role` / `text::heading`: dialog/section titles semibold primary;
  row labels primary base; descriptions muted; captions small (12px scale);
  errors use danger text, never muted or caption styles. Free-standing line
  heights derive from the configured UI font size; fixed-height controls use
  token minimums and grow with the font size instead of clipping (12–32).
  Editor markdown headings use `EDITOR_HEADING_*_SIZE` component tokens.
- **Focus and keyboard:** interactive controls are focusable, show the one
  shared `widgets::focus_ring` (`outside_border` + `border_focus_ring`), and
  activate with Enter/Space (`widgets::activates_key`); non-interactive chips
  do not take focus. Every popup menu (file, tab, sort, windows, dropdowns,
  settings, workspaces) supports Up/Down/Enter/Esc with wrapping, skipping
  disabled items. Icon-only controls keep accessible labels and tooltips. Do
  not steal dialog focus on pointer down (Esc must keep closing the dialog).
- **Feedback:** inline/status errors for forms; one queued notice channel for
  global errors, update offers and mutation failures (errors use
  `TextRole::Error` and never clear a queued update bar); blocking failures use
  the one-action `InfoDialog`; save/open error retries use the same
  `ControlSize::S`; graph notice actions are real focusable buttons. Never
  report a failure only to the log when the user acted.

## Before you finish a UI change

1. `cargo test -p aquilum-native --lib ui::lint` is green.
2. Targeted tests for touched widgets/screens pass
   (`ui::settings`, `ui::widgets`, `app::tests::dialogs`, etc.).
3. Visual check: render the snapshot gallery or relevant `AQ_OUT` snapshots
   (`AQUILUM_SNAPSHOTS=<dir> cargo test -p aquilum-native snapshot_tree_menu_dialog -- --ignored --nocapture`)
   and look at light and dark themes, desktop and compact. Keep before/after
   images on the local machine in the gitignored `screenshots/before/` and
   `screenshots/after/` folders at the repo root; never commit screenshots.
4. Update `docs/UI-ROADMAP.md` (slice status/notes) and, when a rule changes,
   this file and `UI-AUDIT.md` in the same commit.

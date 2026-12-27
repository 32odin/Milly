# UX roadmap - 0.7.x -> 0.8.0

Living plan for the 0.7.x UX line that converges on 0.8.0. Findings are kept in
[`UX-AUDIT.md`](UX-AUDIT.md); each slice is one focused commit with targeted
tests and a `CHANGELOG.md` entry. The look stays on the token/Platform system
from [`DESIGN.md`](DESIGN.md) and [`UI-ROADMAP.md`](UI-ROADMAP.md).

## Packages

| Release | Focus | Status |
| --- | --- | --- |
| 0.7.1 | Commands and findability: UX audit, command palette, shortcut cheat sheet, settings search, first discoverability fixes | in progress |
| 0.7.2 | Editing: find/replace, Live/Source/Reading clarity, tables, selection/context actions, insert/paste | done |
| 0.7.3 | Shell, settings and feedback: sidebar/tabs/panels, settings resets, undo notices, save state, explicit confirmations | done |
| 0.7.4 | Android/touch and accessibility: targets, insets/IME/back, bottom sheets, keyboard-only, focus, screen reader, scaling, contrast, reduced motion | done |
| 0.7.5 | Note Reading view polish and book-reader polish under the Books plugin gate | done |
| 0.8.0 | Consolidation: close the UX checklist, fix regressions from 0.7.x feedback, final snapshots and manual smoke | planned |

Order may shift after audit; every 0.7.x remains a usable release on its own.

## 0.7.1 slices

- [x] **UX audit foundation:** scenario matrix, priority findings and the
  checklist in `docs/UX-AUDIT.md` / `docs/UX-ROADMAP.md`.
- [x] **Command palette:** `Ctrl/Cmd+Shift+P` opens a searchable lookup dialog
  with all app global commands and active plugin commands, shortcut hints
  reflecting user overrides, icon per command, empty state and keyboard
  navigation; also listed in the note actions menu. Plugin commands respect
  availability; file commands that need a selection/journal are hidden when
  not applicable.
- [x] **Shortcut cheat sheet:** `Ctrl/Cmd+/` or the palette **Keyboard
  shortcuts** command opens a searchable read-only overlay grouped like
  Settings -> Shortcuts, built from the live keymap overrides; filtering
  matches the localized action, group or keys, arrows scroll/highlight rows
  and Esc/close dismisses it.
- [x] **Discoverability follow-up:** the palette also lists formatting marks
  (Bold, Italic, Strikethrough, Inline code, Highlight) while an editable note
  tab is active (hidden in Reading view and the book reader) with their
  shortcut hints, and jumps directly to every application settings section
  plus enabled built-in plugin pages (Books/Speech pages vanish when their
  plugin is disabled).
- [ ] **Deferred:** full menu rework and plugin manuals/help tabs wait for the
  user's plugin/menu remarks file; remaining note-specific actions (export,
  transfer, bookmark, daily photos, focus scopes) are reviewed with that file.

## 0.7.2 slices

- [x] **In-note find ergonomics:** `Ctrl/Cmd+F` with a single-line selection
  prefills the query and selects it for quick retyping while searching
  immediately; multi-line selections are ignored. Esc now closes the find bar
  from the replace field and find-bar buttons, and Shift+Enter in the replace
  field moves to the previous match.
- [x] **Editor actions in the palette:** formatting marks plus Upload image,
  Insert table, Insert frontmatter and context-valid Undo/Redo are available
  from the palette for an editable note tab and hidden in Reading/readers.
- [x] **Mode state clarity on mobile:** the compact note top bar names the
  current mode and updates on capsule/toolbar/hotkey switches; mode button
  tooltips show their desktop shortcuts.
- [x] **Selection/context actions audit:** verified touch/compact selection
  edit menu + Formatting flyout parity with desktop, hidden desktop hints and
  capsule quick formatting; locked by existing notes menu/capsule tests.

## 0.7.3 slices

- [x] **Undo notices for file actions:** deleting to trash, moving in the
  tree, wrapping into a new folder, renaming, duplicating, dissolving a folder
  and moving from the inbox show a queued notice with an Undo button. The
  notice stores the journal version observed before scheduling the operation;
  clicking Undo waits for the disk queue and only runs when the journal
  advanced, then dismisses the notice. Ctrl/Cmd+Z and file-menu Undo also
  clear any stale undo notice.
- [x] **Replace-in-folder feedback:** replaced-file count is shown through the
  notice channel; other-file-only batches get an Undo action, while batches
  that changed the active note show an info notice so the Undo button never
  undoes only part of the change.
- [x] **Save status:** the note bar shows a muted **Saving…** caption while an
  edit is pending or queued for disk, hides it in focus/compact layouts and
  while the save-error banner is shown, and clears it when the write finishes.
- [x] **Syncthing conflict copies:** detect Syncthing conflict names, mark
  them in the tree, announce new/existing copies via a queued notice with
  Open, and show an in-note warning banner with Open original, Make main and
  Delete copy; resolution is undoable and failed writes restore the copy.
- [x] **Held and away save error notices:** failed background saves for held
  notes and away dictation notes now notify with the note name prefix; the
  unsaved report uses the same prefix.

## 0.7.4 slices

- [x] **Keyboard-only and context-menu access:** file tree rows take focus with
  a shared focus ring, move focus/selection with Up/Down, activate with
  Enter/Space (folders keep focus after toggling) and open their menu with the
  Menu key or Shift+F10; tree rows, tabs and workspace rows expose
  `ShowContextMenu`, and the editor/title open the edit menu at the
  caret/selection from the Menu key or Shift+F10.
- [x] **Touch targets, safe area and compact hints:** menu rows, file-tree
  rows, document/list rows and item rows promote to 40px on touch through
  `ControlSize::Xs.fit()` (desktop keeps 28/32px); compact/touch command
  palette rows and all lookup footers hide desktop key chords and keycaps,
  while menus, tabs and editor menus already hid them. Safe-area behavior is
  locked by shell/settings/menu/reader tests.
- [x] **Typography scale and contrast guard:** 12-32 UI font sizes grow
  line heights and control size floors without clipping; descriptions, counts,
  workspace details, shortcut hints, placeholders and muted chips use readable
  `text_tertiary` copy, and resolved themes keep semantic text/icons at
  4.5:1/3:1 on canvas, surfaces, dialogs and subtle tints.
- [x] **Reduced-motion audit:** transitions, dialogs, panels, switches and
  hover tweens already finish immediately through `motion::on()`; line-delta
  wheel scroll now jumps directly to the target when motion is off.

## 0.7.5 slices

- [x] **Note Reading view affordances:** task checkboxes are no longer shown
  as clickable in reading view (no pointer cursor and no implied edit), while
  Live preview keeps toggle behavior; reading view keeps its hidden
  frontmatter, collapsed blank lines, read-only typing/paste guards and
  editor typography, and book-reader settings remain on the Books plugin page.
- [x] **Book reader TOC:** flow books show **Contents** in the book actions
  menu; it fills the reader panel with chapters (heading or `Chapter N`
  fallback) and jumps to the selected chapter. PDFs omit the action, and all
  reader features remain under the Books plugin gate.

## Invariants

- **Book reader stays plugin-gated:** with `milly.books` disabled there are no
  reader settings in general settings/search, no reader commands in menus,
  palette or shortcuts, and no active reader shortcuts from saved config; with
  the plugin enabled, reader settings live on its plugin page and commands
  appear only then. Note Reading mode is not a book-reader feature.
- **No hidden-only actions:** a command in the palette or a menu has a visible
  label and, on desktop, its current shortcut when one exists; touch layouts
  hide desktop shortcut hints.
- **Feedback is one channel:** success/info/error notices go through
  `app::notice::Notices`; destructive actions are reversible or explicitly
  confirmed with cancel focused by default.
- **Calm system:** new UI uses semantic tokens, shared widgets and `ui::lint`;
  OS differences stay in `ui::platform` / token layers.
- **Old profiles stay readable:** new preferences have safe defaults and
  migrations where a changed default must reach existing installs.

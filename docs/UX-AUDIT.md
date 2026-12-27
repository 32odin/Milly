# UX audit - scenarios and discoverability

Living usability audit for the 0.7.x -> 0.8.0 UX line. It complements
[`UI-AUDIT.md`](UI-AUDIT.md) (visual consistency, tokens, controls) with
scenario-level findings: how many steps a task takes, what is hidden, what
needs a pointer only, where feedback is missing. Work packages and status live
in [`UX-ROADMAP.md`](UX-ROADMAP.md).

## Ground rules

- Keep the calm token/Platform visual system; improve information
  architecture, behaviour, keyboard access and feedback first.
- Every important action must be reachable from a menu or the command palette,
  not only from a hidden shortcut.
- Desktop and Android get equal attention; touch pages never rely on hover or
  desktop shortcut hints.
- The book/PDF reader and its settings exist only while the built-in Books
  plugin is enabled; note Live/Source/Reading modes stay part of the editor.
- Destructive actions are reversible or ask for explicit confirmation; errors
  and empty states offer a next step.
- References: Apple HIG, Microsoft Fluent 2, Material Design 3, GNOME/KDE HIG,
  WCAG 2.2 AA / WAI-ARIA APG, Nielsen heuristics, and the working practices of
  Obsidian, Bear, iA Writer, Typora and VS Code.

## Scenario matrix

| Scenario | Current path | State | Follow-up |
| --- | --- | --- | --- |
| Create a note | `Ctrl/Cmd+N`, empty-tab primary action, tree toolbar `+`, palette "New note" | ok | - |
| Find a note or text | `Ctrl/Cmd+O` search with lexical/regex/semantic/hybrid, `Ctrl/Cmd+P` files, `Ctrl/Cmd+R` recent; open notes carry a dot | ok | - |
| Run a command | `Ctrl/Cmd+Shift+P` command palette (app + active plugin commands, formatting marks for an editable note, direct settings-section jumps, shortcut hints, search); note actions menu entry; plugins are gated by availability | ok | Remaining note-specific actions wait for the menu remarks file |
| Learn shortcuts | `Ctrl/Cmd+/` shortcut cheat sheet (search by action, group or key, live overrides); Settings -> Shortcuts for rebinding/conflicts/reset; palette rows show hints | ok | - |
| Edit Markdown | Slash commands, formatting shortcuts, editor context menu with formatting flyout, highlight color picker, table toolbar, find/replace with regex; `Ctrl/Cmd+F` seeds from a single-line selection and Esc closes the find bar from every field/button | ok | - |
| Switch modes | Live / Source / Reading capsule or `Ctrl/Cmd+E`, `Ctrl/Cmd+Shift+R`, focus `Ctrl/Cmd+F`/wide `Ctrl/Cmd+L`; Reading hides mobile keyboard; compact top bar names the current mode and mode tooltips include shortcuts | ok | - |
| Open settings | `Ctrl/Cmd+,`, `Ctrl/Cmd+Shift+,` jumps to settings search; grouped sidebar; floating draggable desktop window and full-screen compact | ok | Full menu rework and plugin manuals await the user's remarks file |
| Work with files | Tree/search/tab context menus, middle-click new tabs, double-click empty tab strip, confirmations for delete/wipe, file undo journal; undo notices with an action button cover trash, move, rename, duplicate, dissolve and inbox moves | ok | Continue feedback pass for replace-in-folder and conflict/save states |
| Read a book / PDF | Book reader is gated by the Books plugin; reader actions menu, paper card, progress bar, sources panel | ok | Keep all reader UI inside the plugin gate |
| Use a phone | Compact drawer/capsule, scroll auto-hide chrome, touch targets promoted through `ControlSize`, callouts scale, narrow Mermaid vertical layout | ok | Continue touch accessibility audit in 0.7.4 |
| Read/act on errors | Queued notice channel, inline error pages with retry, Info/Confirm dialogs, save/saving status, named held/away save notices, Syncthing conflict actions | ok | - |

## Findings by priority

### P0 - 0.7.1 commands and findability

1. **Command palette (done).** App global commands, active plugin commands,
   formatting marks for the active editable note (hidden in Reading/books) and
   direct settings-section jumps are searchable with live shortcut hints;
   unavailable plugin commands, context-free file commands and disabled
   built-in plugin pages are hidden. Remaining note-specific actions (export,
   transfer, bookmark, daily photos, focus scopes) stay in the note actions
   menu until the menu remarks review.
2. **Shortcut cheat sheet (done).** `Ctrl/Cmd+/` (and the palette entry
   **Keyboard shortcuts**) opens a read-only lookup overlay built from
   `keymap::groups()`, so renamed groups and user overrides show immediately.
   Filtering matches the localized action, group or key combination; arrows
   move the highlight and the footer closes from its button or Esc.
3. **Action inventory (in progress).** Formatting commands and settings
   sections now have palette entries; note actions (export, transfer, bookmark,
   daily photos, focus scopes) remain reachable from the note actions menu or
   their shortcuts, and which of them deserve palette entries is decided after
   the menu remarks file arrives.
4. **Menu consistency (deferred).** Full menu naming/grouping rework and plugin
   help/manual tabs wait for the user's menu/plugin remarks; avoid piecemeal
   menu changes beyond adding discoverable entries.
5. **Settings search plugins (done).** Global settings search already finds
   plugin settings and names matching rows; keep this invariant covered by
   tests.

### P1 - editing (0.7.2)

- [x] **In-note find ergonomics:** opening find with a selected single-line
  snippet fills the query, searches immediately and selects the field text for
  retyping; multi-line selections stay untouched; Esc closes the bar from the
  replace field and find-bar buttons as well as the query field, and
  Shift+Enter in the replace field steps to the previous match.
- [x] **Editor actions in the palette:** while an editable note is active
  (not Reading/readers), the command palette lists Undo/Redo when history has
  a step, plus Upload image, Insert table and Insert frontmatter (hidden when
  the note already has frontmatter).
- [x] **Mode state clarity on mobile:** the compact note top bar shows the
  active mode caption (Live preview / Source mode / Reading view), updating on
  every capsule/toolbar/hotkey switch; mode buttons carry shortcut tooltips on
  desktop (`Ctrl/Cmd+E` for Live/Source, `Ctrl/Cmd+Shift+R` for Reading), and
  desktop keeps the pressed mode capsule in the top bar.
- [x] **Selection and context actions audit:** touch double-tap/drag selection
  opens the edit menu (Cut/Copy/Paste/Select all) with the same Formatting
  flyout as desktop (Bold/Italic/Strikethrough/Inline code/Highlight colors);
  compact menus hide desktop shortcut hints, and the capsule keeps quick
  Bold/Italic/Link/Image actions in Live/Source modes. Covered by existing
  `app::tests::notes::{menu,capsule}` tests.

### P2 - shell, feedback, Android, accessibility (0.7.3-0.7.4)

- [x] **Undo notices for file operations:** trash, drag/menu move, wrap
  into a new folder, rename, duplicate, folder dissolve and inbox move show a
  queued notice with an **Undo** button; the button waits for queued disk work
  and only undoes when the journal advanced past the action that raised the
  notice, so a failed or stale action cannot revert an earlier change.
  Ctrl/Cmd+Z and the file menu Undo dismiss the notice too.
- [x] **Replace-in-folder feedback:** after replacing, a notice reports the
  replaced file count; when only non-active files changed it carries the Undo
  action (active-note replacement stays an editor undo and shows an info
  notice so the Undo button never reverts only half the batch).
- [x] **Save status:** the note bar shows a muted **Saving…** caption while
  an edit is pending or its background write is still queued; it hides in
  focus/compact layouts, while the save-error banner is visible, and as soon as
  the write completes. Conflict/error banners keep their retry action.
- [x] **Syncthing conflict copies (syncthing-fork):** conflict copies are
  parsed from the standard Syncthing name, marked in the tree, announced once
  through the notice channel with **Open**, and show a warning banner with
  **Open original**, **Make main** and **Delete copy**; resolution actions are
  undoable through the file journal. See `docs/SYNCTHING.md`.
- [x] **Held and away save errors:** background saves for held tabs and notes
  receiving dictation while another note is open now surface named error
  notices (`{{name}}: {{error}}`) when a failure first appears; report-unsaved
  uses the same note prefix, so the user can tell which note is at risk.
- [x] **Keyboard-only pass, visible focus, screen-reader states:** file tree
  rows are focusable with a shared focus ring; Up/Down move focus and
  selection, Enter/Space open or toggle a folder without dropping focus, and
  the Menu key or Shift+F10 open the row context menu. Tree rows, tabs and
  workspace rows expose `ShowContextMenu` through AccessKit, the editor and its
  title also open the edit menu from the caret/selection with the Menu key or
  Shift+F10 (pressing again closes it), and `TreeRow` keeps its TreeItem
  label/expanded/selected/conflict states. Covered by
  `app::tests::tree_keys`, `app::tests::notes::menu::context_menu_key*` and
  `ui::titlebar::tests`.
- [x] **Touch targets, safe area and compact hints:** menu rows, file-tree
  rows, document/list rows and item rows promote to the 40px touch size on
  touch platforms through `ControlSize::Xs.fit()` while keeping their 28/32px
  desktop heights; compact/touch command palette rows and every lookup footer
  (search, files, replace, templates, palette, shortcut sheet) hide desktop
  key chords and keycaps. Safe-area tests cover the shell, settings sheet,
  menus and reader bar (`adaptive::safe_area_*`, `settings_panes::phone_settings_*`,
  `menu::tests::a_menu_stays_inside_the_safe_area`). Hover-only affordances
  were audited: compact cover actions keep a **More** menu fallback
  (`cover_narrow`), workspace row menus stay visible in compact, and reader or
  graph hover effects have tap/keyboard equivalents.
- [x] **Typography scale and contrast guard:** UI font sizes 12-32 grow
  `Style::ui`, all `TextRole` line heights, `ControlSize::S/L` and menu/row
  floors without clipping (covered by
  `ui::widgets::label::tests::typography_scale_grows_controls_without_clipping_across_12_to_32`).
  Descriptions, list counts, workspace details, shortcut hints, placeholders
  and muted chips moved from the low-contrast `text_muted` token to
  `text_tertiary`; resolved themes keep accent/link/danger/success/warning text
  >=4.5:1 and icons >=3:1 on canvas, surfaces, dialogs and their subtle tints
  via a contrast guard (`ui::theme::tests::text_and_icon_roles_stay_readable_across_themes_and_contrast_profiles`).
- [x] **Reduced-motion audit:** the `ui.animations` master switch and
  `ui.motion` profiles already finish intros/tweens/collapse/drawer/dialog/
  hover transitions immediately; line-delta wheel scrolling now jumps straight
  to the target instead of gliding when motion is off
  (`ui::scroll::tests::wheel_scroll_is_instant_without_motion`). User-chosen
  animated covers stay content-level and are unchanged by the UI switch.

### P3 - reading and books (0.7.5)

- [x] **Note Reading view affordances:** reading view already hides
  frontmatter, collapses blank lines, ignores typing/paste, hides the text
  cursor and hides editing palettes; task checkboxes no longer show a pointer
  cursor or imply editing in reading view while Live preview still toggles
  them (`ui::editor::tests::options::reading_view_does_not_offer_task_checkbox_editing`).
  Book-reader settings stay on the Books plugin page (no general Reading
  section).
- [x] **Book reader contents and gate:** flow books now offer a **Contents**
  action in the book actions menu that opens the right-hand reader panel with
  chapter headings (or `Chapter N` fallbacks) and jumps to the chosen chapter;
  the panel title/empty state switches between Quotes and sources and
  Contents, PDFs omit the action, and everything stays inside the Books plugin
  gate. Typography, quotes/sources, links and position resume remain covered
  under the same gate.

## Checklist for accepting a UX slice

- The action has a non-shortcut entry point (menu or palette) and a shortcut
  where desktop conventions expect one.
- Keyboard navigation, focus return and Esc/Back dismissal work; focus never
  escapes a modal layer.
- Touch/compact does not show desktop shortcut hints and keeps target sizes.
- Empty, loading and error states say what happened and what to do next.
- Tests cover the scenario (not just the widget), `ui::lint` stays green and
  docs/changelog are updated.

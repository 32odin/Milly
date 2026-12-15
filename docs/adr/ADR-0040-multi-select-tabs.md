# ADR-0040: Multi-select tabs

**Статус:** Принято
**Дата:** 15 декабря 2026
**Автор:** Пользователь + агент

## Контекст

The tab strip only supports activating or closing a single tab. There is no way
to pick several tabs and close them together, although the roadmap lists
multi-select tabs as a later editor improvement.

## Решение

- `Tabs` keeps an ephemeral selection and an anchor. A plain click clears the
  selection and activates the tab; Ctrl/Cmd-click toggles one tab; Shift-click
  selects the range from the anchor (or the active tab) to the clicked tab.
- Modified clicks only change the selection and do not switch the active tab.
  Right-clicking an unselected tab collapses the selection to that tab; opening
  the menu on an already selected tab keeps the multi-selection.
- Selected tabs paint with the accent subtle surface and accent text/icon.
  Active tabs keep their active surface; accessibility marks a tab selected
  when it is active or selected.
- The document-tab file menu gains **Close selected tabs** and **Close other
  tabs**. Graph, book and empty tabs get a small tab menu with **Close**,
  **Close selected tabs** and **Close other tabs**.
- Bulk close clears the selection. Closing the active tab activates the
  surviving neighbour; closing every tab leaves the usual empty tab.

## Границы

- No multi-select via keyboard, no dragging or moving several tabs, and no tab
  selection persistence in the session.
- The underlying tab model and file operations stay unchanged for normal
  single-tab actions.
- No changes to `api/`.

## Последствия

Users can select a set of note, book, graph or empty tabs and close the group
without changing the active tab while selecting. Selection remains transient
and disappears when a tab is activated normally or the session restarts.

## Связанные документы

- [ADR-0026](ADR-0026-multi-window.md) — multi-window layout keeps one tab strip
  per window and does not add split view.

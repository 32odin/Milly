---
name: milly-design
description: "Use before any UI/design change in Milly (widgets, screens, dialogs, settings, theme, layout). Enforces the design-system rules: tokens, layered platform appearance, shared controls, states, dialogs, typography, focus and visual checks; read with docs/DESIGN.md."
---

# Milly — работа с дизайном приложения

## Обязательно прочитать
1. `docs/DESIGN.md` — правила дизайн-системы и чек-лист перед сдачей.
2. `docs/UI-AUDIT.md` — аудит и принятые решения.
3. `docs/UI-ROADMAP.md` — текущий срез и его статус.

## Ключевое
- Вид слоистый: токены → тёмная тема → accent → `assets/styles/platform/<os>.tokens` → vault-тема → масштаб/шрифты. Новый вид или различие ОС — новый слой/профиль, не переписывание экранов и не `cfg(target_os)` в виджетах.
- Только токены (`ui::tokens`, `Theme`), `ui::lint` должен быть зелёным; whitelist не расширять.
- Состояния: `widgets::row_fill(hovered, selected)`; опасные действия — `Variant::Danger` / `ConfirmDialog::danger`.
- Рамки/кольца: `style::inside_border` / `style::outside_border`.
- Платформа: `ui::platform::Platform::CURRENT`; плотность — `ControlSize::fit()/touch()`.
- Сначала переиспользуй общий контрол (`ui/widgets`, `ui/settings/controls`, `ui/dialog`, `ui/menu`, `search::empty_state_with`); новые варианты добавляй в общий виджет.
- Фокус и клавиатура: focus-ring + Enter/Space; клик мышью не крадёт фокус у диалога (Esc должен работать).
- Перед сдачей: `ui::lint`, целевые тесты, визуальная проверка галереи/снапшотов в light/dark, обновить `UI-ROADMAP.md` (и `DESIGN.md`/`UI-AUDIT.md`, если меняется правило).

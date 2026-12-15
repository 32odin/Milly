---
name: milly-dev
description: "Use before any code change in Milly (feature, fix, refactor, plugin or docs). Reads the short plan, picks the narrowest test tier and enforces the Milly workflow and rules: one slice = tests + code + docs + one commit, no vendor patches, API changes via ADR, English comments for new code."
---

# Milly — разработка среза

## Сначала (дёшево по контексту)
1. `docs/NEXT.md` — что сейчас и порядок следующих срезов.
2. `docs/COOKBOOK.md` — рецепт под задачу; `docs/TESTING.md` — тайеры тестов.
3. Нужный ADR в `docs/adr/` — обязательно для изменений `api/`.
4. Не читай `native/vendor/**`, `core/**`, `.artifacts/**` без необходимости; историю git — точечно.

## Цикл
1. Сформулируй критерий: «готово, когда проходят тесты …».
2. Спека → тесты → код. Не пиши код без теста, доказывающего критерий.
3. Один срез = код + тесты + docs + один коммит; один проверяемый результат.
4. Обнови `docs/NEXT.md` и/или `docs/STATUS.md` только фактическим результатом.
5. Без просьбы не коммить и не пуш. Коммиты: `feat(scope):`, `fix(scope):`, `refactor:`, `docs:`, `test:`, `style:`, `chore:`.

## Тесты и гейты (начинай с узкого)
Из `aquilum-app/` (или `just <command>` из корня, если `just` установлен):
- компиляция: `cargo check -p <crate> --tests`; полный `cargo check --workspace` — на релизном гейте
- быстрые юниты: `cargo test -p milly-api && cargo test -p milly-content && cargo test -p milly-kernel lua && cargo test -p milly-plugin-bases`
- точечный native: `cargo test -p aquilum-native plugins` / `snapshot`
- точечная проверка: `cargo test -p <crate> <filter>` (можно `--lib`)
- точечный срез: `just test-slice <crate> <filter>` (сначала чек, потом один фильтр)
- тяжёлое только по нужде: `cargo test -p aquilum-native settings` (~90 c)
- полный прогон — в конце серии срезов/перед релизом или в CI, не на каждый push:
  `cargo test --workspace --locked` (`just test-release`)
- visual regression — только если изменение затрагивает эталонные экраны;
  заморозить UI, запустить один раз после изменения, не гонять сравнение и
  обновление подряд
- новый код: `cargo clippy -p milly-api -p milly-content -p milly-export -p milly-plugin-hello -p milly-plugin-books -p milly-plugin-dataview -p milly-plugin-speech -p milly-plugin-mermaid -p milly-plugin-math -p milly-plugin-bases -- -D warnings`
- лицензии при смене зависимостей: `cargo deny check`
- `cargo fmt --check` не глобальный гейт: не переформатируй upstream-код, новые файлы держи rustfmt-образными.

Кэш сборки: `.artifacts/cargo-native`. Не запускай два cargo в одном worktree одновременно.

## Жёсткие правила Milly (из AGENTS.md)
- No mass moves: `core/` и `native/` не переносить и не переименовывать.
- No vendor patches: `native/vendor/*`, masonry, winit, vello, ratex, mermaid — не трогать.
- Зависимости только вниз: `native → editor → kernel → api`; обратное — через `api`.
- Изменения `api/` — только новый ADR + увеличение `API_VERSION`.
- AGPL-3.0-only; только совместимые лицензии.
- Не обновляй пиннутые движки «на всякий случай».
- Не понял — спроси; не выдумывай API.

## Экономия контекста и совместная работа
- Читай точечно (grep/read с offset), не весь файл и не весь репозиторий.
- Ревью диффа и исследование незнакомой области — субагентом: у него свой контекст, основной остаётся лёгким.
- По умолчанию один писатель в одной рабочей копии.
- Параллельные агенты — только для независимых срезов: каждому `git worktree` + своя ветка + непересекающиеся файлы. Два агента в одной папке на одной ветке — запрещено.

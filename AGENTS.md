# AGENTS.md — правила для ИИ-агентов

Этот файл читают ИИ-агенты (OpenCode, Cursor, Copilot и др.) перед работой над Milly.
Соблюдение этих правил — обязательное условие приёмки изменений.

## Быстрый старт агента (экономия контекста)

1. Прочитать `docs/NEXT.md` (20–30 строк), затем `docs/INDEX.md` для маршрута.
2. Для рецепта — `docs/COOKBOOK.md`; не читать весь `native` и историю без нужды.
3. Не читать `native/vendor/**`, `.artifacts/**`, `core/**` (если задача не про core).
4. Сначала `cargo check -p <crate> --tests`, затем точечный тест. Полный workspace и
   visual regression — в конце серии срезов/перед релизом или в CI, не на каждый push.
5. Обновить `docs/NEXT.md`/`docs/STATUS.md` только фактическим результатом.
6. Один вертикальный срез = код + тесты + docs + один коммит.

Быстрые команды: `just check`, `just test-fast`, `just test-slice <crate> <filter>`,
`just test-release`, `just test-native`, `just test-slow`, `just clippy-new`,
`just deny` (или те же команды из `docs/TESTING.md`).

DoD среза: `cargo check -p <crate> --tests`, точечные тесты, `ui::lint` при
UI-правках, чистый `git status`. `cargo check --workspace`,
`cargo test --workspace --locked` и `cargo deny check` при смене зависимостей —
в конце серии срезов, перед релизом или в CI, не на каждый срез. Visual
regression — только для затронутых эталонных экранов, один раз после заморозки UI.

## Что такое Milly

Milly — форк Aquilum (локальный редактор Markdown на Rust, без WebView). Архитектура:
тонкое ядро + плагины + скрипты. Целевые слои: `api` → `kernel` → `editor` → `native`.

## Жёсткие правила (нарушение = отказ в merge)

1. **No mass moves.** Существующие `core/` и `native/` не переносить и не переименовывать.
   Новые крейты добавляются рядом. «Переезд» — это удаление старого клея, а не переписывание путей.
2. **No vendor patches.** Запрещено патчить `native/vendor/*`, `masonry`, `winit`, `vello`,
   `ratex`, `mermaid-rs-renderer`. Только адаптеры на границе `api`/`editor`.
3. **Зависимости только «вниз»:** `native → editor → kernel → api`. Обратные связи — только через `api`.
4. **Изменения `api` — только через ADR.** Любое изменение контрактов требует нового
   `docs/adr/NNNN-*.md` и увеличения `api_version`.
5. **Всё под AGPL-3.0-only.** Не добавлять зависимостей с несовместимой лицензией
   (разрешены AGPL-3.0, MIT, Apache-2.0, BSD, OFL, CC0). Проверяется `cargo deny`.

## Как работать

- **Спека → тесты → код.** Задача формулируется как «сделай X, критерий — эти тесты».
  Не пиши код без теста, который доказывает критерий.
- Один срез = одна ветка = один проверяемый результат.
- Мелкие крейты с одним назначением и коротким `README` (инварианты, границы).
- **Не обновляй** `masonry`/`winit`/`vello`/`ratex`/`mermaid` «на всякий случай» — они
  зафиксированы (`rust-toolchain.toml`, `Cargo.lock`, пиннутые ревизии).
- **Не понял = спроси = не гадай.** Не выдумывай API и не молчи о неоднозначности.
- Решения фиксируй в `docs/adr/`, а не в переписке.

## Гейты (должны проходить до merge)

Обязательно в CI (см. `.github/workflows/`):

```bash
cargo test --workspace --locked
cargo deny check
```

Для **нового** кода (`milly-*`, новые модули) дополнительно:

```bash
cargo fmt --check
cargo clippy --workspace -- -D warnings
```

Унаследованный код Aquilum не rustfmt/clippy-чистый; массовый reformat противоречит
правилу «no mass moves» и запрещён (см. `docs/STATUS.md`, `docs/ROADMAP.md` §16).

## Полезные файлы

- `docs/ROADMAP.md` — план и дорожная карта (срезы W0–W8).
- `docs/adr/` — принятые архитектурные решения.
- `CONTRIBUTING.md` — правила для людей (DCO).
- `NOTICE`, `AUTHORS`, `LICENSE` — атрибуция и лицензия.
- `THIRD_PARTY_NOTICES.md` — лицензии зависимостей и ассетов.

## DeepSeek Harness (DSH)

- Рабочая зона сессии — корень этого репозитория (`Choose workspace` в GUI).
- Проектные скилы: `.dsh/skills/milly-dev/SKILL.md` (перед срезом) и
  `.dsh/skills/milly-review/SKILL.md` (перед ревью); вызываются инструментом `skill`.
- По умолчанию один писатель; ревью и исследование — субагентом;
  параллельные срезы — только через `git worktree` и непересекающиеся файлы.
- Кэш сборки: `.artifacts/cargo-native` (задан в `aquilum-app/.cargo/config.toml`).

## Дизайн-система и UI

- Перед любой правкой интерфейса обязательно прочитать `docs/DESIGN.md` (слои оформления, токены, состояния, контролы, диалоги, платформенный профиль, чек-лист).
- Правила обязательны для ИИ-агентов: только семантические токены (`ui::lint`), платформа через `ui::platform`, общие контролы; визуальная проверка — галерея/снапшоты.
- Аудит: `docs/UI-AUDIT.md`, план: `docs/UI-ROADMAP.md`, скилл: `.dsh/skills/milly-design/SKILL.md`.

# ADR-0002: `milly-api` v0 — контракты плагинов

**Статус:** Принято
**Дата:** 12 декабря 2026
**Автор:** Пользователь + агент

## Контекст

W3 начинается с публичного контракта плагинов. `AGENTS.md` требует любое изменение
`api/` проводить через ADR и `api_version`. До этого в workspace были только
`core/`, `native/`, `android/`, `health/`; крейта `api/` не существовало.

Плагины должны собираться без Masonry/vello/core и работать на всех платформах,
поэтому контракт не может тянуть UI или SQLite/tantivy.

## Решение

Добавляем отдельный крейт `api/` (package `milly-api`, лицензия AGPL-3.0-only).

### Содержимое v0

- `API_VERSION = 0`.
- `PluginId` (`Arc<str>`), `Plugin { id, activate }`, `Host` (в v0 только `log()`),
  `Log`, `Error`, `Subscription`.
- `Manifest` (`plugin.toml`): `id`, `name`, `version`, `api_version`, `entry`,
  `permissions`, `commands`, `keybindings`, `views`; неизвестные ключи игнорируются,
  несовпадение `api_version` даёт понятную ошибку.
- `Scene` — нейтральный display list: `Group` (transform/clip), `Rect`, `Text`,
  `Image`, `Path`; `Brush::{Color, Token}`; `Stroke`, `Transform`, `PathSegment`,
  `HitRegion`. Без Masonry/vello-типов.

### Зависимости

Только `std`, `serde`, `toml`, `thiserror`. Запрещены `core`, `native`, `masonry`,
`vello`, `pulldown-cmark`, `rusqlite`, `tantivy`.

### Версионирование

- Ломающие изменения контракта — только с новым ADR и `API_VERSION += 1`.
- Плагин, собранный под `api_version = 0`, не обязан работать под `1`.
- `Host` в v0 намеренно пуст (кроме логирования): регистры команд/событий/хранилища
  появятся отдельными ADR, когда будет их реализация.

### Гейты

`health` теперь обходит `api/src`, потому что это публичный контракт: его элементы
используются внешними плагинами, а не кодом внутри workspace. Остальные проверки
(дубли, зависимости, запрещённые вызовы) продолжают работать.

## Последствия

- Появляется единственная зависимость плагинов; Rust/Lua-плагины не видят UI.
- Реализация `Host`/регистров и первый встроенный плагин — следующий срез W3.2.
- `Scene` пока никем не рисуется; адаптер к `native` идёт после регистров.

## Связанные документы

- [ADR-0001](ADR-0001-architecture.md) — слои `api → kernel → editor → native`.
- [Дорожная карта, §7](../ROADMAP.md#7-milly-api-v0).

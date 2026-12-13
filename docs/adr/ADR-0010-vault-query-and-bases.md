# ADR-0010: Vault query API and the Bases plugin

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Bases и Dataview — запросы по заметкам scope, а не по одной заметке. Плагинам
нужен список заметок с полями frontmatter, но `VaultApi` умел только читать и
писать один файл. Блочные рендереры при этом не получают `&mut Host`, поэтому
данные должны приходить в `RenderRequest`, а не запрашиваться из плагина
напрямую.

## Решение

1. `VaultApi::notes() -> Result<Vec<NoteEntry>, Error>`:
   - `NoteEntry { path, title, fields }`, `NoteField { key, value }`,
     `FieldValue { Text, Number, Bool, List }`;
   - пути относительны scope, разделители `/`;
   - требуется `vault_read`; без него — `Error::Vault`.
2. Общий обход — `kernel::notes::scan(root)`: `markdown_files` (скрытые
   каталоги пропускаются), `read_head` + `note_fields`, сортировка по пути.
   `KernelVault::notes` только проверяет право и вызывает `scan`.
3. `BlockNeeds { notes: bool }` и `RenderRequest.notes: &[NoteEntry]`.
   `RendererRegistrar::register_block_with(language, needs, render)` запоминает
   потребность; `RendererRegistry` включает её только если плагин при
   регистрации имел `vault_read` (права снимаются на запись, как у команд).
   `register_block` остаётся прежним (без данных).
4. Editor (`Embeds`) перед вызовом рендерера проверяет `needs_notes(language)`
   и сканирует заметки через `kernel::scan_notes`; остальные рендереры
   получают пустой срез.
5. Новый `plugins/bases`:
   - регистрирует язык `base` с `BlockNeeds { notes: true }` и
     `vault_read = true`;
   - разбирает YAML (`yaml-rust2`): `filters`, `properties`, `views`;
   - фильтры: `and`/`or`/`not`, сравнения `=`/`==`/`!=`/`>`/`>=`/`<`/`<=`,
     `file.hasTag`, `file.inFolder`, `file.hasLink`, `contains`,
     `startsWith`/`endsWith`, поля `file.name/path/folder/tags` и frontmatter;
   - таблица: `order`/`properties` (иначе `file.name` + все ключи), `sort`
     (ASC/DESC), `limit`; ширины колонок меряются `Host::measure_text`;
   - битый YAML или выражение — рендерер возвращает `None`, исходник остаётся
     видимым.

## Границы v0

- Только вид `table`; `list`/`cards`/`groupBy`/`summaries`/формулы — дальше.
- Только блок ` ```base `; файлы `.base` как отдельный вид вкладки — дальше.
- `file.hasLink` всегда `false`: ссылки пока не входят в `NoteEntry`.
- Заметки сканируются при каждой раскладке такого блока (кэш по mtime —
  следующий срез); для больших vault это заметно.

## Последствия

- Dataview-плагин может строиться на том же `RenderRequest.notes`.
- Плагин без `vault_read` физически не получает список заметок, даже если
  попросит его в `BlockNeeds`.
- `API_VERSION` остаётся `0`: внешних плагинов нет.

## Связанные документы

- [ADR-0006](ADR-0006-plugin-block-renderers.md) — блочные рендереры.
- [ADR-0009](ADR-0009-property-frontmatter.md) — свойства.

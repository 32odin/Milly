# ADR-0011: Typed properties, Dataview API and `.base` files

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Оставались три части W4: типы свойств (date/link), Dataview как плагин без
переноса движка, и файлы `.base`. Вместе они закрывают критерий «реальный
vault: свойства не теряются, `.base` считается, Dataview работает».

## Решение

1. **Типы свойств.** `FieldKind` получает `Date` (ISO `YYYY-MM-DD`, `T`/пробел
   + `HH:MM`) и `Link` (`[[Цель]]`, `[[Цель|подпись]]`); коды хранения 4 и 5.
   `dataview::eval` отдаёт `Value::Date`/`Value::Link`, поэтому запросы
   сортируют даты как даты и видят ссылки; Bases видит их текстом.
   Некорректные даты остаются текстом.
2. **Dataview через Host.** Парсер и вычислитель остаются в `core`
   (`no mass moves`):
   - `Host::dataview(query) -> DataviewResult` (заголовок, колонки, строки
     текстом, truncated), `Error::Query`;
   - `BlockNeeds { dataview: bool }` + `RenderRequest.dataview`;
   - editor умеет выполнить запрос через
     `SearchService::run_dataview_query` (локальный TZ) и передать результат
     плагину;
   - реестр включает `dataview` только плагину с `vault_read`;
   - `Host::dataview` (для команд) выполняет запрос от корня scope в UTC.
   - **Паритет:** в редакторе ` ```dataview ` пока рисуется нативным путём
     (`Fetched::Grid`), потому что он даёт горизонтальную прокрутку,
     progress-bar и перезапуск `EVERY`; плагин Dataview проверяет новый
     контракт и включится, когда эти возможности перейдут в Scene.
3. **Плагин Dataview** регистрирует язык `dataview` и рисует
   `DataviewResult` общей функцией `milly_api::table_scene` (та же таблица,
   что у Bases).
4. **`.base` файлы.** `App::open_at` распознаёт расширение `.base`, читает
   файл, берёт заметки scope через `kernel::scan_notes` и открывает результат
   рендерера `base` в модальном `Popup::PluginView`. Вкладка не создаётся:
   файл read-only, исходник YAML не редактируется.
5. **obsidian-syntax** уже покрыт существующими правилами (`==highlight==`,
   `%%комментарии%%`, callout’ы, теги, embeds, math); отдельных изменений не
   потребовалось.

## Границы

- `.base` доступен из дерева файлов, но не из Goto/Search (там индексируются
  только заметки); это осознанно.
- Dataview-запрос в editor выполняется при раскладке блока; кэш не вводили.
- Host-путь Dataview использует UTC (editor — локальный пояс).
- Типы не влияют на UI свойств: правка по-прежнему через frontmatter.

## Последствия

- W4 закрыт: свойства переживают правку, `.base`-таблица и Dataview работают
  как плагины на одном нейтральном результате.
- Следующие срезы (W5 vault UX / W6 экспорт) могут опираться на
  `DataviewResult` и `NoteEntry`.

## Связанные документы

- [ADR-0010](ADR-0010-vault-query-and-bases.md) — `notes` и Bases.
- [ADR-0009](ADR-0009-property-frontmatter.md) — сохранение frontmatter.

# ADR-0014: Editor and speech host services

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

Первый шаг ADR-0013 — плагин speech. Команде плагина нужно вставлять текст и
запускать/останавливать диктовку, не получая Masonry-виджеты и не заимствуя
редактор. Одновременно это полезно всем command-плагинам.

## Решение

1. `Host::editor() -> Option<&mut dyn EditorApi>`:
   - `note_path() -> Option<String>` — абсолютный путь активной заметки;
   - `insert_text(&mut self, text)` — вставка вместо выделения.
   Команда не трогает виджет: `kernel::EditorQueue` копит вставки, native
   применяет их после возврата команды через `TextEditor::insert_text`
   (обычная undo-ветка).
2. `Host::speech() -> Option<&mut dyn SpeechApi>`:
   - `active() -> bool`;
   - `toggle() -> bool` — ставит запрос, native вызывает существующий
     `toggle_dictation` после команды.
   Микрофон, модели и поток остаются в native/core; плагин пока управляет
   только запуском/остановкой.
3. Права: `Permissions.microphone` (serde default). `KernelHost` применяет его
   к `SpeechQueue` при активации; `SpeechApi::toggle` без права возвращает
   `false`, плагин отдаёт `Error::Speech`.
4. Новый `plugins/speech`: манифест с `microphone = true` и команда
   «Speech: start or stop dictation».
5. `hello` получает команду вставки — живой пример `EditorApi` и app-тест.

## Границы

- Нет потоковых частичных результатов, выбора языка/модели и капсулы — это
  следующий speech-срез; движок пока native.
- Вставка одной командой; выделение только читается через будущий API, сейчас
  `insert_text` заменяет его.
- Права `network/filesystem` для моделей speech пока декларативны.

## Последствия

- Speech становится плагином по форме (команда/права), движок не перемещён —
  соответствует ADR-0013.
- `EditorApi` доступен будущим плагинам (templates, speech, snippets).
- `API_VERSION` остаётся `0`, внешних плагинов нет.

## Связанные документы

- [ADR-0013](ADR-0013-speech-books-plugins.md) — направление speech/books.
- [ADR-0004](ADR-0004-api-v0-events-settings-permissions.md) — права.

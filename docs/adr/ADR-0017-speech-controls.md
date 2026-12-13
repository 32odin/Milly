# ADR-0017: Speech controls and status

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

ADR-0014 дал только `SpeechApi::toggle`. Плагину speech этого мало: нужны
пауза/продолжение и понимание состояния (включено, пауза, модель установлена,
источник), иначе команда «показать статус» невозможна.

## Решение

`SpeechApi` расширен аддитивно (внешних плагинов нет, `API_VERSION = 0`):

```rust
pub enum SpeechAction { Toggle, Pause, Resume }
pub trait SpeechApi {
    fn active(&self) -> bool;
    fn paused(&self) -> bool;
    fn ready(&self) -> bool;
    fn source(&self) -> String;
    fn control(&mut self, action: SpeechAction) -> bool;
}
```

- `kernel::SpeechQueue` хранит контекст (`active/paused/ready/source`) и
  очередь действий; `control` отказывает без `microphone`.
- Native перед командой заполняет контекст (`Spoken::active/paused`,
  `Dictation::ready`, настройка источника), после команды применяет действия:
  `Toggle` → существующий `toggle_dictation`, `Pause` → `dictation.pause`,
  `Resume` → `resume_dictation` (перезапуск пайплайна с текущими условиями).
- `plugins/speech` получает команды `speech.toggle`, `speech.pause`
  (pause/resume по состоянию) и `speech.status` (состояние, источник,
  готовность модели).

## Границы

- Потоковые частичные результаты, язык и выбор модели через плагин, капсула —
  следующий срез; движок по-прежнему native.
- `Resume` перезапускает пайплайн, а не продолжает аудиопоток с той же точки.
- `ready/source` — снимок на момент запуска команды.

## Последствия

- Плагин speech стал управляемым и информативным без переноса движка.
- Следующий шаг — `SpeechEvent` (partial/final) и вставка через `EditorApi`.

## Связанные документы

- [ADR-0014](ADR-0014-editor-speech-api.md) — EditorApi/SpeechApi v1.
- [ADR-0013](ADR-0013-speech-books-plugins.md) — направление.

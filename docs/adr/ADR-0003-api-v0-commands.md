# ADR-0003: `api` v0 — commands and vault access

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

W3.2 дал `PluginRegistry` и активацию, но `Host` умел только писать в лог:
командный плагин было невозможно даже собрать. Для первого реального плагина
(`daily-notes`) нужны две группы сервисов: регистрация команд и доступ к
заметкам scope.

Внешних плагинов ещё нет, поэтому расширение аддитивное и остаётся в
`API_VERSION = 0` (см. правило версионирования ADR-0002: ломающие изменения
требуют нового `api_version`; добавление методов с реализацией по умолчанию
ломающим не является).

## Решение

Добавляем в `api`:

- `Host::commands() -> Option<&mut dyn CommandRegistrar>` (по умолчанию `None`);
- `Host::vault() -> Option<&mut dyn VaultApi>` (по умолчанию `None`);
- `CommandRegistrar::register(spec, run) -> Subscription`, где
  `run: FnMut(&mut dyn Host) -> Result<CommandResult, Error> + Send`;
- `CommandResult { open: Option<String>, message: Option<String> }` — что хост
  должен сделать после команды;
- `VaultApi` с путями **относительно активного scope**: `root`, `exists`,
  `read`, `write`, `create_note`;
- `Error::Vault`.

`Host`/`VaultApi` остаются объектно-безопасными: плагин не видит ни `Core`, ни
UI-типы. Права из манифеста пока не enforced — это отдельный срез W3.5.

## Последствия

- `kernel` получает `CommandRegistry` и реализацию `VaultApi` поверх `core`
  (атомарная запись через `gate`, корректные id/index/history).
- `native` передаёт текущий scope в `KernelVault` и показывает команды плагинов
  в меню заметки; выполнение команды возвращает относительный путь, который
  приложение открывает.
- `daily-notes` становится первым настоящим плагином (команда «открыть заметку
  за сегодня»).
- Ломать контракт по-прежнему можно только новым ADR и `api_version`.

## Связанные документы

- [ADR-0001](ADR-0001-architecture.md) — слои.
- [ADR-0002](ADR-0002-api-v0.md) — `milly-api` v0.

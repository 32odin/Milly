# ADR-0004: `api` v0 — events, settings and manifest permissions

**Статус:** Принято
**Дата:** 13 декабря 2026
**Автор:** Пользователь + агент

## Контекст

W3.3 дал команды и доступ к заметкам, W3.4 — каталог плагинов. Плагину всё ещё
нечего было слушать и нечем хранить настройки, а поле `permissions` в манифесте
никто не проверял: плагин без `vault_write` мог писать заметки.

Внешних плагинов нет, расширение аддитивное, `API_VERSION` остаётся `0`.

## Решение

Добавляем в `api`:

- `Host::events() -> Option<&mut dyn EventBus>` (по умолчанию `None`) и
  `Host::settings() -> Option<&mut dyn SettingsApi>` (по умолчанию `None`);
- `EventKind { NoteOpened, NoteSaved, WorkspaceChanged }`,
  `Event { kind, path }`, `EventHandler = FnMut(&Event) + Send`;
- `EventBus::subscribe(kind, handler) -> Subscription`;
- `SettingValue { Bool, Text, Number }`, `SettingSpec { key, title, default }`,
  `SettingsApi::{register, get, set}`;
- `Error::Settings`.

`kernel` получает `EventRegistry` и `SettingsRegistry` (значения пока живут в
памяти), а `KernelHost` — `emit(kind, path)`: событие пишется в лог и уходит
подписчикам. Приложение отправляет `WorkspaceChanged` при старте, `NoteOpened`
после чтения заметки и `NoteSaved` после успешной записи.

Права из манифеста теперь **enforced** для vault-доступа:

- `PluginRegistry::activate` применяет `permissions` текущего плагина к
  командному реестру и `KernelVault`;
- `CommandRegistry` запоминает права в записи команды, `KernelHost::run`
  включает их только на время выполнения и затем снимает;
- `KernelVault` требует `vault_read` для `read` и `vault_write` для `write` /
  `create_note`; пути, выходящие за scope, отклоняются как раньше.

`network` и `filesystem` пока не соответствуют ни одному API: плагин не может
выйти в сеть или открыть произвольный файл через `milly-api`, поэтому проверять
эти флаги нечего. Когда появятся соответствующие методы, они будут закрыты
этими правами.

## Последствия

- `milly.daily-notes` объявляет `vault_write = true`; `hello` показывает
  `settings.get`/`set` и регистрацию настройки.
- Тест в `kernel` доказывает, что плагин без `vault_write` не создаёт заметку,
  а с правом создаёт её только на время своей команды.
- Persistence настроек и UI — следующий срез; контракт уже стабилен.

## Связанные документы

- [ADR-0002](ADR-0002-api-v0.md) — `milly-api` v0.
- [ADR-0003](ADR-0003-api-v0-commands.md) — команды и vault.

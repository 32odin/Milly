---
title: "Плагины и расширения"
type: technology
family: plugins
format: ".millypack / Lua / Rust"
plugin: milly.plugin-system
interactive: true
summary: "Встроенные Rust-плагины, каталог Extensions, .millypack и Lua-паки с правами, safe mode и журналом."
tags: [architecture/technology, architecture, plugins]
---

# Плагины и расширения

Milly расширяется без патчей ядра. Плагины бывают встроенными (Rust-крейты), установленными из каталога (`.millypack`) и лёгкими Lua-паками.

## Как это работает

- **Контракт**: плагин реализует интерфейсы `milly-api` и объявляет команды, события, настройки, views или блоки.
- **Установка**: `milly-plugin-system` проверяет пакет, подпись/trust key и права, кладёт его в кэш/каталог и фиксирует `plugins.lock` в vault.
- **Активация**: `milly-kernel` валидирует манифест и `api_version`, регистрирует плагин и изолирует ошибки.
- **Права**: `vault_read`, `vault_write`, `network`, `filesystem`, `microphone`; опасные запросы подтверждаются диалогом, safe mode блокирует запуск.
- **Настройки**: декларативные поля появляются на странице плагина; настройки плагинов хранятся в vault, секреты — в защищённом хранилище приложения.
- **Каталог Extensions**: установка/обновление/откат плагинов и тем из официального каталога или GitHub-источника.

## Примеры в vault

- Встроенные включены сразу: [[Architecture/Technologies/bases|Bases]], [[Architecture/Technologies/canvas|Canvas]], [[Architecture/Technologies/math|Math]], [[Architecture/Technologies/dataview|Dataview]], ежедневные заметки.
- Опциональные Git и Vim: [[Notes/Плагин Git]], [[Notes/Vim режим]].
- Плагинные view-типы Bases: `bases.kanban`, `bases.cards`, `bases.calendar` (см. `Bases/*.base`).

Смотрите [[Architecture/Components/plugin-system]] и [[Architecture/Components/plugins]].

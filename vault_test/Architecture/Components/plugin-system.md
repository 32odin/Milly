---
title: "Plugin system — milly-plugin-system"
type: component
layer: runtime
crate: milly-plugin-system
kind: system
status: stable
depends_on: [milly-api, milly-kernel, aquilum-core]
role: "Установка .millypack, vault.toml, plugins.lock, каталог, GitHub-источник, права и активация."
tags: [architecture/component, architecture]
---

# milly-plugin-system — жизненный цикл плагинов

Крейт отвечает за всё, что происходит с плагином вокруг ядра: от установки и проверки подписи до сборки рантайма и контроля дрейфа `plugins.lock`.

## Что входит

- Разбор и атомарная установка `.millypack` (v2 с ассетами).
- Vault-профиль `.milly/vault.toml`, `plugins.lock`, `plugin-settings.json`.
- Каталог, trust key, GitHub-источник и проверка обновлений с diff прав.
- Safe mode, журнал запусков и подтверждения опасных разрешений.
- Единая точка сборки рантайма `build_runtime` для встроенных плагинов, vault-паков и dev-плагинов.

## Границы

- Крейт headless: ни виджетов, ни хостовых адаптеров.
- Он не читает UI-настройки напрямую — получает их через адаптер в `native`.
- `plugins.lock` фиксирует версии и источник, чтобы плагины путешествовали вместе с vault.

## Связи

- Использует [[Architecture/Components/api|milly-api]], [[Architecture/Components/kernel|milly-kernel]] и [[Architecture/Components/core|aquilum-core]].
- Встраивается в приложение через [[Architecture/Components/native|aquilum-native]] и страницу настроек «Плагины».

См. также [[Architecture/Архитектура Milly]] и [[Architecture/Technologies/plugins|Плагины и расширения]].

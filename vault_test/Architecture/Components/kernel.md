---
title: "Kernel — milly-kernel"
type: component
layer: runtime
crate: milly-kernel
kind: runtime
status: stable
depends_on: [milly-api, aquilum-core]
role: "Headless-рантайм плагинов: реестр, команды, события, настройки, секреты, views и Lua-паки."
tags: [architecture/component, architecture]
---

# milly-kernel — headless-рантайм

`milly-kernel` исполняет плагины без UI: проверяет манифесты, регистрирует команды, события и настройки, изолирует ошибки активации и даёт плагинам доступ к возможностям хоста через `Host`.

## Что входит

- `PluginRegistry`: регистрация, валидация `api_version`, активация и деактивация.
- Команды, события (включая мутирующие), настройки, секреты и views.
- Lua-рантайм для `.millypack`-паков и `.milly/plugins/`.
- Base views, renderers, documents — точки расширения контента.

## Границы

- Kernel ничего не рисует и не знает о координатах окна: рендереры возвращают `Scene`.
- Права (`vault_read`, `vault_write`, `network`, `filesystem`, `microphone`) проверяются здесь и в `Host`.
- Ошибка одного плагина не должна ронять остальные: активация изолирована.

## Связи

- Контракт — [[Architecture/Components/api|milly-api]], сборка рантайма — [[Architecture/Components/plugin-system|milly-plugin-system]].
- Vault, поиск и история приходят из [[Architecture/Components/core|aquilum-core]].
- Встроенные реализации — [[Architecture/Components/plugins|плагины]].

См. также [[Architecture/Архитектура Milly]].

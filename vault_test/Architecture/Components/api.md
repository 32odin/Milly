---
title: "API — milly-api"
type: component
layer: contract
crate: milly-api
kind: contract
status: stable
depends_on: []
role: "Единый контракт между плагинами и хостом: Host, команды, события, настройки, views и Scene."
tags: [architecture/component, architecture]
---

# milly-api — контракт плагинов

`milly-api` — самый нижний слой workspace: у крейта нет внутренних зависимостей. Он определяет, что вообще может делать плагин, не зная ничего о UI, Masonry, vello или конкретной ОС.

## Что входит

- `Host` — набор возможностей хоста: команды, события, настройки, vault, секреты, view/scene.
- Типизированные идентификаторы и manifest-версии.
- Нейтральные `Scene`, `ViewBody`, команды и события.
- Контракты для плагинных страниц настроек, блоков и Bases-видов.

## Границы

- Изменение публичного контракта требует нового ADR и увеличения `API_VERSION`.
- Плагины зависят только от `milly-api` (и при необходимости от `milly-formats`), но не от `kernel` или `native`.
- Аддитивные возможности добавляются методами с реализацией по умолчанию, чтобы старые манифесты продолжали загружаться.

## Связи

- На API опираются [[Architecture/Components/kernel|milly-kernel]], [[Architecture/Components/plugin-system|milly-plugin-system]] и [[Architecture/Components/plugins|плагины]].
- Нативный хост реализует контракт в [[Architecture/Components/native|aquilum-native]].

См. также [[Architecture/Архитектура Milly]].

---
title: "Formats — milly-formats"
type: component
layer: format
crate: milly-formats
kind: library
status: active
depends_on: []
role: "Lossless-редакторы JSON Canvas 1.0 и YAML/fenced Bases: сохраняют комментарии, порядок ключей, CRLF и неизвестные поля."
tags: [architecture/component, architecture]
---

# milly-formats — lossless-форматы vault

Небольшой крейт для форматов, которые Milly редактирует прямо в vault: JSON Canvas и Bases. Его задача — менять только нужные поля и не ломать остальное содержимое файла.

## Что входит

- Canvas: разбор JSON Canvas 1.0, добавление/удаление узлов, связей и file-ссылок с сохранением неизвестных полей.
- Bases: точечные правки YAML и fenced-блоков (`filters`, `view`, `order`, `sort`, `limit`) с сохранением комментариев, key order и переводов строк.
- Валидация результата перед записью.

## Границы

- Семантическая проверка и отрисовка остаются в плагинах `plugins/canvas` и `plugins/bases`.
- Крейт не зависит от UI и ядра; работает только с текстом и структурами.

## Связи

- Используется [[Architecture/Components/plugins|плагинами]] и [[Architecture/Components/export|экспортом]].
- Связанные форматы — [[Architecture/Components/content|milly-content]].

См. также [[Architecture/Technologies/bases|Bases]] и [[Architecture/Technologies/canvas|Canvas]].

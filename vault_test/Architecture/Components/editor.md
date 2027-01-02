---
title: "Editor — milly-editor"
type: component
layer: engine
crate: milly-editor
kind: engine
status: active
depends_on: [milly-content]
role: "Чистые примитивы редактора: правки, история, таблицы, подсветка, Markdown-блоки, outline и поиск."
tags: [architecture/component, architecture]
---

# milly-editor — чистая модель редактора

Крейт содержит вынесенные из `native` алгоритмы, которые можно тестировать без окна и темы: от отображения изменений документа до разбора таблиц и классификации Markdown-блоков.

## Что входит

- Модель изменений и undo/redo-история, промаппинг диапазонов.
- Индекс строк, Fenwick-высоты, кэш блоков и чекпоинты.
- Markdown-таблицы: разбор, сериализация, merge/move, навигация.
- Синтаксическая подсветка, inline-разметка, callout'ы, списки, outline.
- Паттерны regex-поиска/замены и estimation-геометрия окна.

## Границы

- Здесь нет Masonry-виджетов и темы: только данные и функции.
- Визуальная геометрия и Parley-метрики вынесены в [[Architecture/Components/editor-ui|milly-editor-ui]].
- Виджеты и взаимодействие остаются в `native/src/ui/editor`.

## Связи

- Опирается на [[Architecture/Components/content|milly-content]].
- Используется [[Architecture/Components/native|aquilum-native]] и [[Architecture/Components/editor-ui|milly-editor-ui]].

См. также [[Architecture/Архитектура Milly]].

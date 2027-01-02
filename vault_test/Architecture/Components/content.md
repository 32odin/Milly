---
title: "Content — milly-content"
type: component
layer: format
crate: milly-content
kind: library
status: active
depends_on: []
role: "Общие Markdown-примитивы: изображения, медиа, embed, теги, грамматика Markdown, wiki-ссылки, diff и хеши."
tags: [architecture/component, architecture]
---

# milly-content — общие примитивы контента

Крейт без внутренних зависимостей, который знает про содержимое заметок, но не про файловую систему и UI. Его используют редактор, экспорт и ядро.

## Что входит

- Классификация изображений/медиа и разбор markdown-вставок.
- Wiki-ссылки, вложения, теги и embed-конструкции.
- Чистая грамматика Markdown: fences, списки, цитаты, отступы, язык блока.
- Diff/hunk-примитивы и абстракция байтового контента с BLAKE3.

## Границы

- Ноль зависимостей от workspace-крейтов и UI.
- Не читает файлы: получает строки/байты и возвращает структуры.
- Безопасность HTML и фильтрация ссылок — в экспорте.

## Связи

- Используется [[Architecture/Components/editor|milly-editor]], [[Architecture/Components/core|aquilum-core]] и [[Architecture/Components/export|milly-export]].
- Формат-хелперы более высокого уровня — [[Architecture/Components/formats|milly-formats]].

См. также [[Architecture/Архитектура Milly]].

---
title: "Bases"
type: technology
family: data
format: ".base / fenced base"
plugin: milly.bases
interactive: true
summary: "Таблицы и списки по заметкам vault: фильтры, формулы, groupBy, summaries, lossless-правка YAML и плагинные view-типы."
tags: [architecture/technology, architecture, bases]
---

# Bases

Bases превращают frontmatter заметок в таблицы, списки и другие представления. Base может быть отдельным файлом `.base` или блоком внутри Markdown-заметки.

## Как это работает

- `milly.bases` получает заметки vault через `RenderRequest::notes` и возвращает `Scene`; хосту не нужно знать про YAML.
- Поддерживаются `filters`, `formulas`, `properties`, `views`, `sort`, `groupBy`, `summaries`, `limit`.
- Клик по строке открывает заметку и панель **Свойства**.
- Правки из UI (Table/List, сортировка, лимит) идут через `milly-formats` и сохраняют комментарии, порядок ключей и неизвестные поля.
- `views[].type` может расширяться плагинами: `bases.kanban`, `bases.cards`, `bases.calendar` ставятся из Extensions.

## Примеры

- [[Architecture/Компоненты.base|Компоненты.base]] — этот файл группирует карточки архитектуры по слоям.
- [[Architecture/Технологии.base|Технологии.base]] — каталог технологий vault.
- [[Bases/Projects.base]] — проекты с формулами и итогами.
- [[Notes/Bases в заметке]] — inline `base`-блоки.

Также Base встроен блоком в [[Architecture/Технологии Milly]].

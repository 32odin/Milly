---
title: "Dataview"
type: technology
family: data
format: "fenced dataview"
plugin: milly.dataview
interactive: true
summary: "Живые запросы TABLE/LIST/TASK по заметкам и frontmatter; обновляются при изменении vault."
tags: [architecture/technology, architecture, dataview]
---

# Dataview

Плагин `milly.dataview` выполняет запросы в fenced-блоках `dataview` по индексу заметок. Это способ строить обзоры без ручного обновления списков.

## Как это работает

- Запрос читает заметки текущего vault и поля frontmatter: `file.name`, `status`, `tags`, пользовательские свойства.
- Поддерживаются `TABLE`, `LIST`, `TASK`, `FROM`, `WHERE`, `SORT`, `LIMIT`, `GROUP BY`, `FLATTEN` и `WITHOUT ID`.
- Таблицы и списки дают кликабельные ссылки на заметки, а `TASK` — интерактивные чекбоксы.
- Результаты пересчитываются при изменении файлов; локальные кэши не являются источником истины.

## Примеры

Запрос по архиву ниже показывает все документы раздела `Architecture`:

```dataview
LIST
FROM "Architecture"
SORT file.name ASC
```

А этот `TASK` собирает открытые пункты из чек-листов раздела:

```dataview
TASK
FROM "Architecture"
WHERE !completed
```

Больше примеров — [[Notes/Dataview и задачи]].

См. также [[Architecture/Архитектура Milly]].

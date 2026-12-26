---
title: Dataview и задачи
tags: [example, dataview]
---

# Dataview и задачи

Плагин `milly.dataview` выполняет запросы в блоках `dataview`. Таблицы и списки
обновляются при изменении заметок.

## Активные проекты

```dataview
TABLE WITHOUT ID file.name AS "Проект", status AS "Статус", priority AS "Приоритет", owner AS "Ответственный", due AS "Срок"
FROM "Projects"
WHERE status != "done"
SORT due ASC
LIMIT 5
```

## Проекты на проверке

```dataview
LIST
FROM "Projects"
WHERE status = "review"
```

## Все незавершённые задачи

```dataview
TASK
FROM "Projects"
WHERE !completed
```

## Задачи в Markdown

Чекбоксы в Dataview можно переключать прямо в таблице/списке — это обычная
правка Markdown-строки с undo:

- [ ] Проверить, что `TASK` показывает незавершённые задачи
- [x] Открыть [[Projects/Website Redesign]]
- [ ] Добавить новую задачу в заметку проекта и обновить запрос

## Настройки и подсказки

- `FROM "Projects"` ограничивает запрос папкой `Projects`.
- `WITHOUT ID` скрывает служебный столбец идентификатора.
- `SORT`, `WHERE`, `LIMIT`, `GROUP BY`, `FLATTEN` поддерживаются движком Milly.
- Для живой частоты обновления можно добавить `EVERY 30s` (см. тесты и
  `docs/CLI.md` / исходники `aquilum-core/src/search/dataview`).

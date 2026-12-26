---
title: Bases в заметке
tags: [example, bases]
---

# Bases прямо в заметке

В Milly `base`-блок — это обычный fenced-блок Markdown, который рендерится как
интерактивная таблица или список. Ниже два примера; откройте заметку в режиме
Live Preview.

## Таблица с формулой и сортировкой

Показывает пять проектов с наибольшим остатком часов (`formula.remaining`).

```base
filters: 'file.hasTag("project")'
formulas:
  remaining: 'hours_planned - hours_spent'
properties:
  file.name: {}
  status: {}
  formula.remaining: {}
views:
  - type: table
    order: [file.name, status, formula.remaining]
    sort:
      - property: formula.remaining
        direction: desc
    limit: 5
```

## Список активных проектов

Вид `list` показывает заметки и их свойства без таблицы.

```base
filters: 'file.hasTag("project") and status == "doing"'
properties:
  owner: {}
  due: {}
views:
  - type: list
```

## Что ещё умеет Bases

- Фильтры: `file.hasTag`, `file.inFolder`, сравнения, `contains`, `startsWith`,
  `endsWith`, `and` / `or` / `not`.
- Формулы: арифметика, строки, `if`, даты (`today()`, `date(...)`, `format`),
  ссылки на другие формулы (`formula.remaining`).
- `sort`, `limit`, `groupBy`, `summaries` (`Sum`, `Average`, `Min`, `Max`,
  `Count`).
- Клик по строке открывает заметку и панель **Свойства**.

Подробности: [docs/BASES.md](../../docs/BASES.md) в репозитории Milly.

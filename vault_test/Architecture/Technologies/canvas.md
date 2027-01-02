---
title: "Canvas (JSON Canvas)"
type: technology
family: canvas
format: ".canvas (JSON Canvas 1.0)"
plugin: milly.canvas
interactive: true
summary: "Бесконечная доска из групп, заметок, текста и ссылок со связями; файл — обычный JSON Canvas 1.0."
tags: [architecture/technology, architecture, canvas]
---

# Canvas

`.canvas` — это JSON Canvas 1.0: обычный JSON с массивами `nodes` и `edges`. Milly открывает его как интерактивную доску в области редактора и умеет двигать узлы, редактировать текст и связи без потери неизвестных полей.

## Как это работает

- Узлы бывают `file` (ссылка на заметку vault), `text`, `link` и `group`.
- Связи задают `fromNode`/`toNode`, стороны, наконечники и подписи.
- `milly-formats` применяет точечные правки к JSON, сохраняя структуру и дополнительные поля.
- Файл можно открыть вкладкой-превью, отредактировать и вернуться к графу заметок.

## Примеры

- [[Architecture/Карта системы.canvas|Карта системы]] — слои, компоненты и зависимости Milly.
- [[Architecture/Карта технологий.canvas|Карта технологий]] — как связаны форматы и плагины.
- [[Canvas/Project Map.canvas|Project Map]] — учебный пример с группами и заметками проектов.

См. также [[Architecture/Технологии Milly]].

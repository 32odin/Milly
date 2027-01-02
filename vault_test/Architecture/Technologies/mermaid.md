---
title: "Mermaid Next"
type: technology
family: diagrams
format: "fenced mermaid"
plugin: milly.core
interactive: false
summary: "Нативный рендерер диаграмм без плагинов: десятки семейств, темы, hover-подсветка исходной строки и SVG для экспорта."
tags: [architecture/technology, architecture, mermaid]
---

# Mermaid Next

Диаграммы Mermaid рисует собственный нативный движок Milly (`milly-mermaid`), а не внешний сервис и не отдельный плагин. Код блока остаётся обычным текстом в Markdown.

## Как это работает

- Парсер семейства строит нейтральную модель и детерминированный layout.
- `SourceMap` связывает элементы диаграммы со строками исходника: наведение в редакторе подсвечивает соответствующую строку кода.
- Цвета, скругления, шрифты и толщина линий берутся из токенов Milly и перестраиваются при смене темы или размера шрифта.
- Экспорт использует тот же движок для SVG в HTML/DOCX/PDF.

Поддерживаются flowchart, sequence, class, state, ER, mindmap, pie, gantt, quadrant, journey, radar, sankey, packet, architecture, kanban, timeline, gitGraph, xychart, treemap, block, requirement, C4, ZenUML и другие семейства. Полная галерея — [[Notes/Галерея Mermaid]].

```mermaid
flowchart LR
    A["Markdown-блок"] --> B["milly-mermaid: parse"]
    B --> C["layout + Scene"]
    C --> D["native: paint в теме"]
    C --> E["export: SVG"]
```

См. также [[Architecture/Архитектура Milly]] и [[Notes/Mermaid — новые семейства]].

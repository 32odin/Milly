---
title: "Mermaid — milly-mermaid"
type: component
layer: format
crate: milly-mermaid
kind: engine
status: active
depends_on: []
role: "Чистый движок Mermaid Next: парсинг семейств, нейтральная модель Scene, детерминированный layout и SVG."
tags: [architecture/component, architecture]
---

# milly-mermaid — Mermaid Next

Нативный рендерер Mermaid без плагинов и внешних сервисов. Ядро разбирает исходник диаграммы, строит нейтральную сцену и раскладывает её; редактор и экспорт используют один и тот же результат.

## Что входит

- Парсеры и модели семейств: flowchart, sequence, class, state, ER, mindmap, pie, gantt, quadrant, journey, radar, sankey, packet, architecture, kanban, timeline, gitGraph, xychart, treemap, block, requirement, C4, ZenUML и другие.
- `SourceMap` и `parse_with_source` для подсветки исходных строк на hover.
- Детерминированный layout, группы, рёбра, подписи и генерация SVG.
- Нейтральный `Scene` для нативного рендера в теме Milly.

## Границы

- Крейт без зависимостей от workspace и UI.
- Редактор рисует сцену, экспорт вставляет тот же SVG.
- Синтаксис поддерживаемых семейств фиксируется тестами и `docs/MERMAID-COMPLIANCE.md`.

## Связи

- Используется [[Architecture/Components/export|milly-export]] и [[Architecture/Components/native|aquilum-native]].
- Примеры всех семейств: [[Notes/Галерея Mermaid]].

См. также [[Architecture/Technologies/mermaid|Mermaid Next]].

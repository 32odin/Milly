---
title: "Editor UI — milly-editor-ui"
type: component
layer: ui
crate: milly-editor-ui
kind: library
status: active
depends_on: [milly-editor, milly-content]
role: "Презентационные примитивы редактора: метрики шрифтов, раскладка, hit-testing, геометрия медиа и панелей."
tags: [architecture/component, architecture]
---

# milly-editor-ui — геометрия и шрифты редактора

Тонкий крейт между чистой моделью редактора и Masonry-виджетами. Он знает про Parley и Masonry, но не про тему приложения, токены и хост.

## Что входит

- `Fonts` и метрики текста, Parley hit-testing и пошаговое перемещение каретки.
- Математика вертикального ритма блоков, frame layout, reveal/fold-позиции.
- Модель медиа-строк, размеры кадров, crop-геометрия, overlay и кнопки.
- Геометрия заголовков панелей и gutter.

## Границы

- Никаких зависимостей от `ui::theme`, `ui::tokens` и хостовых сервисов.
- Всё, что требует цветов и токенов, остаётся адаптером в `native`.
- Изменения геометрии тестируются без открытия окна.

## Связи

- Опирается на [[Architecture/Components/editor|milly-editor]] и [[Architecture/Components/content|milly-content]].
- Встраивается в [[Architecture/Components/native|aquilum-native]].

См. также [[Architecture/Архитектура Milly]].

---
title: "Export — milly-export"
type: component
layer: format
crate: milly-export
kind: engine
status: active
depends_on: [milly-content, milly-mermaid]
role: "Экспорт HTML/DOCX и Next Mermaid SVG: офлайн-профиль HTML с CSP, DOCX OOXML, встраивание изображений."
tags: [architecture/component, architecture]
---

# milly-export — вынос заметок наружу

Крейт умеет собрать из Markdown самостоятельный документ без запущенного приложения и без сетевых запросов.

## Что входит

- Безопасный офлайн HTML: экранирование raw HTML, фильтрация ссылок, CSP, встраивание локальных изображений.
- DOCX OOXML с заголовками, таблицами, изображениями и подписями.
- SVG для мигрированных семейств Mermaid Next через `milly-mermaid`.
- Общая с `content` логика путей к картинкам и ссылкам.

## Границы

- Не зависит от `native`, `kernel` и UI.
- Внешние изображения подключаются только по явному согласию.
- PDF-вывод идёт через нативный рендер, а не через этот крейт.

## Связи

- Опирается на [[Architecture/Components/content|milly-content]] и [[Architecture/Components/mermaid|milly-mermaid]].
- Вызывается из [[Architecture/Components/native|aquilum-native]] и `milly-cli`.

См. также [[Architecture/Technologies/export|Экспорт]].

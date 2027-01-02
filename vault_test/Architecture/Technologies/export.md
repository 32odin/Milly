---
title: "Экспорт и CLI"
type: technology
family: system
format: "HTML / DOCX / PDF"
plugin: milly-export
interactive: true
summary: "Офлайн-экспорт HTML/DOCX и PDF через нативный рендер; headless milly-cli для поиска, append и экспорта."
tags: [architecture/technology, architecture, export]
---

# Экспорт и CLI

Milly умеет выносить заметки наружу в самостоятельные файлы и даёт headless-утилиту для сценариев без окна.

## Экспорт из приложения

- **HTML** — безопасный офлайн-профиль: raw HTML экранируется, ссылки фильтруются, CSP запрещает внешние запросы, локальные изображения встраиваются по явному выбору.
- **DOCX** — OOXML с заголовками, таблицами, изображениями и подписями.
- **PDF** — нативный рендер страницы с теми же токенами и шрифтами.
- **Mermaid** — мигрированные семейства Next экспортируются тем же движком `milly-mermaid`.

## milly-cli

- Поиск по vault, append с журналированием подтверждения, экспорт HTML/DOCX, открытие vault в GUI, работа с плагинами.
- Не зависит от UI-крейтов и подходит для скриптов и агентов.
- MCP-сервер использует то же ядро и подтверждения действий.

## Как это связано

- [[Architecture/Components/export|milly-export]] зависит только от [[Architecture/Components/content|milly-content]] и [[Architecture/Components/mermaid|milly-mermaid]].
- Android и desktop переиспользуют общий рендер.

Попробуйте: откройте любую заметку и выберите экспорт в HTML/DOCX/PDF; см. также [[Architecture/Технологии Milly]].

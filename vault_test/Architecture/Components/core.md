---
title: "Core — aquilum-core"
type: component
layer: engine
crate: aquilum-core
kind: engine
status: active
depends_on: [milly-content, milly-sync, milly-speech, milly-time, milly-formats]
role: "Движок над vault: файлы, SQLite, Tantivy-поиск, история, diff/merge, sync, MCP и шаблоны."
tags: [architecture/component, architecture]
---

# aquilum-core — движок vault

`aquilum-core` — унаследованный движок Aquilum, который Milly постепенно «худеет», вынося чистые части в отдельные крейты. Он знает про файлы, индексы и синхронизацию, но не про конкретные виджеты.

## Что входит

- Работа с vault: пути, имена файлов, вложения, перенос одиночных заметок.
- SQLite-метаданные, Tantivy-поиск, ссылки, теги, граф.
- История версий, diff/merge, конфликтные копии.
- Синхронизация Dropbox/Yandex Disk и общий протокол из `milly-sync`.
- MCP, quick capture, шаблоны, даты и адаптер речи.

## Границы

- Чистые протоколы и парсеры живут в дочерних крейтах (`milly-sync`, `milly-content`, `milly-time`, `milly-formats`, `milly-speech`).
- Core не зависит от `native`, `kernel` или UI.
- Кэши (индекс, метаданные) rebuildable; истина — Markdown на диске.

## Связи

- Используется [[Architecture/Components/kernel|milly-kernel]], [[Architecture/Components/plugin-system|milly-plugin-system]] и [[Architecture/Components/native|aquilum-native]].
- Чистые форматы и контент — [[Architecture/Components/content|milly-content]], [[Architecture/Components/formats|milly-formats]].

См. также [[Architecture/Архитектура Milly]].

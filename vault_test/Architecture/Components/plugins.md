---
title: "Плагины — plugins/*"
type: component
layer: plugins
crate: "plugins/*"
kind: plugins
status: stable
depends_on: [milly-api, milly-formats]
role: "Compile-time плагины и Lua-паки: Bases, Canvas, Math, Dataview, Daily notes, Books, Git, Vim."
tags: [architecture/component, architecture]
---

# Плагины

Плагины дают Milly возможности без правки ядра. Встроенные плагины собраны как Rust-крейты в `plugins/*`, сторонние ставятся как `.millypack`, а лёгкие расширения пишутся на Lua.

## Встроенные и опциональные плагины

- `milly.bases` — таблицы, списки, формулы, группировки и Bases views.
- `milly.canvas` — JSON Canvas: просмотр и редактирование.
- `milly.math` — формулы KaTeX.
- `milly.dataview` — живые запросы по frontmatter.
- `milly.daily-notes` — ежедневные заметки и лента.
- `milly.books` / `milly.speech` — чтение книг и диктовка.
- Vim mode и Git — опциональные, включаются в настройках.

## Границы

- Код плагина зависит только от `milly-api` и, при необходимости, от `milly-formats`.
- Плагины не получают Masonry-виджеты и координаты; только `Scene`/`ViewBody`.
- Lua-паки работают в песочнице с явными permissions и safe mode.

## Связи

- Контракт — [[Architecture/Components/api|milly-api]].
- Runtime и установка — [[Architecture/Components/kernel|milly-kernel]], [[Architecture/Components/plugin-system|milly-plugin-system]].
- Lossless-форматы — [[Architecture/Components/formats|milly-formats]].
- Как включить Git/Vim: [[Notes/Плагин Git]], [[Notes/Vim режим]].

См. также [[Architecture/Technologies/plugins|Плагины и расширения]].

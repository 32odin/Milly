---
title: "Native — aquilum-native"
type: component
layer: ui
crate: aquilum-native
kind: app
status: active
depends_on: [milly-api, milly-kernel, milly-plugin-system, milly-editor, milly-editor-ui, milly-graph, milly-motion, milly-theme, milly-reader, milly-cover, milly-i18n, milly-mermaid, milly-export, aquilum-core]
role: "Masonry/vello UI и хост: редактор, вкладки и превью, настройки, плагины, интеграция с ОС."
tags: [architecture/component, architecture]
---

# aquilum-native — приложение и хост

Самый крупный крейт: окно, рендер Masonry/vello без WebView, редактор, вкладки, панели, настройки, плагины и мост к операционной системе.

## Что входит

- Окно и рендер, тема и токены, общие виджеты и дизайн-система.
- Редактор, Live Preview, граф, панели, вкладки и превью не-Markdown файлов.
- Отдельное окно настроек с поиском, секциями и страницами плагинов.
- Хост-адаптеры: файлы, буфер обмена, окна, секреты, диктовка, MCP.
- Интеграция плагинов: установка, страницы настроек, встроенные плагины и i18n.

## Границы

- Зависит от нижних слоёв, но нижние слои о нём не знают.
- Чистые алгоритмы не остаются здесь: они выносятся в `milly-*` крейты с тонким адаптером.
- Внешние библиотеки (Masonry, winit, vello, ratex, mermaid-rs-renderer) не патчатся.

## Связи

- Собирает вокруг себя [[Architecture/Components/editor|milly-editor]], [[Architecture/Components/editor-ui|milly-editor-ui]], [[Architecture/Components/kernel|milly-kernel]], [[Architecture/Components/plugin-system|milly-plugin-system]] и [[Architecture/Components/core|aquilum-core]].
- Использует форматы [[Architecture/Components/mermaid|milly-mermaid]], [[Architecture/Components/formats|milly-formats]], [[Architecture/Components/content|milly-content]] и [[Architecture/Components/export|milly-export]].

См. также [[Architecture/Архитектура Milly]] и [[Architecture/Technologies/interface|Интерфейс и темы]].

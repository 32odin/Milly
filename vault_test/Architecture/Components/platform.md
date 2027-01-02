---
title: "Platform — android, cli, health"
type: component
layer: platform
crate: "aquilum-android, milly-cli, aquilum-health"
kind: tools
status: stable
depends_on: [aquilum-native, aquilum-core, milly-export, milly-i18n]
role: "Мобильная оболочка, headless CLI для поиска/экспорта/открытия и архитектурные проверки репозитория."
tags: [architecture/component, architecture]
---

# Платформы и инструменты

Вокруг основного приложения живут тонкие оболочки, которые переиспользуют ядро и контракты, не дублируя логику.

## Что входит

- **Android** — мобильная оболочка над `native` с общим UI и адаптерами ввода/IME.
- **milly-cli** — headless-утилита: поиск, append, экспорт HTML/DOCX, открытие vault в GUI, работа с плагинами; без UI-зависимостей.
- **aquilum-health** — проверки архитектуры: направление зависимостей, дубли, мёртвый код, незавершённые заглушки.

## Границы

- CLI и Android не тянут лишние UI-зависимости туда, где они не нужны.
- `health` не входит в workspace-зависимости приложения и проверяет исходники статически.

## Связи

- Опирается на [[Architecture/Components/native|aquilum-native]], [[Architecture/Components/core|aquilum-core]] и [[Architecture/Components/export|milly-export]].
- Проверки описаны в `docs/ARCHITECTURE.md` и `docs/TESTING.md`.

См. также [[Architecture/Архитектура Milly]].

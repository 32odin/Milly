---
title: Технологии Milly
type: architecture
tags: [architecture, milly, guide, technologies]
---

# Технологии Milly

Эта заметка — гид по возможностям, на которых построен `vault_test`. Каждая технология описана отдельной карточкой в `Architecture/Technologies/`, а ниже видно, как они работают прямо в Markdown.

![[Attachments/milly-logo.png|160|center|Milly]]

> [!tip] Как читать раздел
> Откройте [[Architecture/Компоненты.base|Компоненты.base]] и [[Architecture/Технологии.base|Технологии.base]] — это обычные `.base`-файлы. Рядом лежат две Canvas-карты: [[Architecture/Карта системы.canvas|система]] и [[Architecture/Карта технологий.canvas|технологии]].

## 1. Контент и разметка

| Технология | Где смотреть | Что показывает |
| --- | --- | --- |
| [[Architecture/Technologies/markdown|Markdown и свойства]] | [[Notes/Markdown Playground]], [[Notes/Правила форматирования]] | wiki-ссылки, embeds, таблицы, задачи, callout'ы, сноски, теги, frontmatter |
| [[Architecture/Technologies/math|Математика (KaTeX)]] | [[Notes/Диаграммы и математика]] | инлайн- и блочные формулы LaTeX |
| [[Architecture/Technologies/mermaid|Mermaid Next]] | [[Notes/Галерея Mermaid]] | все семейства диаграмм, темы и подсветка исходников |
| [[Architecture/Technologies/templates-daily|Шаблоны и Daily notes]] | `Templates/`, `Daily notes/` | плейсхолдеры `{{date}}`/`{{time}}`, лента по датам |

Markdown в Milly остаётся обычным текстом на диске: Live Preview, поиск, backlinks и граф — это представления поверх файлов. Например, встроенная заметка ниже подтягивает её содержимое без копирования:

![[Architecture/Components/api]]

Математика используется и в описании архитектуры: если $L(s)$ — слой крейта `s`, то ребро зависимости $u \to v$ допустимо только при $L(v) < L(u)$.

## 2. Диаграммы Mermaid Next

Mermaid рисует встроенный нативный движок `milly-mermaid`:

```mermaid
flowchart LR
    md["Markdown fenced block"] --> parse["parse + SourceMap"]
    parse --> layout["layout / Scene"]
    layout --> paint["native paint в теме"]
    layout --> svg["export SVG"]
    parse -. hover .-> lines["подсветка строк исходника"]
```

- Поддерживаются flowchart, sequence, class, state, ER, mindmap, pie, gantt, quadrant, journey, radar, sankey, packet, architecture, kanban, timeline, gitGraph, xychart, treemap, block, requirement, C4, ZenUML и другие семейства.
- Цвета и шрифты берутся из текущей темы; переключите тему — диаграммы перерисуются.
- В редакторе подсветка source-line показывает, какой фрагмент кода соответствует элементу диаграммы.

Полная галерея — [[Notes/Галерея Mermaid]].

## 3. Данные: Bases и Dataview

**Bases** превращают frontmatter в таблицы, списки и плагинные виды. Отдельные файлы: [[Bases/Projects.base]], [[Architecture/Компоненты.base]], [[Architecture/Технологии.base]]. Внутри заметки Base тоже работает:

```base
filters: 'file.inFolder("Architecture/Technologies") and interactive == true'
properties:
  file.name: {}
  format: {}
  plugin: {}
  summary: {}
views:
  - type: table
    order: [file.name, format, plugin, summary]
    sort:
      - property: file.name
        direction: asc
```

**Dataview** строит живые запросы по заметкам:

```dataview
TABLE WITHOUT ID file.name AS "Технология", format AS "Формат", plugin AS "Плагин/движок", family AS "Семейство"
FROM "Architecture/Technologies"
SORT family ASC, file.name ASC
```

```dataview
TASK
FROM "Architecture"
WHERE !completed
```

## 4. Canvas

Canvas-файлы — JSON Canvas 1.0. Откройте [[Architecture/Карта системы.canvas|Карту системы]] и [[Architecture/Карта технологий.canvas|Карту технологий]]: узлы можно двигать, редактировать текст и связи, а file-узлы открывают карточки компонентов и технологий.

```mermaid
flowchart LR
    canvas["JSON Canvas 1.0"] --> nodes["nodes: file / text / link / group"]
    canvas --> edges["edges: fromNode → toNode + label"]
    nodes --> app["milly.canvas в области редактора"]
    edges --> app
    app --> formats["milly-formats: lossless JSON"]
```

## 5. Плагины и расширения

- **Встроенные** Rust-плагины уже доступны: Bases, Canvas, Math, Dataview, Daily notes, Books, Speech.
- **Опциональные**: Git и Vim включаются в **Настройки → Плагины → Встроенные**; см. [[Notes/Плагин Git]] и [[Notes/Vim режим]].
- **Устанавливаемые**: `.millypack` из каталога **Extensions**, включая `bases.kanban`, `bases.cards`, `bases.calendar` для `Bases/*.base`.
- **Lua-паки** лежат в `.milly/plugins/` и работают в песочнице с разрешениями и safe mode.

```mermaid
stateDiagram-v2
    [*] --> Installed
    Installed --> Enabled: разрешить права
    Enabled --> Active: манифест валиден
    Enabled --> Blocked: safe mode / нет прав
    Active --> Disabled: выключить
    Blocked --> Enabled: подтвердить права
    Active --> Error: сбой плагина
    Error --> Disabled: исправить
```

## 6. Интерфейс, синхронизация и экспорт

- **Интерфейс**: нативный Masonry + vello, общие токены и виджеты, отдельное окно настроек, вкладки-превью для изображений, видео, `.base` и `.canvas` — см. [[Architecture/Technologies/interface|Интерфейс и темы]].
- **Синхронизация**: vault-профиль и плагины портативны, а настройки/индексы/секреты остаются на устройстве — см. [[Architecture/Technologies/sync|Хранение и синхронизация]].
- **Экспорт**: HTML/DOCX/PDF и CLI — см. [[Architecture/Technologies/export|Экспорт и CLI]].

## 7. Чек-лист эксперимента

- [x] Открыть [[Architecture/Компоненты.base]] и переключить Table / List
- [x] Навести на Mermaid-блок в [[Notes/Галерея Mermaid]]
- [ ] Открыть [[Architecture/Карта системы.canvas]] и подвигать узлы
- [ ] Переключить тему в настройках и проверить диаграммы
- [ ] Включить Git или Vim в **Настройки → Плагины → Встроенные**

## Связанные заметки

- [[Architecture/Архитектура Milly]]
- [[Architecture/Карта системы.canvas|Карта системы (Canvas)]]
- [[Architecture/Технологии.base|Технологии (Base)]]
- [[Architecture/Компоненты.base|Компоненты (Base)]]
- [[00 Начало]]

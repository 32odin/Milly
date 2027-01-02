# Milly test vault (`vault_test`)

Это демонстрационная и тестовая база для Milly: её можно открыть в приложении как обычный vault и потрогать основные возможности без подготовки данных.

## Как открыть

- Запустить Milly с этой папкой:
  ```powershell
  milly --vault .\vault_test
  ```
или
  ```powershell
  milly-cli --vault .\vault_test open "00 Начало.md"
  ```
- Либо в приложении: **Открыть папку** → выбрать `vault_test`.

В папке есть `.milly/vault.toml`, поэтому Milly распознаёт её как vault.

## Что внутри

Начните с заметки [[00 Начало]] — там описан маршрут по примерам.

| Где | Что показывает |
| --- | --- |
| `Bases/Projects.base`, `Bases/Deadlines.base` | встроенные таблицы Bases: фильтры, формулы, сортировка, `groupBy`, `summaries`, лимит строк |
| `Bases/Projects Kanban.base`, `Projects Cards.base`, `Projects Calendar.base` | плагинные view-типы Bases (`kanban`, `cards`, `calendar`) из `milly-extras` |
| `Notes/Bases в заметке.md` | `base`-блоки прямо внутри Markdown-заметки |
| `Notes/Правила форматирования.md` | шпаргалка по разметке Milly: ссылки, вложения, теги, callout'ы, подсветка, подписи/рисунки, формулы и настройки редактора |
| `Notes/Диаграммы и математика.md` | Mermaid (включая Kanban-диаграмму), математика, графики |
| `Notes/Галерея Mermaid.md` | большая галерея Mermaid-диаграмм всех типов: flowchart, sequence, class, state, ER, mindmap, pie, gantt, quadrant, journey, radar, sankey, packet, architecture, kanban, timeline, gitGraph, xychart, treemap, block, requirement, C4, ZenUML |
| `Notes/Mermaid — новые семейства.md` | заметка-указатель: все семейства из официального списка перенесены в галерею и единый движок Next |
| `Notes/Dataview и задачи.md` | живые запросы Dataview (`TABLE`/`LIST`/`TASK`) и чекбоксы задач |
| `Canvas/Project Map.canvas` | JSON Canvas: группы, карточки заметок, связи, ссылки |
| `Notes/Markdown Playground.md` | Markdown, wiki-ссылки, встраивание заметки, изображение с подписью, таблица, код |
| `Notes/Оформление и сноски.md` | callout-блоки, сноски, цитаты, вложенные списки |
| `Notes/Плагин Git.md` | как включить и использовать опциональный Git-плагин: панель Git, команды и безопасность |
| `Notes/Vim режим.md` | как включить опциональный Vim-режим, основные клавиши и `.milly/vimrc` |
| `Daily notes/` | ежедневные заметки и лента Daily notes |
| `Templates/` | шаблоны с `{{date}}` / `{{time}}` |
| `Projects/` | 6 заметок-проектов с frontmatter для Bases/Kanban/графика связей |
| `Architecture/Архитектура Milly.md` | устройство Milly: слои, зависимости, плагины, данные, Mermaid/C4/ER/state/mindmap, Math, Dataview и fenced `base` |
| `Architecture/Components/` | карточки компонентов (`api`, `kernel`, `plugin-system`, `core`, `editor`, `native`, форматы и платформы) для Base, Dataview, Canvas и графа |
| `Architecture/Компоненты.base` | Base-каталог компонентов: формулы, группировка по слоям, summaries, table/list |
| `Architecture/Карта системы.canvas` | JSON Canvas: слои и зависимости компонентов, инварианты и хранилище |
| `Architecture/Технологии Milly.md`, `Architecture/Технологии.base`, `Architecture/Карта технологий.canvas` | гид по технологиям vault: Markdown, Math, Mermaid Next, Bases, Dataview, Canvas, плагины, sync, экспорт |

## Плагины

Встроенные плагины (`milly.bases`, `milly.dataview`, `milly.canvas`, `milly.math`, `milly.daily-notes`, `milly.books`) уже доступны. Mermaid-диаграммы рисует встроенный нативный рендерер Milly, без отдельного плагина.

Опциональные встроенные плагины **Git** и **Vim mode** выключены по умолчанию — включите их в **Настройки → Плагины → Встроенные**. Их описания и инструкции лежат в [[Notes/Плагин Git]] и [[Notes/Vim режим]]; в `.milly/vimrc` уже лежит безопасный пример конфигурации Vim.

Для трёх плагинных видов Bases установите официальные паки из каталога **Extensions** (Настройки → Плагины → Расширения):

- `bases.kanban` — вид `kanban` (доска по свойству `status`);
- `bases.cards` — вид `cards` (сетка карточек);
- `bases.calendar` — вид `calendar` (месяцы по свойству `due`).

Без них соответствующий `.base` покажет понятное сообщение `Base requires bases.kanban` (или `Base view ... is not available`) — это тоже полезный пример обработки ошибок. Mermaid-диаграмма `kanban` в `Notes/Диаграммы и математика.md` работает без внешних плагинов.

## Полезные команды и проверки

- **Bases:** откройте `Bases/Projects.base`; клик по строке/ячейке открывает заметку и панель **Свойства**. Переключатель **Table / List** внизу переписывает файл, сохраняя комментарии и неизвестные ключи.
- **Kanban:** установите `bases.kanban`, откройте `Bases/Projects Kanban.base` — колонки строятся по `status` (`todo`, `doing`, `review`, `done`). Другой пример — Mermaid `kanban` в `Notes/Диаграммы и математика.md`.
- **Dataview:** откройте `Notes/Dataview и задачи.md`; чекбоксы задач можно переключать прямо в таблице/списке.
- **Canvas:** откройте `Canvas/Project Map.canvas`; карточки заметок и ссылки кликабельны, узлы можно двигать и редактировать через панель Canvas.
- **Daily notes:** нажмите иконку календаря на боковой панели или выполните команду `Daily notes: open today`; в папке уже лежат примеры за 24–26.12.2026.
- **Поиск и ссылки:** поищите `project`, `Milly`, `дизайн`; откройте граф связей и панель Backlinks у заметки `Website Redesign`.
- **Экспорт:** откройте любую заметку и попробуйте экспорт в HTML/DOCX/PDF.

## Поддержание базы

`vault_test` в репозитории — живая демонстрационная база Milly. Когда меняются или дополняются функции форматирования, поведения или правила отображения, обновляйте и дополняйте соответствующие примеры здесь, `Notes/Правила форматирования.md` и в [[00 Начало]], чтобы база показывала актуальные возможности и оставалась рабочей. Для свободных экспериментов копируйте папку или правьте локальную копию: эталонный набор в репозитории должен оставаться целым.

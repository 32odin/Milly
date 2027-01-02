---
title: Архитектура Milly
type: architecture
tags: [architecture, milly, guide]
---

# Архитектура Milly

Milly — локальный редактор Markdown без WebView: тонкое ядро, плагины и скрипты поверх обычных файлов на диске. Этот раздел показывает устройство приложения через форматы, которые поддерживает сам vault: Mermaid, Canvas, Bases, Dataview, Markdown и Math.

> [!info] Главный инвариант
> Источник истины — обычные Markdown-файлы и вложения в vault. Приложение, поисковый индекс, история и настройки — это представления и кэши поверх файлов, а не отдельная база данных.

![[Attachments/milly-logo.png|160|center|Milly — локальный редактор Markdown]]

## 1. Слои и направление зависимостей

Зависимости направлены только вниз: `native → editor → kernel → api`. Плагины знают только `api`, а изменения контракта требуют ADR и увеличения `API_VERSION`.

```mermaid
flowchart TB
    native["native"] --> editor["editor"]
    native --> kernel["kernel"]
    native --> core["core"]
    editor --> core
    kernel --> api["api"]
    kernel --> core
    plugin_system["plugin-system"] --> kernel
    plugins["plugins/*"] --> api
    plugins --> formats["content · formats · mermaid · export"]
    core --> formats
    cli["cli"] --> core
    android["android"] --> native
```

Формально правило зависимостей можно записать как строгий частичный порядок слоёв:

$$
L(\text{api}) = 0,\quad L(\text{kernel}) = 1,\quad L(\text{editor}) = 2,\quad L(\text{native}) = 3
$$

$$
\forall (u \to v) \in E:\quad L(v) < L(u)
$$

То есть ребро зависимости всегда идёт от большего слоя к меньшему; обратная стрелка — архитектурная ошибка, а не стилевое предпочтение.

## 2. Контейнеры C4

```mermaid
C4Context
    title Milly
    Person(user, "Пользователь")
    System_Boundary(app, "Milly") {
        System(native, "Native UI", "Masonry + vello")
        System(kernel, "Kernel", "Команды и плагины")
        System(core, "Core", "Vault и поиск")
    }
    System_Ext(vault, "Vault", "Markdown и .milly")
    Rel(user, native, "пишет")
    Rel(native, kernel, "команды")
    Rel(kernel, core, "vault")
    Rel(core, vault, "чтение и запись")
```

```mermaid
architecture-beta
    group desktop(cloud)[Milly]
    service ui(server)[UI] in desktop
    service editor(server)[Editor] in desktop
    service kernel(server)[Kernel] in desktop
    service core(database)[Core] in desktop
    service files(disk)[Vault] in desktop
    ui:R --> L:editor
    editor:B --> T:core
    ui:B --> T:kernel
    kernel:R --> L:core
    core:B --> T:files
```

## 3. Как открывается и рендерится заметка

```mermaid
sequenceDiagram
    autonumber
    participant V as Vault
    participant C as Core
    participant N as Native
    participant E as Editor
    V->>C: открыть файл
    C->>C: индекс и ссылки
    C-->>N: NoteEntry
    N->>E: документ
    E-->>N: Scene и layout
    N-->>N: paint
```

> [!tip] Почему Scene
> Плагины не получают Masonry-виджеты и координаты окна: они возвращают нейтральный `Scene`, а нативный хост сам рисует его в светлой/тёмной теме. Поэтому один и тот же рендерер работает в редакторе, превью и экспорте.

## 4. Плагины и безопасность

```mermaid
sequenceDiagram
    autonumber
    participant U as User
    participant S as Settings
    participant K as Kernel
    participant H as Host
    U->>S: включить плагин
    S->>K: manifest и права
    K->>H: capabilities
    H-->>K: vault и network
    K-->>S: статус и команды
    S-->>U: страница плагина
```

```mermaid
stateDiagram-v2
    [*] --> Disabled
    Disabled --> Enabled: toggle
    Enabled --> Active: manifest OK
    Enabled --> Error: manifest / syntax error
    Active --> Disabled: disable
    Active --> Error: runtime failure
    Error --> Disabled: исправить
    Error --> Active: retry
```

Плагины бывают трёх видов: встроенные Rust-крейты (`milly.bases`, `milly.canvas`, `milly.math`, `milly.dataview`, `milly.daily-notes`, `milly.books`, `milly.speech`, Git, Vim), установленные `.millypack` и Lua-паки из `.milly/plugins/`. Разрешения (`vault_read`, `vault_write`, `network`, `filesystem`, `microphone`) проверяются в ядре, а safe mode и журнал решений доступны в **Настройки → Плагины**.

## 5. Данные: vault и устройство

```mermaid
erDiagram
    VAULT ||--o{ NOTE : "содержит"
    VAULT ||--o| VAULT_PROFILE : "vault.toml"
    VAULT ||--o| PLUGIN_LOCK : "plugins.lock"
    NOTE ||--o{ TAG : "метки"
    NOTE }o--o{ NOTE : "ссылки"
    APP_DATA ||--o| SETTINGS : "settings.json"
    APP_DATA ||--o| INDEX : "поиск"
    APP_DATA ||--o| SECRETS : "секреты"
```

| Живёт в vault (портативно) | Живёт в app data (на устройстве) |
| --- | --- |
| Markdown-заметки и вложения | `settings.json` |
| `.milly/vault.toml`, темы, сниппеты | `ui-state.sqlite3`, состояние окон |
| `.milly/plugins/`, `plugins.lock`, настройки плагинов | поисковый индекс и метаданные SQLite/Tantivy |
| `.base`, `.canvas`, шаблоны, ежедневные заметки | секреты, журнал MCP, история sync |

## 6. Контракт API

```mermaid
classDiagram
    class Host {
        +commands()
        +events()
        +settings()
    }
    class PluginRegistry {
        +activate()
        +deactivate()
    }
    class Command {
        +id
        +run()
    }
    class Scene {
        +nodes
        +hits
    }
    PluginRegistry --> Host
    PluginRegistry --> Command
    Host --> Scene
```

## 7. Интерфейс и настройки

```mermaid
block-beta
    columns 3
    ui["Native UI"]:3
    editor["Редактор"]:2
    settings["Настройки"]:1
    kernel["Kernel"]:2
    core["Core"]:1
```

- UI собран на **Masonry + vello** и не содержит WebView; темы и токены — общие для всех экранов.
- Настройки на десктопе открываются в отдельном перетаскиваемом окне; на широком экране шапка разделена на колонки, а на узком — компактный режим с одной стрелкой «назад».
- Не-Markdown файлы (изображения, видео, `.base`, `.canvas`) открываются вкладками в области редактора; плагинные страницы доступны из бокового меню и карточек плагинов.

## 8. Требования и проверки

```mermaid
requirementDiagram
    requirement deps {
        id: 1
        text: Зависимости только вниз
        risk: high
        verifymethod: test
    }
    requirement no_patch {
        id: 2
        text: Без vendor-патчей
        risk: medium
        verifymethod: inspection
    }
    requirement source_of_truth {
        id: 3
        text: Markdown — источник истины
        risk: high
        verifymethod: test
    }
    element health {
        type: проверка
    }
    element adr {
        type: ADR
    }
    health - satisfies -> deps
    health - satisfies -> no_patch
    adr - satisfies -> source_of_truth
```

| Правило | Где проверяется |
| --- | --- |
| Зависимости только вниз | `health/tests/architecture.rs`, `docs/ARCHITECTURE.md` |
| API меняется только через ADR | `docs/adr/`, `API_VERSION` |
| Нет vendor-патчей | `health`, ревью, `AGENTS.md` |
| Markdown — источник истины | индексация, история, sync, тесты vault |
| Дизайн только через токены | `ui::lint`, `docs/DESIGN.md` |

## 9. Навигация по крейтам

```mermaid
mindmap
  root((Milly))
    Контракт
      milly-api
      ADR + API_VERSION
    Рантайм
      milly-kernel
      milly-plugin-system
    Движки
      aquilum-core
      milly-editor
      graph · reader · cover · sync
    Форматы
      milly-content
      milly-formats
      milly-mermaid
      milly-export
    Интерфейс
      aquilum-native
      Masonry · vello
    Платформы
      android
      milly-cli
      aquilum-health
```

## 10. Путь изменения

```mermaid
timeline
    title Путь среза
    Спека : критерии : ADR
    Код : свой слой : адаптер
    Тесты : check : ui::lint
    Док : DESIGN : NEXT
    Выпуск : commit : release
```

## 11. Таблица компонентов

```dataview
TABLE WITHOUT ID file.name AS "Компонент", layer AS "Слой", crate AS "Крейт", status AS "Статус"
FROM "Architecture/Components"
SORT layer ASC, file.name ASC
```

> [!example] Инлайн-выборка через Base
> Тот же набор компонентов можно смотреть как таблицу Bases — отдельный файл [[Architecture/Компоненты.base|Компоненты.base]] и блок ниже.

```base
filters: 'file.inFolder("Architecture/Components") and (layer == "contract" or layer == "runtime")'
properties:
  file.name: {}
  crate: {}
  role: {}
views:
  - type: table
    order: [file.name, crate, role]
    sort:
      - property: file.name
        direction: asc
```

## Связанные материалы

- [[Architecture/Карта системы.canvas|Карта системы (Canvas)]]
- [[Architecture/Компоненты.base|Компоненты (Base)]]
- [[Architecture/Технологии Milly|Технологии Milly]]
- [[Architecture/Карта технологий.canvas|Карта технологий (Canvas)]]
- [[00 Начало]]
- [[Notes/Галерея Mermaid]]
- [[Notes/Правила форматирования]]
- Внешняя спецификация репозитория: `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, `docs/adr/`.

> [!warning] Не путать
> `docs/ARCHITECTURE.md` в репозитории — контракт для разработчиков; эта заметка — наглядная демонстрация того же устройства средствами самого vault.

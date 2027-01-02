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
    subgraph clients["Точки входа"]
        native["aquilum-native<br/>UI, редактор, хост"]
        cli["milly-cli<br/>headless CLI"]
        android["android<br/>мобильная оболочка"]
    end

    subgraph plugins["Плагины"]
        packs["plugins/*<br/>Bases, Canvas, Math, Git, Vim"]
        lua["Lua-паки<br/>.millypack / .milly/plugins"]
    end

    subgraph runtime["Контракт и рантайм"]
        api["milly-api<br/>Host, команды, события, Scene"]
        kernel["milly-kernel<br/>реестр, Lua, настройки, события"]
        plugin_system["milly-plugin-system<br/>manifest, lock, каталог, права"]
    end

    subgraph engines["Движки и форматы"]
        editor["milly-editor + milly-editor-ui"]
        core["aquilum-core<br/>файлы, поиск, история, sync, MCP"]
        formats["content, formats, mermaid, export"]
        extras["graph, reader, cover, secrets, speech, sync, theme, motion, i18n"]
    end

    native --> editor
    native --> kernel
    native --> plugin_system
    native --> core
    native --> extras
    editor --> core
    kernel --> api
    kernel --> core
    plugin_system --> kernel
    packs --> api
    packs --> formats
    lua --> kernel
    cli --> core
    cli --> export
    android --> native
    export --> formats
    formats --> content
    core --> formats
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
    title Milly — контекст и контейнеры
    Person(user, "Пользователь", "Пишет заметки, настраивает плагины")
    System_Boundary(app, "Milly") {
        System(native, "Native UI", "Masonry + vello, без WebView")
        System(kernel, "Kernel", "Команды, события, настройки, Lua")
        SystemDb(core, "Core", "Vault, SQLite, Tantivy, история")
        System(plugins, "Плагины", "Bases, Canvas, Math, Git, Vim")
    }
    System_Ext(vault, "Vault на диске", "Markdown, .base, .canvas, .milly")
    System_Ext(cloud, "Облако", "Dropbox / Yandex Disk / Syncthing")
    Rel(user, native, "Редактирует")
    Rel(native, kernel, "Команды и события")
    Rel(native, core, "Файлы и поиск")
    Rel(plugins, kernel, "Контракт API")
    Rel(core, vault, "Читает и пишет")
    Rel(core, cloud, "Синхронизирует")
```

```mermaid
architecture-beta
    group desktop(cloud)[Компьютер]
    group vault_dir(disk)[Vault]
    service ui(server)[Native UI] in desktop
    service kernel(server)[Kernel] in desktop
    service core(database)[Core] in desktop
    service editor(server)[Editor] in desktop
    service files(disk)[Markdown] in vault_dir
    service bases(database)[Bases] in vault_dir
    service canvas(disk)[Canvas] in vault_dir
    service sync(cloud)[Sync]
    ui:R --> L:editor
    editor:B --> T:core
    ui:B --> T:kernel
    kernel:R --> L:core
    core:B --> T:files
    core:R --> L:bases
    core:B --> T:canvas
    core:R --> L:sync
```

## 3. Как открывается и рендерится заметка

```mermaid
sequenceDiagram
    autonumber
    participant V as Vault
    participant C as Core
    participant N as Native UI
    participant E as Editor
    participant P as Plugin renderer
    V->>C: watcher / открытие файла
    C->>C: frontmatter, индекс, ссылки
    C-->>N: NoteEntry + содержимое
    N->>E: документ и история правок
    E->>P: fenced block (base, dataview, mermaid)
    P-->>E: Scene (нейтральные примитивы)
    E-->>N: layout + hit regions
    N-->>N: paint vello в окне
```

> [!tip] Почему Scene
> Плагины не получают Masonry-виджеты и координаты окна: они возвращают нейтральный `Scene`, а нативный хост сам рисует его в светлой/тёмной теме. Поэтому один и тот же рендерер работает в редакторе, превью и экспорте.

## 4. Плагины и безопасность

```mermaid
sequenceDiagram
    autonumber
    participant U as Пользователь
    participant S as Settings
    participant PS as Plugin system
    participant K as Kernel
    participant H as Host
    U->>S: включить плагин
    S->>PS: проверить manifest и права
    PS->>K: активировать плагин
    K->>H: запросить capabilities
    H-->>K: vault / network / settings
    K-->>S: статус, команды, настройки
    S-->>U: страница плагина и ошибки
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
    VAULT ||--o{ ATTACHMENT : "хранит"
    VAULT ||--o| VAULT_PROFILE : "описывает .milly/vault.toml"
    VAULT ||--o{ PLUGIN_PACK : "подключает"
    VAULT ||--o| PLUGIN_LOCK : "фиксирует plugins.lock"
    NOTE ||--o{ TAG : "помечена"
    NOTE }o--o{ NOTE : "wiki-ссылка"
    APP_DATA ||--o| SETTINGS : "settings.json"
    APP_DATA ||--o| INDEX : "SQLite / Tantivy"
    APP_DATA ||--o| SECRETS : "зашифрованные секреты"
    APP_DATA ||--o{ SNAPSHOT : "история"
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
        <<trait>>
        +commands()
        +events()
        +settings()
        +views()
        +vault()
    }
    class PluginRegistry {
        +register()
        +activate()
        +deactivate()
    }
    class Command {
        +id
        +label
        +run()
    }
    class Event {
        +name
        +payload
    }
    class Setting {
        +key
        +kind
        +value
    }
    class Scene {
        +nodes
        +hits
    }
    Host <|.. NativeHost
    PluginRegistry --> Host : использует
    PluginRegistry --> Command
    PluginRegistry --> Event
    PluginRegistry --> Setting
    Host --> Scene : render
```

## 7. Интерфейс и настройки

```mermaid
block-beta
    columns 3
    ui["Native UI: Masonry/vello + токены темы"]:3
    editor["Редактор, предпросмотр и вкладки"]:2
    settings["Отдельное окно настроек"]:1
    kernel["Kernel: команды, события, плагины"]:2
    core["Core: vault, поиск, история"]:1
```

- UI собран на **Masonry + vello** и не содержит WebView; темы и токены — общие для всех экранов.
- Настройки на десктопе открываются в отдельном перетаскиваемом окне; на широком экране шапка разделена на колонки, а на узком — компактный режим с одной стрелкой «назад».
- Не-Markdown файлы (изображения, видео, `.base`, `.canvas`) открываются вкладками в области редактора; плагинные страницы доступны из бокового меню и карточек плагинов.

## 8. Требования и проверки

```mermaid
requirementDiagram
    requirement deps {
        id: 1
        text: Зависимости идут только вниз по слоям
        risk: high
        verifymethod: test
    }
    requirement no_patch {
        id: 2
        text: Vendor-пакеты не патчатся
        risk: medium
        verifymethod: inspection
    }
    requirement source_of_truth {
        id: 3
        text: Markdown на диске остаётся источником истины
        risk: high
        verifymethod: test
    }
    element health {
        type: проверка репозитория
    }
    element adr {
        type: архитектурное решение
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
      milly-editor-ui
      graph / reader / cover / speech / sync
    Форматы
      milly-content
      milly-formats
      milly-mermaid
      milly-export
    Интерфейс
      aquilum-native
      Masonry + vello
    Платформы
      android
      milly-cli
      aquilum-health
```

## 10. Путь изменения

```mermaid
timeline
    title Как рождается вертикальный срез
    Постановка : Спека и критерии : ADR при смене контракта
    Реализация : Код в своём слое : Тонкий адаптер в native
    Проверка : cargo check --tests : Точечные тесты : ui::lint
    Документация : DESIGN / NEXT : Примеры в vault_test
    Выпуск : Коммит и push : Release-сборка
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

---
title: Галерея Mermaid
tags: [example, mermaid]
---

# Галерея Mermaid

Все диаграммы ниже рисует встроенный нативный рендерер Milly — без плагинов и внешних сервисов. Цвета, скругления, отступы и толщина линий автоматически подстраиваются под светлую/тёмную тему, акцент и тему vault. Попробуйте переключить тему и размер шрифта редактора — диаграммы перерисуются вместе с интерфейсом.

## Flowchart: развилка и подписи на рёбрах

```mermaid
flowchart TD
    Start([Начало]) --> Q{Выбор?}
    Q -- первый --> A[Путь А]
    Q -- второй --> B[Путь Б]
    Q -- третий --> C[Путь В]
    A --> End([Конец])
    B --> End
    C --> End
```

## Flowchart: цепочка с подписями

```mermaid
flowchart LR
    A[Сбор] -->|сырые данные| B[Очистка] -->|таблица| C[Анализ] -->|выводы| D[Отчёт]
    B -->|ошибки| E[Журнал]
```

## Flowchart: формы узлов

```mermaid
flowchart TD
    A[Прямоугольник] --> B(Скруглённый)
    B --> C([Стадион])
    C --> D[[Подпрограмма]]
    D --> E[(База)]
    E --> F((Круг))
    F --> G{Ромб}
    G --> H{{Шестиугольник}}
    H --> I[/Параллелограмм/]
    I --> J[\Обратный\]
    J --> K[/Трапеция\]
    K --> L>Флажок]
```

## Sequence diagram

```mermaid
sequenceDiagram
    participant U as Пользователь
    participant E as Редактор
    U->>E: Ввод текста
    E-->>U: Рендер превью
    Note over U,E: Живое обновление
```

## Class diagram

```mermaid
classDiagram
    class Animal {
        +String name
        +int age
        +eat() void
    }
    class Dog {
        +bark() void
    }
    class Cat {
        +meow() void
    }
    class Owner {
        +String name
    }
    Animal <|-- Dog
    Animal <|-- Cat
    Owner "1" --> "*" Animal : владеет
    Dog ..> Owner : слушается
```

## State diagram

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Active: старт
    state Active {
        [*] --> Loading
        Loading --> Ready: загружено
        state Ready {
            [*] --> Viewing
            Viewing --> Editing: правка
            Editing --> Viewing: сохранить
        }
    }
    Active --> Idle: стоп
    Active --> Error: сбой
    Error --> [*]
```

## ER diagram

```mermaid
erDiagram
    USER ||--o{ NOTE : "пишет"
    NOTE ||--o{ TAG : "помечена"
    NOTE }o--|| VAULT : "лежит в"
    USER ||--|| PROFILE : "имеет"
    NOTE ||--o{ NOTE : "ссылается"
    VAULT {
        string id PK
        string name
    }
    USER {
        string id PK
        string email
    }
```

## Mindmap

```mermaid
mindmap
  root((Milly))
    Редактор
      Живой предпросмотр
      Таблицы
    Поиск
      Опечатки
      BM25
    Граф
```

## Pie / donut

```mermaid
pie title Распределение
    "Код" : 45
    "Тесты" : 30
    "Документация" : 25
```

## Gantt

```mermaid
gantt
    title Выпуск Milly
    dateFormat YYYY-MM-DD
    section Диаграммы
    Раскладка      :done, a1, 2026-11-20, 3d
    Отрисовка      :active, a2, after a1, 5d
    section Проверка
    Телефон        :a3, after a2, 2d
    Выпуск         :milestone, after a3, 0d
```

## Quadrant chart

```mermaid
quadrantChart
    title Что делать дальше
    x-axis Мало усилий --> Много усилий
    y-axis Мало пользы --> Много пользы
    quadrant-1 Запланировать
    quadrant-2 Сделать сразу
    quadrant-3 Отложить
    quadrant-4 Не делать
    Mermaid: [0.7, 0.85]
    Тёмная тема: [0.2, 0.7]
    Экспорт PDF: [0.8, 0.3]
    Горячие клавиши: [0.3, 0.25]
```

## User journey

```mermaid
journey
    title Как я пишу заметку
    section Утро
      Открыть базу: 5: Я
      Найти заметку: 3: Я
    section День
      Писать: 4: Я, Кот
      Искать ссылку: 2: Я
```

## Radar

```mermaid
radar-beta
    title Навыки
    axis a["Код"], b["Дизайн"], c["Тексты"], d["Тесты"], e["Продукт"]
    curve x["Аня"]{4, 3, 5, 2, 4}
    curve y["Борис"]{3, 5, 2, 4, 3}
    max 5
```

## Sankey

```mermaid
sankey-beta
Заметки,Работа,120
Заметки,Книги,64
Заметки,Идеи,31
Работа,Проекты,80
Работа,Встречи,40
Книги,Цитаты,50
```

## Packet diagram

```mermaid
packet-beta
    title Заголовок TCP
    0-15: "Порт источника"
    16-31: "Порт назначения"
    32-63: "Номер последовательности"
    64-67: "Смещ."
    68-73: "Резерв"
    74-79: "Флаги"
    80-95: "Окно"
```

## Architecture

```mermaid
architecture-beta
    group local(cloud)[Компьютер]
    service editor(server)[Редактор] in local
    service index(database)[Индекс] in local
    service files(disk)[Файлы] in local
    service sync(internet)[Облако]
    editor:R --> L:index
    editor:B --> T:files
    files:R --> L:sync
```

## Kanban

```mermaid
kanban
  todo[Сделать]
    a[Тултипы графиков]@{ ticket: дизайн, priority: 'High' }
    b[Анимация частиц]@{ ticket: граф, priority: 'Low' }
  doing[В работе]
    c[Рендер диаграмм]@{ ticket: код, priority: 'Very High' }
    d[Свечение узлов]@{ ticket: граф, priority: 'High' }
    e[Тёмная тема]@{ ticket: дизайн, priority: 'Low' }
  done[Готово]
    f[Команды через /]@{ ticket: код }
    g[Макеты в Figma]@{ ticket: дизайн }
```

## Timeline

```mermaid
timeline
    title История
    section 2026
        2026-10 : Нативная версия
        2026-11 : Синхронизация : Mermaid
    section 2027
        2027-01 : Новые семейства
```

## Git graph

```mermaid
gitGraph
    commit
    branch native-ui
    commit
    checkout main
    merge native-ui
```

## Xychart

```mermaid
xychart-beta
    title "Заметки за полгода"
    x-axis [янв, фев, мар, апр, май, июн]
    y-axis "Заметок" 0 --> 120
    bar [30, 45, 60, 80, 95, 110]
    line [20, 40, 50, 75, 85, 100]
```

## Treemap

```mermaid
treemap-beta
"Заметки"
    "Работа": 120
    "Книги": 64
"Вложения"
    "Картинки": 80
    "PDF": 45
    "Аудио": 12
```

## Block diagram

```mermaid
block-beta
    columns 3
    a["Ввод"] b["Разбор"] c["Раскладка"]
    d["Холст"]:2 e(("Экран"))
    a --> b
    b --> c
    c --> d
    d --> e
```

## Requirement diagram

```mermaid
requirementDiagram
    requirement sync {
    id: 1
    text: Заметки синхронизируются с облаком
    risk: high
    verifymethod: test
    }
    element dropbox {
    type: сервис
    }
    dropbox - satisfies -> sync
```

## C4 context

```mermaid
C4Context
    title Milly
    Person(user, "Пользователь", "Пишет заметки")
    System_Boundary(app, "Приложение") {
        System(editor, "Редактор", "Живой предпросмотр")
        SystemDb(index, "Индекс", "Поиск по базе")
    }
    System_Ext(cloud, "Dropbox", "Облако")
    Rel(user, editor, "Пишет")
    Rel(editor, index, "Обновляет")
    Rel(editor, cloud, "Синхронизирует", "HTTPS")
```

## ZenUML

```mermaid
zenuml
    title Сохранение заметки
    @Actor Пользователь
    @Starter(Пользователь)
    Редактор.save(note) {
        result = Диск.write(note)
        if(result.ok) {
            Индекс.update(note)
        } else {
            return ошибка
        }
    }
```

## Sequence activations and frames

```mermaid
sequenceDiagram
    autonumber
    participant U as Пользователь
    participant A as Редактор
    participant D as Диск
    U->>+A: Сохранить
    alt Успех
        A->>+D: Записать
        D-->>-A: OK
        A-->>-U: Сохранено
    else Ошибка
        A-->>-U: Ошибка
    end
    Note over A,D: Проверка записи
```

## Quadrant long labels

```mermaid
quadrantChart
    title Длинные подписи
    x-axis Низкое усилие --> Очень высокое усилие
    y-axis Низкая сложность --> Очень высокая сложность
    quadrant-1 Быстрые победы для команды
    quadrant-2 Крупные стратегические проекты
    quadrant-3 Отложить до лучших времён
    quadrant-4 Простые улучшения
    Точка справа сверху: [0.96, 0.96]
    Точка слева снизу: [0.03, 0.04]
```

## Block groups, arrows and spaces

```mermaid
block-beta
    columns 5
    block:front["Интерфейс"]:2
        editor["Редактор"]
        space:1
    end
    block:core["Ядро"]:2
        parser["Парсер"]
        index["Индекс"]
    end
    storage[("Хранилище")]
    editor --> parser
    parser --> index
    index --> storage
    style editor fill:#eef
```

## Architecture icons

```mermaid
architecture-beta
    group computer[Компьютер]
    service editor(server)[Редактор] in computer
    service data(database)[База] in computer
    service disk(disk)[Файлы] in computer
    service cloud(cloud)[Облако]
    service net(internet)[Сеть]
    editor:R --> L:data
    data:R --> L:cloud
    cloud:R --> L:net
```

## Sankey flows

```mermaid
sankey-beta
Заметки,Редактор,80
Заметки,Поиск,40
Редактор,Экспорт PDF,30
Редактор,Сохранение,50
Поиск,Индекс,25
Поиск,Граф,15
Сохранение,Диск,50
```

## State choice, fork, join and notes

```mermaid
stateDiagram-v2
    [*] --> Check
    state Check <<choice>>
    Check --> Fast: быстро
    Check --> Slow: медленно
    state split <<fork>>
    Slow --> split
    split --> Left
    split --> Right
    state merge <<join>>
    Left --> merge
    Right --> merge
    merge --> Done
    Fast --> Done
    Done --> [*]
    note right of Fast: без очереди
    note left of Slow: с проверкой
```

## Sequence boxes and conditions

```mermaid
sequenceDiagram
    autonumber
    box Aqua Клиент
        participant U as Пользователь
    end
    box Purple Сервис
        participant A as Редактор
        participant D as Диск
    end
    U->>+A: Сохранить заметку
    loop Пока есть изменения
        A->>+D: Записать блок
        D-->>-A: Подтверждение
    end
    alt Успех
        A-->>-U: Сохранено
    else Ошибка записи
        A-->>-U: Показать ошибку
    end
```

## Class annotations and relations

```mermaid
classDiagram
    class Repository~T~ {
        <<interface>>
        +find(id) T
        +save(item T) void
    }
    class NoteRepo {
        +String path
        +find(id) Note
    }
    class TagRepo
    class Service
    Repository <|.. NoteRepo
    Repository <|.. TagRepo
    Service o-- NoteRepo : хранит
    Service *-- TagRepo : владеет
    Service --> Logger
```

## C4 container

```mermaid
C4Container
    title Milly в контейнерах
    Person(user, "Пользователь", "Пишет заметки")
    System_Boundary(app, "Milly") {
        Container(editor, "Редактор", "Rust", "Отрисовка и ввод")
        ContainerDb(index, "Индекс", "SQLite", "Поиск по базе")
    }
    System_Ext(cloud, "Dropbox", "Синхронизация")
    Rel(user, editor, "Использует")
    Rel(editor, index, "Индексирует")
    Rel(editor, cloud, "Синхронизирует", "HTTPS")
```

## Pie show data

```mermaid
pie showData
    title Заметки по папкам
    "Работа" : 45
    "Дом" : 30
    "Учёба" : 15
    "Прочее" : 10
```

## Xychart horizontal

```mermaid
xychart-beta horizontal
    title "Заметки по месяцам"
    x-axis [янв, фев, мар, апр]
    y-axis "Количество" 0 --> 80
    bar [20, 35, 50, 70]
    line [15, 30, 45, 65]
```

## Git graph top-bottom

```mermaid
gitGraph TB:
    commit
    branch feature
    commit
    checkout main
    merge feature
    commit
```

## Architecture nested groups and junction

```mermaid
architecture-beta
    group cloud[Облако]
    group app[Приложение] in cloud
    service editor(server)[Редактор] in app
    service store(database)[Хранилище]
    junction hub in app
    editor:B -- T:hub
    hub:B -- T:store
```

## Block vertical arrows

```mermaid
block-beta
    columns 3
    A["Старт"]
    B<["Вниз"]>(down)
    C<["Влево"]>(left)
    A --> B
    B --> C
```

## Requirement and ZenUML branches

```mermaid
requirementDiagram
    requirement sync {
        id: 1
        text: Заметки синхронизируются
        risk: high
        verifymethod: test
    }
    functionalRequirement offline {
        id: 2
        text: Работа без сети
        risk: medium
        verifymethod: inspection
    }
    element app {
        type: приложение
    }
    app - satisfies -> sync
    app - satisfies -> offline
```

```mermaid
zenuml
    title Проверка сохранения
    @Actor Пользователь
    @Starter(Пользователь)
    loop Каждый блок {
        Редактор.write(block) {
            return ok
        }
    }
    if(ok) {
        Индекс.update()
    } else {
        return ошибка
    }
    @return Готово
```

## Flowchart subgraph

```mermaid
flowchart LR
    subgraph Group
        One["Первый"] --> Two["Второй"]
    end
    Two --> Three["Результат"]
```

## C4 component, dynamic and deployment

```mermaid
C4Component
    title Диаграмма компонентов
    Component(a, "Компонент A", "Rust", "Готовит данные")
    Component(b, "Компонент B", "Rust", "Показывает результат")
    Rel(a, b, "Передаёт")
```

```mermaid
C4Dynamic
    title Динамическая диаграмма
    Component(a, "Компонент A", "Rust", "Готовит данные")
    Component(b, "Компонент B", "Rust", "Показывает результат")
    RelIndex(1, a, b, "Вызывает")
```

```mermaid
C4Deployment
    title Диаграмма развёртывания
    Deployment_Node(node, "Сервер", "Linux") {
        Container(app, "Milly", "Rust", "Редактор заметок")
    }
```

## Swimlane handoffs

```mermaid
---
title: Эскалация поддержки
---
swimlane LR
  accTitle: Эскалация поддержки
  accDescr {
    Запрос проходит поддержку и при необходимости инженеров.
  }
  subgraph Customer
    request[Открыть запрос]
    receive[Получить ответ]
  end
  subgraph Support
    triage[Разобрать запрос]
    answer[Отправить ответ]
  end
  subgraph Engineering
    investigate[Найти причину]
  end
  request --> triage
  triage -->|Известная проблема| answer
  triage -->|Нужны инженеры| investigate
  investigate --> answer
  answer --> receive
```

## TreeView

```mermaid
---
title: Структура проекта
config:
  treeView:
    showIcons: true
---
treeView
├── src/
│   ├── main.rs :::highlight icon(logos:rust) ## точка входа
│   └── view.rs ## отрисовка
├── Cargo.toml
└── README.md ## описание проекта
```

## Use Case

```mermaid
---
title: Оформление заказа
---
usecase
direction LR
actor Customer("Покупатель")
actor Staff("Сотрудник")@{ type: hollow, business: true } <<Employee>>
systemBoundary ordering["Оформление заказа"]@{ type: package }
  Browse("Каталог")
  Checkout("Оформление") <<Core>>
  Payment("Оплата")
end
note for Checkout "Проверка корзины"
Customer --> Checkout
Customer --> Browse
Checkout ..> : include Payment
Staff --> Checkout
```

## Ishikawa

```mermaid
---
title: Причины размытого фото
---
ishikawa
    Размытое фото
    Процесс
        Не в фокусе
        Выдержка
    Пользователь
        Дрожат руки
    Техника
        Грязный объектив
```

## Venn

```mermaid
---
title: Пересечение команд
---
venn
  set Frontend["Frontend"]:20
    text F1["React"]
  set Backend["Backend"]:12
    text B1["API"]
  set Design["Дизайн"]
    text D1["Макеты"]
  union Frontend,Backend["Общее API"]
  union Frontend,Backend,Design["Продукт"]
```

## Wardley

```mermaid
---
title: Стратегия чайной
---
wardley
size [1100, 700]
evolution Genesis / Concept -> Custom / Emerging -> Product / Converging -> Commodity / Accepted
anchor Business [0.92, 0.78]
component "Чай" [0.78, 0.62] (buy)
component "Кипяток" [0.62, 0.48]
pipeline "Кипяток" {
  component "Газовая плита" [0.25]
  component "Электрочайник" [0.70]
}
component "Электричество" [0.35, 0.82] (market)
Business -> "Чай"
"Чай" -> "Кипяток"
"Кипяток" -> "Электричество"
evolve "Кипяток" 0.68
note "Стандартизация ускоряет эволюцию" [0.18, 0.30]
```

## Cynefin

```mermaid
---
title: Разбор инцидента
---
cynefin
complex
  "Найти причину"
  "Эксперимент"
complicated
  "Анализ данных"
clear
  "Перезапуск"
chaotic
  "Вызвать дежурного"
confusion
  "Неизвестный сбой"
complex --> complicated : "Паттерн"
clear --> chaotic : "Самоуспокоенность"
```

## Railroad

```mermaid
railroad-ebnf
  title "Digit Definition"
  digit = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
```

## Agentflow

```mermaid
agentflow TB
  flow reviewer["Review Agent"]
    changes["Gather changes"]@{ shape: input }
    analyse["Analyse diff"]@{ shape: task }
    lint["run_linter"]@{ shape: tool }
    ok["Clean?"]@{ shape: decision }
    changes --> analyse --> lint --> ok
  end
```

## Event Modeling

```mermaid
eventmodeling
  tf 01 ui CartUI
  tf 02 cmd AddItem
  tf 03 evt ItemAdded
```

## JSON

```mermaid
json
  {
    "service": "checkout",
    "version": 3,
    "regions": ["us-east", "eu-west"]
  }
```

## YAML

```mermaid
yaml
  service: checkout
  version: 3
  regions:
    - us-east
    - eu-west
```

## Связанные заметки

- [[Notes/Диаграммы и математика]] — математика, график xychart и другие примеры
- [[Notes/Правила форматирования]]
- [[00 Начало]]

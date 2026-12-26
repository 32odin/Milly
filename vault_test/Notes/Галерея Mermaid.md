---
title: Галерея Mermaid
tags: [example, mermaid]
---

# Галерея Mermaid

Все диаграммы ниже рисует встроенный нативный рендерер Milly — без плагинов и
внешних сервисов. Цвета, скругления, отступы и толщина линий автоматически
подстраиваются под светлую/тёмную тему, акцент и тему vault. Попробуйте
переключить тему и размер шрифта редактора — диаграммы перерисуются вместе с
интерфейсом.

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

## Связанные заметки

- [[Notes/Диаграммы и математика]] — математика, график xychart и другие примеры
- [[Notes/Правила форматирования]]
- [[00 Начало]]

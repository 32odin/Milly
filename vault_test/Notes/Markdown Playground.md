---
title: Markdown Playground
type: note
tags: [example, markdown]
rating: 5
---

# Markdown Playground

Короткая заметка для проверки рендера Markdown, ссылок, встраивания и картинок.

## Текст и ссылки

Обычный абзац с **жирным**, *курсивом*, ~~зачёркнутым~~, `inline code` и
[внешней ссылкой](https://github.com/32odin/Milly). Wiki-ссылки:
[[Projects/Website Redesign|Website Redesign]], [[Projects/Mobile App]] и
[[00 Начало#1. Bases: таблицы, формулы и группировка|раздел про Bases]].

## Встроенная заметка

Ниже — живая карточка страницы (page embed). Клик открывает заметку:

![[Projects/Website Redesign]]

## Изображение с подписью

![Логотип Milly](Attachments/milly-logo.png)

![[Attachments/milly-logo.png|Логотип Milly — пример подписи к изображению]]

## Таблица

| Поле | Значение | Зачем |
| --- | --- | --- |
| `status` | `doing` | группировка в Bases/Kanban |
| `priority` | `high` | сортировка и цвет приоритета в Mermaid |
| `due` | `2027-01-15` | календарь и formula.days_left |

## Код

```rust
fn main() {
    let vault = "vault_test";
    println!("Hello from {vault}");
}
```

```yaml
formulas:
  remaining: hours_planned - hours_spent
```

## Список задач

- [x] Проверить жирный, курсив и зачёркивание
- [x] Проверить таблицу и код
- [ ] Проверить переносы строк и выделение
- [ ] Попробовать экспорт в HTML/DOCX/PDF

## Цитата

> [!quote]
> Заметка — это обычный `.md` или `.markdown` файл (а `.txt` открывается как
> простой текст). Milly не добавляет к нему проприетарный формат и не требует
> аккаунта.

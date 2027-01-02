---
title: "Хранение и синхронизация"
type: technology
family: system
format: ".milly/vault.toml + sync"
plugin: aquilum-core
interactive: true
summary: "Vault-портативный профиль и device-local данные; синхронизация Dropbox/Yandex Disk, Syncthing и история версий."
tags: [architecture/technology, architecture, sync]
---

# Хранение и синхронизация

У Milly два разных хранилища, и их важно не смешивать.

## Vault — портативно

Всё, что едет вместе с папкой vault через Syncthing, Git или флешку:

- Markdown-заметки и вложения;
- `.milly/vault.toml` — профиль vault (тема, плагины, сниппеты);
- `.milly/themes/<name>/theme.toml` — кастомные темы;
- `.milly/plugins/<id>/`, `plugins.lock`, настройки плагинов;
- `.base`, `.canvas`, шаблоны, ежедневные заметки.

## App data — на устройстве

Всё, что не должно попадать в vault:

- `settings.json`, `ui-state.sqlite3`, состояние окон;
- поисковый индекс SQLite/Tantivy;
- зашифрованные секреты и журнал MCP;
- записи и состояние синхронизации.

## Синхронизация и история

- Протокол синхронизации вынесен в `milly-sync`: решения full/delta, записи, OAuth, транспорт, провайдеры Dropbox/Yandex Disk.
- Syncthing и Git работают с vault как с обычной папкой; Milly отслеживает внешние изменения watcher'ом и хранит историю версий.
- Конфликтные копии и изменения на диске показываются баннером с действиями, а не молча перезаписывают заметку.
- Несколько окон могут держать разные vault; каждое окно ведёт свой профиль.

```mermaid
flowchart LR
    note["Заметка .md"] --> core["Core: watcher + история"]
    core --> index["SQLite / Tantivy кэш"]
    core --> sync["milly-sync"]
    sync --> cloud["Dropbox / Yandex Disk"]
    vault["Папка vault"] --> syncthing["Syncthing / Git"]
```

См. также [[Architecture/Архитектура Milly]].

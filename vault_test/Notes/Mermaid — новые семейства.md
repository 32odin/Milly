---
title: Mermaid — новые семейства
tags: [example, mermaid, roadmap]
---

# Mermaid — новые семейства

Примеры из официального списка семейств [Mermaid](https://mermaid.ai/open-source/syntax/), которые Milly пока не рисует в движке по умолчанию. Сейчас каждый блок показывает явную карточку «пока не поддерживается» — исходник остаётся в заметке и никуда не пропадает. Когда семейство переносится в Next, пример переезжает в [[Notes/Галерея Mermaid|Галерею Mermaid]] (так уже переехали Swimlanes, TreeView, Use Case, Ishikawa, Venn, Wardley, Cynefin, Railroad и Agentflow — смотрите их в Настройки → Mermaid → Next (предпросмотр)).

Список и порядок работ: [docs/MERMAID-COMPLIANCE.md](../../docs/MERMAID-COMPLIANCE.md).

## Event Modeling

```mermaid
eventmodeling
  tf 01 ui CartUI
  tf 02 cmd AddItem
  tf 03 evt ItemAdded
```

## JSON и YAML (beta)

```mermaid
json
  {
    "service": "checkout",
    "version": 3,
    "regions": ["us-east", "eu-west"]
  }
```

```mermaid
yaml
  service: checkout
  version: 3
  regions:
    - us-east
    - eu-west
```

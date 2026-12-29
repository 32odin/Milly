---
title: Mermaid — новые семейства
tags: [example, mermaid, roadmap]
---

# Mermaid — новые семейства

Примеры из официального списка семейств [Mermaid](https://mermaid.ai/open-source/syntax/), которые Milly пока не рисует. Сейчас каждый блок показывает явную карточку «пока не поддерживается» — исходник остаётся в заметке и никуда не пропадает. Когда семейство будет реализовано, пример переедет в [[Notes/Галерея Mermaid|Галерею Mermaid]].

Список и порядок работ: [docs/MERMAID-COMPLIANCE.md](../../docs/MERMAID-COMPLIANCE.md).

## Agentflow

```mermaid
agentflow TB
  flow reviewer["Review Agent"]
    changes["Gather changes"]@{ shape: input }
    analyse["Analyse diff"]@{ shape: task, instruction: "Review the diff." }
    ok["Clean?"]@{ shape: decision }
    changes --> analyse --> ok
  end
```

## Cynefin

```mermaid
cynefin
  clear
    "Best practice"
  complicated
    "Good practice"
  complex
    "Emergent practice"
  chaotic
    "Novel practice"
  clear --> complicated : "Pattern identified"
```

## Event Modeling

```mermaid
eventmodeling
  tf 01 ui CartUI
  tf 02 cmd AddItem
  tf 03 evt ItemAdded
```

## Ishikawa

```mermaid
ishikawa
  Blurry Photo
  Process
    Out of focus
    Shutter speed too slow
  User
    Shaky hands
  Equipment
    Dirty lens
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

## Railroad

```mermaid
railroad-ebnf
  title "Digit Definition"
  digit = "0" | "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" ;
```

## Swimlanes

```mermaid
swimlane LR
  subgraph Customer request[Request service]
    receive[Receive update]
  end
  subgraph Support triage[Triage request]
    answer[Send answer]
  end
  receive --> answer
```

## TreeView

```mermaid
treeView
  my-project/
    src/
      index.js
    package.json
    README.md
```

## Use Case

```mermaid
usecase direction LR
  actor Customer("Customer")
  systemBoundary "Order system"
    Checkout("Place order")
  end
  Customer --> Checkout
```

## Venn

```mermaid
venn
  title "Team overlap"
  set Frontend
  set Backend
  union Frontend,Backend["APIs"]
```

## Wardley

```mermaid
wardley
  title Tea Shop Value Chain
  anchor Business [0.95, 0.63]
  component Cup of Tea [0.79, 0.61]
  component Tea [0.63, 0.81]
  Business -> Cup of Tea
  Cup of Tea -> Tea
```

# Mermaid official syntax fixtures

Target documentation: **mermaid.ai/open-source v13.0.0** (checked 2026-12-29).
Each block keeps a representative official example with `%% expect:` labels so
the fixture test can verify composition (labels/shapes), not just that parsing
did not fail. Sources are the official syntax pages under
`https://mermaid.ai/open-source/syntax/`.

## Flowchart

```mermaid
%% family: Flowchart
%% source: https://mermaid.ai/open-source/syntax/flowchart.html
%% expect: Start
%% expect: Is it?
%% expect: Yes
%% expect: No
flowchart TD
    A[Start] --> B{Is it?}
    B -->|Yes| C["`**OK**`"]
    B -->|No| D[End]
```

```mermaid
%% family: Flowchart subgraph
%% source: https://mermaid.ai/open-source/syntax/flowchart.html
%% expect: One
%% expect: Two
%% expect: Group
flowchart LR
    subgraph Group
        A[One] --> B[Two]
    end
```

## Sequence

```mermaid
%% family: Sequence
%% source: https://mermaid.ai/open-source/syntax/sequenceDiagram.html
%% expect: Alice
%% expect: Bob
%% expect: Hello Bob, how are you?
%% expect: Great!
%% expect: Note over Alice,Bob
sequenceDiagram
    autonumber
    participant A as Alice
    participant B as Bob
    A->>+B: Hello Bob, how are you?
    B-->>-A: Great!
    Note over A,B: Note over Alice,Bob
    alt ok
        B->>A: Thanks
    end
```

## Class

```mermaid
%% family: Class
%% source: https://mermaid.ai/open-source/syntax/classDiagram.html
%% expect: Animal
%% expect: Duck
%% expect: isMammal()
%% expect: inherits
classDiagram
    class Animal {
        +int age
        +isMammal() bool
    }
    class Duck
    Animal <|-- Duck : inherits
```

## State

```mermaid
%% family: State
%% source: https://mermaid.ai/open-source/syntax/stateDiagram.html
%% expect: Still
%% expect: Moving
%% expect: Fast
%% expect: idle
stateDiagram-v2
    [*] --> Still
    Still --> Moving
    state Moving {
        [*] --> Fast
    }
    Moving --> [*]
    note right of Still: idle
```

## Entity Relationship

```mermaid
%% family: Entity Relationship
%% source: https://mermaid.ai/open-source/syntax/entityRelationshipDiagram.html
%% expect: CUSTOMER
%% expect: ORDER
%% expect: places
%% expect: string
%% expect: custNumber PK
erDiagram
    CUSTOMER ||--o{ ORDER : places
    CUSTOMER {
        string name
        string custNumber PK
    }
```

## Mindmap

```mermaid
%% family: Mindmap
%% source: https://mermaid.ai/open-source/syntax/mindmap.html
%% expect: mindmap
%% expect: Origins
%% expect: Long history
%% expect: Research
mindmap
  root((mindmap))
    Origins
      Long history
    Research
```

## Pie

```mermaid
%% family: Pie
%% source: https://mermaid.ai/open-source/syntax/pie.html
%% expect: Key elements
%% expect: Calm
%% expect: Focus
pie showData
    title Key elements
    "Calm" : 42
    "Focus" : 58
```

## Gantt

```mermaid
%% family: Gantt
%% source: https://mermaid.ai/open-source/syntax/gantt.html
%% expect: A Gantt Diagram
%% expect: SECTION
%% expect: A task
%% expect: After A
gantt
    title A Gantt Diagram
    dateFormat YYYY-MM-DD
    section Section
    A task :a1, 2024-01-01, 30d
    After A :after a1, 20d
```

## User Journey

```mermaid
%% family: User Journey
%% source: https://mermaid.ai/open-source/syntax/userJourney.html
%% expect: My working day
%% expect: Go to work
%% expect: Make tea
%% expect: Me
%% expect: Go home
journey
    title My working day
    section Go to work
      Make tea: 5: Me
      Go upstairs: 3: Me
    section Go home
      Go downstairs: 5: Me
```

## Quadrant

```mermaid
%% family: Quadrant
%% source: https://mermaid.ai/open-source/syntax/quadrantChart.html
%% expect: Reach and engagement
%% expect: We should expand
%% expect: Campaign A
%% expect: Campaign B
quadrantChart
    title Reach and engagement
    x-axis Low Reach --> High Reach
    y-axis Low Engagement --> High Engagement
    quadrant-1 We should expand
    quadrant-2 Need to promote
    quadrant-3 Re-evaluate
    quadrant-4 May be improved
    Campaign A: [0.3, 0.6]
    Campaign B: [0.7, 0.8]
```

## Radar

```mermaid
%% family: Radar
%% source: https://mermaid.ai/open-source/syntax/radar.html
%% expect: Skills
%% expect: Coding
%% expect: Design
%% expect: Team A
radar-beta
    title Skills
    axis a["Coding"], b["Design"], c["Testing"]
    curve x["Team A"]{4, 3, 5}
    max 5
```

## Sankey

```mermaid
%% family: Sankey
%% source: https://mermaid.ai/open-source/syntax/sankey.html
%% expect: A
%% expect: B
%% expect: C
sankey-beta
A,B,10
B,C,5
A,C,5
```

## Packet

```mermaid
%% family: Packet
%% source: https://mermaid.ai/open-source/syntax/packet.html
%% expect: TCP Packet
%% expect: Source Port
%% expect: Destination Port
%% expect: Sequence Number
packet-beta
    title TCP Packet
    0-15: "Source Port"
    16-31: "Destination Port"
    32-63: "Sequence Number"
```

## Treemap

```mermaid
%% family: Treemap
%% source: https://mermaid.ai/open-source/syntax/treemap.html
%% expect: Notes
%% expect: Work
%% expect: Home
%% expect: Tasks
%% expect: Open
treemap-beta
"Notes"
    "Work": 10
    "Home": 5
"Tasks"
    "Open": 3
```

## Requirement

```mermaid
%% family: Requirement
%% source: https://mermaid.ai/open-source/syntax/requirementDiagram.html
%% expect: test_req
%% expect: the test text.
%% expect: test_entity
%% expect: simulation
requirementDiagram
    requirement test_req {
        id: 1
        text: the test text.
        risk: high
        verifymethod: test
    }
    element test_entity {
        type: simulation
    }
    test_entity - satisfies -> test_req
```

## C4

```mermaid
%% family: C4 Context
%% source: https://mermaid.ai/open-source/syntax/c4.html
%% expect: System Context diagram for Internet Banking System
%% expect: Banking Customer A
%% expect: Internet Banking System
%% expect: Mainframe
%% expect: Uses
C4Context
    title System Context diagram for Internet Banking System
    Person(customerA, "Banking Customer A", "A customer")
    System(SystemAA, "Internet Banking System", "Allows customers")
    System_Ext(SystemE, "Mainframe", "Stores")
    Rel(customerA, SystemAA, "Uses")
    Rel(SystemAA, SystemE, "Uses")
```

```mermaid
%% family: C4 Container
%% source: https://mermaid.ai/open-source/syntax/c4.html
%% expect: Container diagram
%% expect: Customer
%% expect: Banking
%% expect: Web App
%% expect: Database
C4Container
    title Container diagram
    Person(customer, "Customer", "A customer")
    System_Boundary(c1, "Banking") {
        Container(web, "Web App", "Java", "Delivers")
        ContainerDb(db, "Database", "SQL", "Stores")
    }
    Rel(customer, web, "Uses")
```

```mermaid
%% family: C4 Component
%% source: https://mermaid.ai/open-source/syntax/c4.html
%% expect: Component diagram
%% expect: Component A
%% expect: Component B
C4Component
    title Component diagram
    Component(a, "Component A", "Tech", "Description")
    Component(b, "Component B", "Tech", "Description")
    Rel(a, b, "Calls")
```

```mermaid
%% family: C4 Dynamic
%% source: https://mermaid.ai/open-source/syntax/c4.html
%% expect: Dynamic diagram
%% expect: Component A
%% expect: Component B
%% expect: Calls
C4Dynamic
    title Dynamic diagram
    Component(a, "Component A", "Tech", "Description")
    Component(b, "Component B", "Tech", "Description")
    RelIndex(1, a, b, "Calls")
```

```mermaid
%% family: C4 Deployment
%% source: https://mermaid.ai/open-source/syntax/c4.html
%% expect: Deployment diagram
%% expect: Node A
%% expect: Component A
C4Deployment
    title Deployment diagram
    Deployment_Node(node, "Node A", "Server") {
        Container(a, "Component A", "Tech", "Description")
    }
```

## Architecture

```mermaid
%% family: Architecture
%% source: https://mermaid.ai/open-source/syntax/architecture.html
%% expect: API
%% expect: Database
%% expect: Server
%% expect: Internet
architecture-beta
    group api(cloud)[API]
    service db(database)[Database] in api
    service server(server)[Server] in api
    service internet(internet)[Internet]
    server:R -- L:db
    internet:R -- L:server
```

## Block

```mermaid
%% family: Block
%% source: https://mermaid.ai/open-source/syntax/block.html
%% expect: Input
%% expect: Process
%% expect: Output
block-beta
    columns 3
    a["Input"] b["Process"] c["Output"]
    a --> b
    b --> c
```

## Kanban

```mermaid
%% family: Kanban
%% source: https://mermaid.ai/open-source/syntax/kanban.html
%% expect: Todo
%% expect: Create docs
%% expect: In progress
%% expect: Fix bug
%% expect: Done
kanban
    todo[Todo]
        a[Create docs]
    doing[In progress]
        b[Fix bug]
    done[Done]
        c[Release]
```

## Timeline

```mermaid
%% family: Timeline
%% source: https://mermaid.ai/open-source/syntax/timeline.html
%% expect: History
%% expect: 2002
%% expect: LinkedIn
%% expect: 2004
%% expect: Facebook
%% expect: Google
%% expect: Web
%% expect: Instagram
timeline
    title History
    section Web
    2002 : LinkedIn
    2004 : Facebook : Google
       : Instagram
```

## GitGraph

```mermaid
%% family: GitGraph
%% source: https://mermaid.ai/open-source/syntax/gitgraph.html
%% expect: init
%% expect: feat
%% expect: release
gitGraph
    commit id: "init"
    branch develop
    checkout develop
    commit id: "feat"
    checkout main
    merge develop
    commit id: "release"
```

## XY Chart

```mermaid
%% family: XY Chart
%% source: https://mermaid.ai/open-source/syntax/xyChart.html
%% expect: Sales Revenue
%% expect: Revenue (in $)
%% expect: jan
xychart-beta
    title "Sales Revenue"
    x-axis [jan, feb, mar]
    y-axis "Revenue (in $)" 4000 --> 11000
    bar [5000, 6000, 7500]
    line [4200, 6500, 8000]
```

## ZenUML

```mermaid
%% family: ZenUML
%% source: https://mermaid.ai/open-source/syntax/zenuml.html
%% expect: Sequence
%% expect: Client
%% expect: A
%% expect: method()
zenuml
    title Sequence
    @Actor Client
    @Starter(Client)
    A.method() {
        B.call()
    }
```

## Swimlanes

```mermaid
%% family: Swimlanes
%% source: https://mermaid.ai/open-source/syntax/swimlanes.html
%% expect: Customer
%% expect: Support
%% expect: Engineering
%% expect: Request service
%% expect: Send answer
%% expect: Prepare fix
%% expect: Known issue
%% expect: Needs code change
swimlane LR
  subgraph Customer
    request[Request service]
    receive[Receive update]
  end
  subgraph Support
    triage[Triage request]
    answer[Send answer]
  end
  subgraph Engineering
    investigate[Investigate issue]
    fix[Prepare fix]
  end
  request --> triage
  triage -->|Known issue| answer
  triage -->|Needs code change| investigate
  investigate --> fix --> answer
  answer --> receive
```

## TreeView

```mermaid
%% family: TreeView
%% source: https://mermaid.ai/open-source/syntax/treeView.html
%% expect: my project
%% expect: src/
%% expect: index.ts
%% expect: entry point
%% expect: package.json
%% expect: README.md
treeView
    "my project"
        src/
            index.ts :::highlight icon(logos:typescript) ## entry point
        package.json
        README.md
```

## Use Case

```mermaid
%% family: Use Case
%% source: https://mermaid.ai/open-source/syntax/usecase.html
%% expect: Customer
%% expect: Order staff
%% expect: Ordering System
%% expect: Browse products
%% expect: Checkout
%% expect: Process payment
%% expect: Validates the cart before payment
%% expect: include
%% expect: Employee
%% expect: Awesome actor
%% expect: Icon actor
usecase
direction LR
actor Customer("Customer")
actor Staff("Order staff")@{ type: hollow, business: true } <<Employee>>
actor Awesome("Awesome actor")@{ type: awesome }
actor Icon("Icon actor")@{ icon: "fa:user" }
systemBoundary ordering["Ordering System"]@{ type: package }
  Browse("`**Browse** products`")
  Checkout("Checkout") <<Core>>
  Payment("Process payment")
end
note for Checkout "`Validates the **cart** before payment`"
Customer --> Checkout
Customer --> Browse
Checkout ..> : include Payment
Staff --> Checkout
Awesome --> Checkout
Icon --> Checkout
```

## Ishikawa

```mermaid
%% family: Ishikawa
%% source: https://mermaid.ai/open-source/syntax/ishikawa.html
%% expect: Blurry Photo
%% expect: Process
%% expect: Out of focus
%% expect: Equipment
%% expect: LENS
%% expect: Dirty lens
%% expect: Environment
%% expect: Too dark
ishikawa
    Blurry Photo
    Process
        Out of focus
        Shutter speed too slow
    Equipment
        LENS
            Dirty lens
            Damaged lens
        SENSOR
            Damaged sensor
    Environment
        Too dark
```

## Venn

```mermaid
%% family: Venn
%% source: https://mermaid.ai/open-source/syntax/venn.html
%% expect: Team overlap
%% expect: Frontend
%% expect: Backend
%% expect: APIs
%% expect: React
%% expect: OpenAPI
venn
  title "Team overlap"
  set Frontend["Frontend"]:20
    text F1["React"]
  set Backend["Backend"]:12
    text B1["API"]
  union Frontend,Backend["APIs"]:3
    text AB1["OpenAPI"]
```

## Wardley

```mermaid
%% family: Wardley
%% source: https://mermaid.ai/open-source/syntax/wardley.html
%% expect: Tea Shop Value Chain
%% expect: Business
%% expect: Cup of Tea
%% expect: Tea
%% expect: Hot Water
%% expect: Kettle
%% expect: Power
%% expect: Standardising power allows Kettles to evolve faster
wardley
title Tea Shop Value Chain
anchor Business [0.95, 0.63]
component Cup of Tea [0.79, 0.61]
component Tea [0.63, 0.81]
component Hot Water [0.52, 0.80]
component Kettle [0.43, 0.35]
component Power [0.10, 0.70]
Business -> Cup of Tea
Cup of Tea -> Tea
Cup of Tea -> Hot Water
Hot Water -> Kettle
Kettle -> Power
evolve Kettle 0.62
evolve Power 0.89
note "Standardising power allows Kettles to evolve faster" [0.30, 0.49]
```

## Cynefin

```mermaid
%% family: Cynefin
%% source: https://mermaid.ai/open-source/syntax/cynefin.html
%% expect: Strategy Categorization
%% expect: Complex
%% expect: Market research
%% expect: Competitive analysis
%% expect: Standard pricing
%% expect: Crisis management
%% expect: Pattern identified
%% expect: Complacency
cynefin
title Strategy Categorization
complex
  "Market research"
complicated
  "Competitive analysis"
clear
  "Standard pricing"
chaotic
  "Crisis management"
complex --> complicated : "Pattern identified"
clear --> chaotic : "Complacency"
```

## Railroad

```mermaid
%% family: Railroad
%% source: https://mermaid.ai/open-source/syntax/railroad.html
%% expect: Optional Sign
%% expect: sign
%% expect: number
%% expect: digit
%% expect: +
%% expect: -
railroad-ebnf
title "Optional Sign"
sign = "+" | "-" ;
number = sign? digit+ ;
digit = "0" | "1" ;
```

## Agentflow

```mermaid
%% family: Agentflow
%% source: https://mermaid.ai/open-source/syntax/agentflow.html
%% expect: Review Agent
%% expect: Gather changes
%% expect: Analyse diff
%% expect: run_linter
%% expect: Clean?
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
%% family: Event Modeling
%% source: https://mermaid.ai/open-source/syntax/eventmodeling.html
%% expect: CartUI
%% expect: AddItem
%% expect: ItemAdded
%% expect: description: string
%% expect: UI / Automation
%% expect: Command / Read Model
%% expect: Events
eventmodeling
tf 01 ui CartUI
tf 02 cmd AddItem { description: string }
tf 03 evt ItemAdded { description: string }
```

## Event Modeling Swimlane Layout

```mermaid
%% family: Event Modeling
%% source: https://mermaid.ai/open-source/syntax/eventmodeling.html
%% expect: CartUI
%% expect: AddItem
%% expect: ItemAdded
%% expect: UI / Automation
---
config:
  layout: swimlane
---
eventmodeling
tf 01 ui CartUI
tf 02 cmd AddItem
tf 03 evt ItemAdded
```

## JSON

```mermaid
%% family: JSON & YAML
%% source: https://mermaid.ai/open-source/syntax/json.html
%% expect: Service Manifest
%% expect: service
%% expect: checkout
%% expect: retry
%% expect: attempts
%% expect: database
%% expect: postgres
---
title: Service Manifest
---
json
direction LR
{
  "service": "checkout",
  "version": 3,
  "regions": ["us-east", "eu-west"],
  "retry": { "attempts": 3, "backoff": "250ms" },
  "database": { "engine": "postgres", "poolSize": 20 }
}
```

## YAML

```mermaid
%% family: JSON & YAML
%% source: https://mermaid.ai/open-source/syntax/json.html
%% expect: deploy-docs
%% expect: jobs
%% expect: build
%% expect: ubuntu-latest
%% expect: actions/checkout@v4
%% expect: pnpm build
yaml
direction LR
name: deploy-docs
on:
  push:
    branches:
      - develop
jobs:
  build:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - run: pnpm build
```

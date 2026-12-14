# Flowchart

## Custom colors, fonts, and edges

```mermaid
---
title: Print studio approval
config:
  flowchart:
    curve: step
---
flowchart LR
  accTitle: Print studio approval
  accDescr: A proof loops back through editing until it is ready to print.
  draft(["Draft received"]) --> proof["`Prepare the **proof**`"]
  proof --> check{"Approved?"}
  check -->|Yes| print[["Print run"]]
  check -.->|Revise| edit["Revise artwork"]
  edit --> proof

  classDef editorial fill:#fef3c7,stroke:#92400e,color:#451a03,font-family:Georgia,font-size:19px
  classDef mono fill:#cffafe,stroke:#155e75,color:#083344,font-family:Menlo,font-size:17px
  classDef approved fill:#065f46,stroke:#064e3b,color:#ffffff,font-weight:bold
  class draft,proof editorial
  class check,edit mono
  class print approved
  linkStyle 3 stroke:#b45309,stroke-width:3px,stroke-dasharray:5 4
```

## Top-down groups and varied shapes

```mermaid
graph TD
  Intake[/Delivery form/] --> Sort{Material?}
  subgraph cold["Cold storage"]
    Crate[(Chilled stock)] --> Check((Temperature check))
  end
  subgraph dry["Dry storage"]
    Rack[Stock rack] --> Audit[["Inventory audit"]]
  end
  Sort -->|Chilled| Crate
  Sort -->|Ambient| Rack
  Check --> Ready([Ready to dispatch])
  Audit --> Ready
  style Crate fill:#dbeafe,stroke:#1d4ed8
  style Rack fill:#fce7f3,stroke:#be185d
```

## Shape sampler with upward layout

```mermaid
flowchart BT
  Start([Capsule]) --> Round(Rounded)
  Round --> Choice{Decision}
  Choice --> Hex{{Preparation}}
  Choice --> Store[(Cylinder)]
  Hex ==> Finish((Circle))
  Store -.-> Finish
```

## Right-to-left layout

```mermaid
flowchart RL
  Delivery[Delivery] --> Dispatch[Dispatch]
  Dispatch --> Pack[Pack order]
  Pack --> Receipt[Receive order]
```

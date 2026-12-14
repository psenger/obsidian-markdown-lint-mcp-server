# State diagrams

## Composite state

```mermaid
stateDiagram-v2
  [*] --> Submitted
  Submitted --> Review
  state Review {
    [*] --> Inspecting
    Inspecting --> Approved: condition recorded
    Inspecting --> NeedsRepair: damage identified
    NeedsRepair --> Inspecting: repair complete
    Approved --> [*]
  }
  Review --> Loaned: checkout complete
  Loaned --> Returned: arrival scanned
  Returned --> [*]
```

## Basic state syntax

```mermaid
stateDiagram
  [*] --> Idle
  Idle --> Recording: start
  Recording --> Paused: pause
  Paused --> Recording: resume
  Recording --> Saved: finish
  Saved --> [*]
```

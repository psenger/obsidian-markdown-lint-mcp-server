# State diagrams

## Composite state

### Original in Obsidian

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

### Expected export

![Expected export](./expected/state-1.svg)

### Generated export

![Generated export](./generated/state-1.svg)

## Basic state syntax

### Original in Obsidian

```mermaid
stateDiagram
  [*] --> Idle
  Idle --> Recording: start
  Recording --> Paused: pause
  Paused --> Recording: resume
  Recording --> Saved: finish
  Saved --> [*]
```

### Expected export

![Expected export](./expected/state-2.svg)

### Generated export

![Generated export](./generated/state-2.svg)

# Block diagram

## Original in Obsidian

```mermaid
---
config:
  block:
    padding: 24
---
block
  columns 3
  desk["Ticket<br/>desk"] console["Booking console"]:2
  space queue["Reservation<br/>queue"] store[("Booking<br/>store")]
  desk --> queue
  console --> store
  queue --> store
  style desk fill:#c7d2fe,stroke:#3730a3
  style console fill:#f4f4f4,stroke:#d6d6d6
  style queue fill:#f4f4f4,stroke:#d6d6d6
  style store fill:#ccfbf1,stroke:#0f766e
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

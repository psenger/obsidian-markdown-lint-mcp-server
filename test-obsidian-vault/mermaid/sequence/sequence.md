# Sequence diagram

## Original in Obsidian

```mermaid
sequenceDiagram
  actor V as Visitor
  box rgb(220, 240, 255) Museum services
    participant D as Ticket desk
    participant R as Reservations
  end
  V->>D: Request a tour
  D->>R: Check capacity
  alt Seats available
    rect rgb(224, 246, 239)
      R-->>D: Hold two seats
      D-->>V: Share booking number
    end
  else Tour is full
    R-->>D: Return next time slot
    D-->>V: Offer a later tour
  end
  Note over V,D: Accessible tour requests are welcome
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

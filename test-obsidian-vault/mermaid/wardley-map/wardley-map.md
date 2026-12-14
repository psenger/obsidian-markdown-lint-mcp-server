# Wardley map

## Original in Obsidian

```mermaid
wardley-beta
  title Museum ticketing value chain
  anchor Visitor [0.95, 0.56]
  component Tour Booking [0.79, 0.48]
  component Seat Inventory [0.59, 0.54]
  component Ticket Delivery [0.55, 0.74]
  component Email Service [0.23, 0.86]

  Visitor -> Tour Booking
  Tour Booking -> Seat Inventory
  Tour Booking -> Ticket Delivery
  Ticket Delivery -> Email Service

  evolve Seat Inventory 0.73
  note "Reuse capacity rules across venues" [0.36, 0.53]
```

## Expected export

![Expected export|476](./expected.svg)

## Generated export

![Generated export|476](./generated.svg)

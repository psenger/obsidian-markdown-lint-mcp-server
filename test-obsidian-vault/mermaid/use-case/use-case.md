# Use case

## Original in Obsidian

```mermaid
usecase-beta
  direction LR
  actor Visitor("Visitor")
  actor Staff("Museum staff")
  systemBoundary "Tour desk"
    Find("Find a tour")
    Book("Reserve seats")
    Change("Change booking")
    Publish("Publish a time slot")
  end
  Visitor --> Find
  Visitor --> Book
  Visitor --> Change
  Staff --> Publish
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

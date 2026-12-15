# Swimlane

## Original in Obsidian

```mermaid
swimlane-beta LR
  subgraph Studio
    Draft[Submit artwork]
    Amend[Revise artwork]
  end
  subgraph Curator
    Review{Accept proof?}
    Sign[Sign off]
  end
  subgraph Printer
    Prepare[Prepare plates]
    Print[Print edition]
  end
  Draft --> Review
  Review -->|Changes| Amend
  Amend --> Review
  Review -->|Approved| Sign
  Sign --> Prepare --> Print
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

# Venn diagram

## Original in Obsidian

```mermaid
---
config:
  themeVariables:
    venn1: "#1d4ed8"
    venn2: "#0f766e"
    venn3: "#be185d"
---
venn-beta
  title Planning a visitor guide
  set Accessible
  set Affordable
  set Durable
  union Accessible,Affordable["Large print"]
  union Accessible,Durable["Braille signage"]
  union Affordable,Durable["Reusable guides"]
  union Accessible,Affordable,Durable["Shared priorities"]
```

## Expected export

![Expected export|527](./expected.svg)

## Generated export

![Generated export|527](./generated.svg)

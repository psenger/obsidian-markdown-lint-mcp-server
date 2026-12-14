# Radar chart

## Original in Obsidian

```mermaid
---
title: Tour format comparison
config:
  themeVariables:
    cScale0: "#1d4ed8"
    cScale1: "#b45309"
---
radar-beta
  axis a["Accessibility"], l["Learning"], p["Pace"], v["Variety"], c["Comfort"]
  curve g["Guided"]{88, 92, 62, 78, 84}
  curve s["Self-guided"]{81, 55, 95, 89, 70}
  min 0
  max 100
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

# Git graph

## Custom branch palette

```mermaid
---
config:
  themeVariables:
    git0: "#1d4ed8"
    git1: "#0f766e"
    git2: "#b45309"
---
gitGraph
  commit id: "Draft"
  branch captions
  checkout captions
  commit id: "Add captions"
  checkout main
  merge captions tag: "preview"
  branch accessibility
  checkout accessibility
  commit id: "Add transcripts"
  checkout main
  merge accessibility tag: "v1.0"
```

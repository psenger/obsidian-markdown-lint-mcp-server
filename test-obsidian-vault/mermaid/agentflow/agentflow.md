# Agentflow

## Original in Obsidian

```mermaid
---
config:
  theme: redux-color
  look: classic
  themeVariables:
    # Tool, task, decision, input, reference document, connector, action, group.
    borderColorArray:
      - "#306bd6"
      - "#dd7b2e"
      - "#54b65b"
      - "#d6434d"
      - "#56bcbb"
      - "#52525b"
      - "#7254e6"
      - "#db2777"
    bkgColorArray:
      - "#dfe0f3"
      - "#f7e2db"
      - "#e7f5e8"
      - "#f9e4e6"
      - "#e4ecef"
      - "#f4f4f5"
      - "#ebe7fb"
      - "#fcf4f8"
---
agentflow-beta TB
  brief["Exhibit brief"]@{ shape: input }
  flow editor["Exhibit editor"]
    direction TB
    outline["Outline gallery labels"]@{ shape: task }
    glossary["Exhibit glossary"]@{ shape: refdoc }
    check["Verify exhibit dates"]@{ shape: tool }
    outline --> check
    outline -.- glossary
  end
  approve["Review draft"]@{ shape: decision }
  print["Send to print"]@{ shape: action }
  brief --> editor --> approve --> print
```

## Expected export

![Expected export|379](./expected.svg)

## Generated export

![Generated export|379](./generated.svg)

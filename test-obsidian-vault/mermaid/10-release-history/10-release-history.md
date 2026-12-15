# Release history

A timeline gives milestone context, and the Git graph shows integration and hotfix branches.

1. Check the pilot milestone.
4. Check the first stable tag.

## Release milestones

### Original in Obsidian

```mermaid
timeline
  title Field guide release history
  section Discovery
    2024 Q1 : Interview readers : Define the first edition
    2024 Q2 : Assemble sample chapters
  section Pilot
    2024 Q3 : Publish a private preview : Gather field notes
    2024 Q4 : Revise the glossary
  section Launch
    2025 Q1 : Release the first edition : Publish accessibility notes
    2025 Q2 : Ship the first corrections
```

### Expected export

![Expected export](./expected/timeline-1.svg)

### Generated export

![Generated export](./generated/timeline-1.svg)

## Branch history

### Original in Obsidian

```mermaid
gitGraph
  commit id: "Initial field guide"
  branch pilot
  checkout pilot
  commit id: "Add sample chapters"
  commit id: "Apply field feedback"
  checkout main
  merge pilot tag: "preview"
  branch accessibility
  checkout accessibility
  commit id: "Add transcripts"
  checkout main
  merge accessibility tag: "v1.0.0"
  branch hotfix
  checkout hotfix
  commit id: "Correct page links"
  checkout main
  merge hotfix tag: "v1.0.1"
```

### Expected export

![Expected export](./expected/gitgraph-1.svg)

### Generated export

![Generated export](./generated/gitgraph-1.svg)

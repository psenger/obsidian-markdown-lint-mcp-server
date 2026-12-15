# Requirement diagram

## Original in Obsidian

```mermaid
requirementDiagram
  requirement accessible_label {
    id: 101
    text: Object labels support large print
    risk: medium
    verifymethod: inspection
  }
  requirement audio_transcript {
    id: 102
    text: Audio guides have transcripts
    risk: medium
    verifymethod: test
  }
  element gallery_guide {
    type: visitor guide
  }
  gallery_guide - satisfies -> accessible_label
  gallery_guide - satisfies -> audio_transcript
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

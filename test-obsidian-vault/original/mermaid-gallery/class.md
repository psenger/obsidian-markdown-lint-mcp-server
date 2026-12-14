# Class diagram

```mermaid
classDiagram
  direction LR
  class Exhibit {
    +String name
    +open()
    +close()
  }
  class DisplayCase {
    +String accession
    +inspect()
  }
  class AudioGuide {
    +String locale
    +play()
  }
  Exhibit "1" *-- "1..*" DisplayCase : contains
  Exhibit "1" o-- "0..*" AudioGuide : offers
  note for AudioGuide "Available in multiple languages"
```

# Entity-relationship diagram

## Original in Obsidian

```mermaid
erDiagram
  MEMBER ||--o{ RESERVATION : places
  WORKSHOP ||--o{ RESERVATION : receives
  INSTRUCTOR ||--o{ WORKSHOP : leads
  MEMBER {
    uuid member_id PK
    string display_name
  }
  WORKSHOP {
    uuid workshop_id PK
    uuid instructor_id FK
    datetime starts_at
  }
  RESERVATION {
    uuid reservation_id PK
    uuid member_id FK
    uuid workshop_id FK
    string status
  }
  INSTRUCTOR {
    uuid instructor_id PK
    string name
  }
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

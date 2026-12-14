# Architecture diagram

## Original in Obsidian

```mermaid
architecture-beta
  group museum(cloud)[Museum Platform]
  service web(internet)[Visitor Site] in museum
  service booking(server)[Booking Service] in museum
  service db(database)[Reservations] in museum
  service archive(disk)[Archive] in museum
  web:R --> L:booking
  booking:R --> L:db
  booking:B --> T:archive
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

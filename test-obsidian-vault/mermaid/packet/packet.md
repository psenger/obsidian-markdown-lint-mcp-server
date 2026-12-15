# Packet diagram

## Original in Obsidian

```mermaid
packet
  title Exhibit sensor message
  0-3: "Version"
  4-7: "Message type"
  8-15: "Sensor ID"
  16-23: "Reading"
  24-31: "Checksum"
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

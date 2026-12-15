# XY chart

## Bar and line overlay

## Original in Obsidian

```mermaid
---
config:
  themeVariables:
    xyChart:
      plotColorPalette: "#0f766e, #c2410c"
---
xychart
  title "Tours booked by month"
  x-axis [Jan, Feb, Mar, Apr, May]
  y-axis "Bookings" 0 --> 100
  bar [34, 46, 61, 57, 82]
  line [40, 50, 60, 70, 80]
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

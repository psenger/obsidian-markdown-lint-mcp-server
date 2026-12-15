# Gantt chart

## Original in Obsidian

```mermaid
gantt
  title Winter exhibit installation
  dateFormat YYYY-MM-DD
  axisFormat %d %b
  section Production
    Approve proofs      :done, proofs, 2027-01-11, 2d
    Print labels        :active, labels, after proofs, 4d
    Build display cases :crit, cases, after proofs, 6d
  section Gallery
    Install objects     :install, after cases, 3d
    Opening day         :milestone, opening, after install, 0d
```

## Expected export

![Expected export|527](./expected.svg)

## Generated export

![Generated export|527](./generated.svg)

# Archive migration plan

Four phases show the sequencing for twenty migration tasks.

##Checklist

+ Confirm storage capacity.
+ Reserve time for checksum verification.

## Migration schedule

## Original in Obsidian

```mermaid
gantt
  title Archive migration plan
  dateFormat YYYY-MM-DD
  section Preparation
  Catalog archives :t1, 2026-12-14, 1d
  Set retention rules :t2, after t1, 2d
  Map file paths :t3, after t2, 3d
  Review access :t4, after t3, 4d
  Approve the scope :t5, after t4, 5d
  section Pilot
  Select pilot data :t6, after t5, 1d
  Copy documents :t7, after t6, 2d
  Check checksums :t8, after t7, 3d
  Test retrieval :t9, after t8, 4d
  Review results :t10, after t9, 5d
  section Migration
  Freeze writes :t11, after t10, 1d
  Copy active data :t12, after t11, 2d
  Copy retained data :t13, after t12, 3d
  Build search indexes :t14, after t13, 4d
  Audit access :t15, after t14, 5d
  section Cutover
  Switch endpoints :t16, after t15, 1d
  Confirm retrieval :t17, after t16, 2d
  Monitor error rates :t18, after t17, 3d
  Retire old indexes :t19, after t18, 4d
  Close migration :t20, after t19, 5d
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

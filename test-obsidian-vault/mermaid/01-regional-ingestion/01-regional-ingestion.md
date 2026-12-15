# Regional ingestion topology

Eighteen city pipelines run the same sixteen ingestion steps before archiving their results.

* Review Sydney first.
* Compare archive links across regions.

### Regional pipelines

## Original in Obsidian

```mermaid
flowchart TB
  intake["Global intake"]
  archive["Global archive"]
  subgraph region1["Sydney"]
    direction LR
    r1s1["Receive batch"]
    r1s2["Check manifest"]
    r1s1 --> r1s2
    r1s3["Verify checksum"]
    r1s2 --> r1s3
    r1s4["Decode records"]
    r1s3 --> r1s4
    r1s5["Normalize fields"]
    r1s4 --> r1s5
    r1s6["Validate schema"]
    r1s5 --> r1s6
    r1s7["Deduplicate events"]
    r1s6 --> r1s7
    r1s8["Enrich records"]
    r1s7 --> r1s8
    r1s9["Match account"]
    r1s8 --> r1s9
    r1s10["Apply policy"]
    r1s9 --> r1s10
    r1s11["Stage changes"]
    r1s10 --> r1s11
    r1s12["Verify staging"]
    r1s11 --> r1s12
    r1s13["Commit changes"]
    r1s12 --> r1s13
    r1s14["Build index"]
    r1s13 --> r1s14
    r1s15["Publish metrics"]
    r1s14 --> r1s15
    r1s16["Close batch"]
    r1s15 --> r1s16
  end
  intake --> r1s1
  r1s16 --> archive
  subgraph region2["Melbourne"]
    direction LR
    r2s1["Receive batch"]
    r2s2["Check manifest"]
    r2s1 --> r2s2
    r2s3["Verify checksum"]
    r2s2 --> r2s3
    r2s4["Decode records"]
    r2s3 --> r2s4
    r2s5["Normalize fields"]
    r2s4 --> r2s5
    r2s6["Validate schema"]
    r2s5 --> r2s6
    r2s7["Deduplicate events"]
    r2s6 --> r2s7
    r2s8["Enrich records"]
    r2s7 --> r2s8
    r2s9["Match account"]
    r2s8 --> r2s9
    r2s10["Apply policy"]
    r2s9 --> r2s10
    r2s11["Stage changes"]
    r2s10 --> r2s11
    r2s12["Verify staging"]
    r2s11 --> r2s12
    r2s13["Commit changes"]
    r2s12 --> r2s13
    r2s14["Build index"]
    r2s13 --> r2s14
    r2s15["Publish metrics"]
    r2s14 --> r2s15
    r2s16["Close batch"]
    r2s15 --> r2s16
  end
  intake --> r2s1
  r2s16 --> archive
  subgraph region3["Brisbane"]
    direction LR
    r3s1["Receive batch"]
    r3s2["Check manifest"]
    r3s1 --> r3s2
    r3s3["Verify checksum"]
    r3s2 --> r3s3
    r3s4["Decode records"]
    r3s3 --> r3s4
    r3s5["Normalize fields"]
    r3s4 --> r3s5
    r3s6["Validate schema"]
    r3s5 --> r3s6
    r3s7["Deduplicate events"]
    r3s6 --> r3s7
    r3s8["Enrich records"]
    r3s7 --> r3s8
    r3s9["Match account"]
    r3s8 --> r3s9
    r3s10["Apply policy"]
    r3s9 --> r3s10
    r3s11["Stage changes"]
    r3s10 --> r3s11
    r3s12["Verify staging"]
    r3s11 --> r3s12
    r3s13["Commit changes"]
    r3s12 --> r3s13
    r3s14["Build index"]
    r3s13 --> r3s14
    r3s15["Publish metrics"]
    r3s14 --> r3s15
    r3s16["Close batch"]
    r3s15 --> r3s16
  end
  intake --> r3s1
  r3s16 --> archive
  subgraph region4["Perth"]
    direction LR
    r4s1["Receive batch"]
    r4s2["Check manifest"]
    r4s1 --> r4s2
    r4s3["Verify checksum"]
    r4s2 --> r4s3
    r4s4["Decode records"]
    r4s3 --> r4s4
    r4s5["Normalize fields"]
    r4s4 --> r4s5
    r4s6["Validate schema"]
    r4s5 --> r4s6
    r4s7["Deduplicate events"]
    r4s6 --> r4s7
    r4s8["Enrich records"]
    r4s7 --> r4s8
    r4s9["Match account"]
    r4s8 --> r4s9
    r4s10["Apply policy"]
    r4s9 --> r4s10
    r4s11["Stage changes"]
    r4s10 --> r4s11
    r4s12["Verify staging"]
    r4s11 --> r4s12
    r4s13["Commit changes"]
    r4s12 --> r4s13
    r4s14["Build index"]
    r4s13 --> r4s14
    r4s15["Publish metrics"]
    r4s14 --> r4s15
    r4s16["Close batch"]
    r4s15 --> r4s16
  end
  intake --> r4s1
  r4s16 --> archive
  subgraph region5["Adelaide"]
    direction LR
    r5s1["Receive batch"]
    r5s2["Check manifest"]
    r5s1 --> r5s2
    r5s3["Verify checksum"]
    r5s2 --> r5s3
    r5s4["Decode records"]
    r5s3 --> r5s4
    r5s5["Normalize fields"]
    r5s4 --> r5s5
    r5s6["Validate schema"]
    r5s5 --> r5s6
    r5s7["Deduplicate events"]
    r5s6 --> r5s7
    r5s8["Enrich records"]
    r5s7 --> r5s8
    r5s9["Match account"]
    r5s8 --> r5s9
    r5s10["Apply policy"]
    r5s9 --> r5s10
    r5s11["Stage changes"]
    r5s10 --> r5s11
    r5s12["Verify staging"]
    r5s11 --> r5s12
    r5s13["Commit changes"]
    r5s12 --> r5s13
    r5s14["Build index"]
    r5s13 --> r5s14
    r5s15["Publish metrics"]
    r5s14 --> r5s15
    r5s16["Close batch"]
    r5s15 --> r5s16
  end
  intake --> r5s1
  r5s16 --> archive
  subgraph region6["Hobart"]
    direction LR
    r6s1["Receive batch"]
    r6s2["Check manifest"]
    r6s1 --> r6s2
    r6s3["Verify checksum"]
    r6s2 --> r6s3
    r6s4["Decode records"]
    r6s3 --> r6s4
    r6s5["Normalize fields"]
    r6s4 --> r6s5
    r6s6["Validate schema"]
    r6s5 --> r6s6
    r6s7["Deduplicate events"]
    r6s6 --> r6s7
    r6s8["Enrich records"]
    r6s7 --> r6s8
    r6s9["Match account"]
    r6s8 --> r6s9
    r6s10["Apply policy"]
    r6s9 --> r6s10
    r6s11["Stage changes"]
    r6s10 --> r6s11
    r6s12["Verify staging"]
    r6s11 --> r6s12
    r6s13["Commit changes"]
    r6s12 --> r6s13
    r6s14["Build index"]
    r6s13 --> r6s14
    r6s15["Publish metrics"]
    r6s14 --> r6s15
    r6s16["Close batch"]
    r6s15 --> r6s16
  end
  intake --> r6s1
  r6s16 --> archive
  subgraph region7["Darwin"]
    direction LR
    r7s1["Receive batch"]
    r7s2["Check manifest"]
    r7s1 --> r7s2
    r7s3["Verify checksum"]
    r7s2 --> r7s3
    r7s4["Decode records"]
    r7s3 --> r7s4
    r7s5["Normalize fields"]
    r7s4 --> r7s5
    r7s6["Validate schema"]
    r7s5 --> r7s6
    r7s7["Deduplicate events"]
    r7s6 --> r7s7
    r7s8["Enrich records"]
    r7s7 --> r7s8
    r7s9["Match account"]
    r7s8 --> r7s9
    r7s10["Apply policy"]
    r7s9 --> r7s10
    r7s11["Stage changes"]
    r7s10 --> r7s11
    r7s12["Verify staging"]
    r7s11 --> r7s12
    r7s13["Commit changes"]
    r7s12 --> r7s13
    r7s14["Build index"]
    r7s13 --> r7s14
    r7s15["Publish metrics"]
    r7s14 --> r7s15
    r7s16["Close batch"]
    r7s15 --> r7s16
  end
  intake --> r7s1
  r7s16 --> archive
  subgraph region8["Canberra"]
    direction LR
    r8s1["Receive batch"]
    r8s2["Check manifest"]
    r8s1 --> r8s2
    r8s3["Verify checksum"]
    r8s2 --> r8s3
    r8s4["Decode records"]
    r8s3 --> r8s4
    r8s5["Normalize fields"]
    r8s4 --> r8s5
    r8s6["Validate schema"]
    r8s5 --> r8s6
    r8s7["Deduplicate events"]
    r8s6 --> r8s7
    r8s8["Enrich records"]
    r8s7 --> r8s8
    r8s9["Match account"]
    r8s8 --> r8s9
    r8s10["Apply policy"]
    r8s9 --> r8s10
    r8s11["Stage changes"]
    r8s10 --> r8s11
    r8s12["Verify staging"]
    r8s11 --> r8s12
    r8s13["Commit changes"]
    r8s12 --> r8s13
    r8s14["Build index"]
    r8s13 --> r8s14
    r8s15["Publish metrics"]
    r8s14 --> r8s15
    r8s16["Close batch"]
    r8s15 --> r8s16
  end
  intake --> r8s1
  r8s16 --> archive
  subgraph region9["Auckland"]
    direction LR
    r9s1["Receive batch"]
    r9s2["Check manifest"]
    r9s1 --> r9s2
    r9s3["Verify checksum"]
    r9s2 --> r9s3
    r9s4["Decode records"]
    r9s3 --> r9s4
    r9s5["Normalize fields"]
    r9s4 --> r9s5
    r9s6["Validate schema"]
    r9s5 --> r9s6
    r9s7["Deduplicate events"]
    r9s6 --> r9s7
    r9s8["Enrich records"]
    r9s7 --> r9s8
    r9s9["Match account"]
    r9s8 --> r9s9
    r9s10["Apply policy"]
    r9s9 --> r9s10
    r9s11["Stage changes"]
    r9s10 --> r9s11
    r9s12["Verify staging"]
    r9s11 --> r9s12
    r9s13["Commit changes"]
    r9s12 --> r9s13
    r9s14["Build index"]
    r9s13 --> r9s14
    r9s15["Publish metrics"]
    r9s14 --> r9s15
    r9s16["Close batch"]
    r9s15 --> r9s16
  end
  intake --> r9s1
  r9s16 --> archive
  subgraph region10["Wellington"]
    direction LR
    r10s1["Receive batch"]
    r10s2["Check manifest"]
    r10s1 --> r10s2
    r10s3["Verify checksum"]
    r10s2 --> r10s3
    r10s4["Decode records"]
    r10s3 --> r10s4
    r10s5["Normalize fields"]
    r10s4 --> r10s5
    r10s6["Validate schema"]
    r10s5 --> r10s6
    r10s7["Deduplicate events"]
    r10s6 --> r10s7
    r10s8["Enrich records"]
    r10s7 --> r10s8
    r10s9["Match account"]
    r10s8 --> r10s9
    r10s10["Apply policy"]
    r10s9 --> r10s10
    r10s11["Stage changes"]
    r10s10 --> r10s11
    r10s12["Verify staging"]
    r10s11 --> r10s12
    r10s13["Commit changes"]
    r10s12 --> r10s13
    r10s14["Build index"]
    r10s13 --> r10s14
    r10s15["Publish metrics"]
    r10s14 --> r10s15
    r10s16["Close batch"]
    r10s15 --> r10s16
  end
  intake --> r10s1
  r10s16 --> archive
  subgraph region11["Christchurch"]
    direction LR
    r11s1["Receive batch"]
    r11s2["Check manifest"]
    r11s1 --> r11s2
    r11s3["Verify checksum"]
    r11s2 --> r11s3
    r11s4["Decode records"]
    r11s3 --> r11s4
    r11s5["Normalize fields"]
    r11s4 --> r11s5
    r11s6["Validate schema"]
    r11s5 --> r11s6
    r11s7["Deduplicate events"]
    r11s6 --> r11s7
    r11s8["Enrich records"]
    r11s7 --> r11s8
    r11s9["Match account"]
    r11s8 --> r11s9
    r11s10["Apply policy"]
    r11s9 --> r11s10
    r11s11["Stage changes"]
    r11s10 --> r11s11
    r11s12["Verify staging"]
    r11s11 --> r11s12
    r11s13["Commit changes"]
    r11s12 --> r11s13
    r11s14["Build index"]
    r11s13 --> r11s14
    r11s15["Publish metrics"]
    r11s14 --> r11s15
    r11s16["Close batch"]
    r11s15 --> r11s16
  end
  intake --> r11s1
  r11s16 --> archive
  subgraph region12["Dunedin"]
    direction LR
    r12s1["Receive batch"]
    r12s2["Check manifest"]
    r12s1 --> r12s2
    r12s3["Verify checksum"]
    r12s2 --> r12s3
    r12s4["Decode records"]
    r12s3 --> r12s4
    r12s5["Normalize fields"]
    r12s4 --> r12s5
    r12s6["Validate schema"]
    r12s5 --> r12s6
    r12s7["Deduplicate events"]
    r12s6 --> r12s7
    r12s8["Enrich records"]
    r12s7 --> r12s8
    r12s9["Match account"]
    r12s8 --> r12s9
    r12s10["Apply policy"]
    r12s9 --> r12s10
    r12s11["Stage changes"]
    r12s10 --> r12s11
    r12s12["Verify staging"]
    r12s11 --> r12s12
    r12s13["Commit changes"]
    r12s12 --> r12s13
    r12s14["Build index"]
    r12s13 --> r12s14
    r12s15["Publish metrics"]
    r12s14 --> r12s15
    r12s16["Close batch"]
    r12s15 --> r12s16
  end
  intake --> r12s1
  r12s16 --> archive
  subgraph region13["Singapore"]
    direction LR
    r13s1["Receive batch"]
    r13s2["Check manifest"]
    r13s1 --> r13s2
    r13s3["Verify checksum"]
    r13s2 --> r13s3
    r13s4["Decode records"]
    r13s3 --> r13s4
    r13s5["Normalize fields"]
    r13s4 --> r13s5
    r13s6["Validate schema"]
    r13s5 --> r13s6
    r13s7["Deduplicate events"]
    r13s6 --> r13s7
    r13s8["Enrich records"]
    r13s7 --> r13s8
    r13s9["Match account"]
    r13s8 --> r13s9
    r13s10["Apply policy"]
    r13s9 --> r13s10
    r13s11["Stage changes"]
    r13s10 --> r13s11
    r13s12["Verify staging"]
    r13s11 --> r13s12
    r13s13["Commit changes"]
    r13s12 --> r13s13
    r13s14["Build index"]
    r13s13 --> r13s14
    r13s15["Publish metrics"]
    r13s14 --> r13s15
    r13s16["Close batch"]
    r13s15 --> r13s16
  end
  intake --> r13s1
  r13s16 --> archive
  subgraph region14["Tokyo"]
    direction LR
    r14s1["Receive batch"]
    r14s2["Check manifest"]
    r14s1 --> r14s2
    r14s3["Verify checksum"]
    r14s2 --> r14s3
    r14s4["Decode records"]
    r14s3 --> r14s4
    r14s5["Normalize fields"]
    r14s4 --> r14s5
    r14s6["Validate schema"]
    r14s5 --> r14s6
    r14s7["Deduplicate events"]
    r14s6 --> r14s7
    r14s8["Enrich records"]
    r14s7 --> r14s8
    r14s9["Match account"]
    r14s8 --> r14s9
    r14s10["Apply policy"]
    r14s9 --> r14s10
    r14s11["Stage changes"]
    r14s10 --> r14s11
    r14s12["Verify staging"]
    r14s11 --> r14s12
    r14s13["Commit changes"]
    r14s12 --> r14s13
    r14s14["Build index"]
    r14s13 --> r14s14
    r14s15["Publish metrics"]
    r14s14 --> r14s15
    r14s16["Close batch"]
    r14s15 --> r14s16
  end
  intake --> r14s1
  r14s16 --> archive
  subgraph region15["Seoul"]
    direction LR
    r15s1["Receive batch"]
    r15s2["Check manifest"]
    r15s1 --> r15s2
    r15s3["Verify checksum"]
    r15s2 --> r15s3
    r15s4["Decode records"]
    r15s3 --> r15s4
    r15s5["Normalize fields"]
    r15s4 --> r15s5
    r15s6["Validate schema"]
    r15s5 --> r15s6
    r15s7["Deduplicate events"]
    r15s6 --> r15s7
    r15s8["Enrich records"]
    r15s7 --> r15s8
    r15s9["Match account"]
    r15s8 --> r15s9
    r15s10["Apply policy"]
    r15s9 --> r15s10
    r15s11["Stage changes"]
    r15s10 --> r15s11
    r15s12["Verify staging"]
    r15s11 --> r15s12
    r15s13["Commit changes"]
    r15s12 --> r15s13
    r15s14["Build index"]
    r15s13 --> r15s14
    r15s15["Publish metrics"]
    r15s14 --> r15s15
    r15s16["Close batch"]
    r15s15 --> r15s16
  end
  intake --> r15s1
  r15s16 --> archive
  subgraph region16["Taipei"]
    direction LR
    r16s1["Receive batch"]
    r16s2["Check manifest"]
    r16s1 --> r16s2
    r16s3["Verify checksum"]
    r16s2 --> r16s3
    r16s4["Decode records"]
    r16s3 --> r16s4
    r16s5["Normalize fields"]
    r16s4 --> r16s5
    r16s6["Validate schema"]
    r16s5 --> r16s6
    r16s7["Deduplicate events"]
    r16s6 --> r16s7
    r16s8["Enrich records"]
    r16s7 --> r16s8
    r16s9["Match account"]
    r16s8 --> r16s9
    r16s10["Apply policy"]
    r16s9 --> r16s10
    r16s11["Stage changes"]
    r16s10 --> r16s11
    r16s12["Verify staging"]
    r16s11 --> r16s12
    r16s13["Commit changes"]
    r16s12 --> r16s13
    r16s14["Build index"]
    r16s13 --> r16s14
    r16s15["Publish metrics"]
    r16s14 --> r16s15
    r16s16["Close batch"]
    r16s15 --> r16s16
  end
  intake --> r16s1
  r16s16 --> archive
  subgraph region17["Manila"]
    direction LR
    r17s1["Receive batch"]
    r17s2["Check manifest"]
    r17s1 --> r17s2
    r17s3["Verify checksum"]
    r17s2 --> r17s3
    r17s4["Decode records"]
    r17s3 --> r17s4
    r17s5["Normalize fields"]
    r17s4 --> r17s5
    r17s6["Validate schema"]
    r17s5 --> r17s6
    r17s7["Deduplicate events"]
    r17s6 --> r17s7
    r17s8["Enrich records"]
    r17s7 --> r17s8
    r17s9["Match account"]
    r17s8 --> r17s9
    r17s10["Apply policy"]
    r17s9 --> r17s10
    r17s11["Stage changes"]
    r17s10 --> r17s11
    r17s12["Verify staging"]
    r17s11 --> r17s12
    r17s13["Commit changes"]
    r17s12 --> r17s13
    r17s14["Build index"]
    r17s13 --> r17s14
    r17s15["Publish metrics"]
    r17s14 --> r17s15
    r17s16["Close batch"]
    r17s15 --> r17s16
  end
  intake --> r17s1
  r17s16 --> archive
  subgraph region18["Jakarta"]
    direction LR
    r18s1["Receive batch"]
    r18s2["Check manifest"]
    r18s1 --> r18s2
    r18s3["Verify checksum"]
    r18s2 --> r18s3
    r18s4["Decode records"]
    r18s3 --> r18s4
    r18s5["Normalize fields"]
    r18s4 --> r18s5
    r18s6["Validate schema"]
    r18s5 --> r18s6
    r18s7["Deduplicate events"]
    r18s6 --> r18s7
    r18s8["Enrich records"]
    r18s7 --> r18s8
    r18s9["Match account"]
    r18s8 --> r18s9
    r18s10["Apply policy"]
    r18s9 --> r18s10
    r18s11["Stage changes"]
    r18s10 --> r18s11
    r18s12["Verify staging"]
    r18s11 --> r18s12
    r18s13["Commit changes"]
    r18s12 --> r18s13
    r18s14["Build index"]
    r18s13 --> r18s14
    r18s15["Publish metrics"]
    r18s14 --> r18s15
    r18s16["Close batch"]
    r18s15 --> r18s16
  end
  intake --> r18s1
  r18s16 --> archive
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

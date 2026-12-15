# Returns lifecycle

A return can move from intake through inspection, refund, rejection, or a customer dispute.

### Exceptions

_Hold_ a return when its shipment has no tracking ID.

## Return states

## Original in Obsidian

```mermaid
stateDiagram-v2
  [*] --> Requested
  Requested --> Approved : eligible
  Requested --> Rejected : outside return window
  Approved --> AwaitingParcel : label sent
  AwaitingParcel --> Expired : deadline elapsed
  AwaitingParcel --> InTransit : carrier scanned
  InTransit --> Received : warehouse accepted
  Received --> Inspecting
  Inspecting --> RefundPending : item accepted
  Inspecting --> Disputed : condition mismatch
  Disputed --> Inspecting : additional evidence
  Disputed --> Rejected : dispute denied
  RefundPending --> Refunded : settlement complete
  RefundPending --> ManualReview : settlement failed
  ManualReview --> RefundPending : retry approved
  Refunded --> [*]
  Rejected --> [*]
  Expired --> [*]
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

# Order batch sequence

Twenty order batches exercise ten services and twelve messages per batch.

The gateway sends _every_ order through the same checks.  
The audit stream records __shipment events__.

## Order processing

## Original in Obsidian

```mermaid
sequenceDiagram
  participant Portal
  participant Gateway
  participant Identity
  participant Catalog
  participant Inventory
  participant Ledger
  participant Payments
  participant Dispatch
  participant Events
  participant Audit
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 01
    Portal->>Gateway: Submit order 01
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 02
    Portal->>Gateway: Submit order 02
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 03
    Portal->>Gateway: Submit order 03
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 04
    Portal->>Gateway: Submit order 04
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 05
    Portal->>Gateway: Submit order 05
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 06
    Portal->>Gateway: Submit order 06
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 07
    Portal->>Gateway: Submit order 07
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 08
    Portal->>Gateway: Submit order 08
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 09
    Portal->>Gateway: Submit order 09
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 10
    Portal->>Gateway: Submit order 10
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 11
    Portal->>Gateway: Submit order 11
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 12
    Portal->>Gateway: Submit order 12
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 13
    Portal->>Gateway: Submit order 13
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 14
    Portal->>Gateway: Submit order 14
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 15
    Portal->>Gateway: Submit order 15
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 16
    Portal->>Gateway: Submit order 16
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 17
    Portal->>Gateway: Submit order 17
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 18
    Portal->>Gateway: Submit order 18
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(240, 244, 255)
    Note over Portal,Audit: Order batch 19
    Portal->>Gateway: Submit order 19
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
  rect rgb(224, 244, 255)
    Note over Portal,Audit: Order batch 20
    Portal->>Gateway: Submit order 20
    Gateway->>Identity: Validate session
    Identity-->>Gateway: Session accepted
    Gateway->>Catalog: Resolve product codes
    Catalog->>Inventory: Reserve units
    Inventory-->>Gateway: Hold confirmed
    Gateway->>Payments: Authorize total
    Payments->>Ledger: Record authorization
    Gateway->>Dispatch: Request shipment
    Dispatch->>Events: Publish shipment created
    Events-)Audit: Record event
    Gateway-->>Portal: Return confirmation
  end
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

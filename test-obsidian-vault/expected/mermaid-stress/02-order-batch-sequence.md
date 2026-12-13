---
mermaid_svg_source: base64-embedded
---
# Order batch sequence

Twenty order batches exercise ten services and twelve messages per batch.

The gateway sends _every_ order through the same checks.  
The audit stream records __shipment events__.

## Order processing

![sequence diagram 1](attachments/expected/mermaid-stress/02-order-batch-sequence/sequence-1.svg)

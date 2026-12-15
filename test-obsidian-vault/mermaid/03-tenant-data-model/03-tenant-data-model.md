# Tenant data model

Ten business domains each contain eight tables, grouped under a tenant.

| Domain | Detail |
|---|---|
| Tenant | Shared parent |

## Entity relationships

## Original in Obsidian

```mermaid
erDiagram
  TENANT {
    uuid id PK
    string name
  }
  TENANT ||--o{ IDENTITY_SPACE : owns
  IDENTITY_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  IDENTITY_SPACE ||--o{ IDENTITY_ACCOUNT : groups
  IDENTITY_ACCOUNT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_PROFILE : groups
  IDENTITY_PROFILE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_ROLE : groups
  IDENTITY_ROLE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_SESSION : groups
  IDENTITY_SESSION {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_TOKEN : groups
  IDENTITY_TOKEN {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_DEVICE : groups
  IDENTITY_DEVICE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_INVITATION : groups
  IDENTITY_INVITATION {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  IDENTITY_SPACE ||--o{ IDENTITY_CONSENT : groups
  IDENTITY_CONSENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ BILLING_SPACE : owns
  BILLING_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  BILLING_SPACE ||--o{ BILLING_INVOICE : groups
  BILLING_INVOICE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_PAYMENT : groups
  BILLING_PAYMENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_REFUND : groups
  BILLING_REFUND {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_CREDIT : groups
  BILLING_CREDIT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_TAX : groups
  BILLING_TAX {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_PLAN : groups
  BILLING_PLAN {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_CHARGE : groups
  BILLING_CHARGE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  BILLING_SPACE ||--o{ BILLING_RECEIPT : groups
  BILLING_RECEIPT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ CATALOG_SPACE : owns
  CATALOG_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  CATALOG_SPACE ||--o{ CATALOG_PRODUCT : groups
  CATALOG_PRODUCT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_VARIANT : groups
  CATALOG_VARIANT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_PRICE : groups
  CATALOG_PRICE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_TAG : groups
  CATALOG_TAG {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_BRAND : groups
  CATALOG_BRAND {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_CATEGORY : groups
  CATALOG_CATEGORY {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_SPEC : groups
  CATALOG_SPEC {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  CATALOG_SPACE ||--o{ CATALOG_ASSET : groups
  CATALOG_ASSET {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ SHIPPING_SPACE : owns
  SHIPPING_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  SHIPPING_SPACE ||--o{ SHIPPING_SHIPMENT : groups
  SHIPPING_SHIPMENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_PARCEL : groups
  SHIPPING_PARCEL {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_CARRIER : groups
  SHIPPING_CARRIER {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_ROUTE : groups
  SHIPPING_ROUTE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_ADDRESS : groups
  SHIPPING_ADDRESS {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_RATE : groups
  SHIPPING_RATE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_TRACKING : groups
  SHIPPING_TRACKING {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SHIPPING_SPACE ||--o{ SHIPPING_LABEL : groups
  SHIPPING_LABEL {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ SUPPORT_SPACE : owns
  SUPPORT_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  SUPPORT_SPACE ||--o{ SUPPORT_TICKET : groups
  SUPPORT_TICKET {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_COMMENT : groups
  SUPPORT_COMMENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_QUEUE : groups
  SUPPORT_QUEUE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_AGENT : groups
  SUPPORT_AGENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_PRIORITY : groups
  SUPPORT_PRIORITY {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_ARTICLE : groups
  SUPPORT_ARTICLE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_SURVEY : groups
  SUPPORT_SURVEY {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SUPPORT_SPACE ||--o{ SUPPORT_ESCALATION : groups
  SUPPORT_ESCALATION {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ ANALYTICS_SPACE : owns
  ANALYTICS_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_EVENT : groups
  ANALYTICS_EVENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_DIMENSION : groups
  ANALYTICS_DIMENSION {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_METRIC : groups
  ANALYTICS_METRIC {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_REPORT : groups
  ANALYTICS_REPORT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_SEGMENT : groups
  ANALYTICS_SEGMENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_EXPORT : groups
  ANALYTICS_EXPORT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_JOB : groups
  ANALYTICS_JOB {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  ANALYTICS_SPACE ||--o{ ANALYTICS_FILTER : groups
  ANALYTICS_FILTER {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ PURCHASING_SPACE : owns
  PURCHASING_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  PURCHASING_SPACE ||--o{ PURCHASING_ORDER : groups
  PURCHASING_ORDER {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_LINE : groups
  PURCHASING_LINE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_CART : groups
  PURCHASING_CART {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_COUPON : groups
  PURCHASING_COUPON {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_QUOTE : groups
  PURCHASING_QUOTE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_SUPPLIER : groups
  PURCHASING_SUPPLIER {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_RETURN : groups
  PURCHASING_RETURN {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  PURCHASING_SPACE ||--o{ PURCHASING_APPROVAL : groups
  PURCHASING_APPROVAL {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ STORAGE_SPACE : owns
  STORAGE_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  STORAGE_SPACE ||--o{ STORAGE_WAREHOUSE : groups
  STORAGE_WAREHOUSE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_BIN : groups
  STORAGE_BIN {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_STOCK : groups
  STORAGE_STOCK {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_HOLD : groups
  STORAGE_HOLD {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_TRANSFER : groups
  STORAGE_TRANSFER {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_COUNT : groups
  STORAGE_COUNT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_DAMAGE : groups
  STORAGE_DAMAGE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  STORAGE_SPACE ||--o{ STORAGE_REPLENISHMENT : groups
  STORAGE_REPLENISHMENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ SECURITY_SPACE : owns
  SECURITY_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  SECURITY_SPACE ||--o{ SECURITY_POLICY : groups
  SECURITY_POLICY {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_RULE : groups
  SECURITY_RULE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_GRANT : groups
  SECURITY_GRANT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_KEY : groups
  SECURITY_KEY {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_BINDING : groups
  SECURITY_BINDING {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_AUDIT : groups
  SECURITY_AUDIT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_INCIDENT : groups
  SECURITY_INCIDENT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  SECURITY_SPACE ||--o{ SECURITY_REVIEW : groups
  SECURITY_REVIEW {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  TENANT ||--o{ MESSAGING_SPACE : owns
  MESSAGING_SPACE {
    uuid id PK
    uuid tenant_id FK
  }
  MESSAGING_SPACE ||--o{ MESSAGING_TOPIC : groups
  MESSAGING_TOPIC {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_MESSAGE : groups
  MESSAGING_MESSAGE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_SUBSCRIPTION : groups
  MESSAGING_SUBSCRIPTION {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_ATTEMPT : groups
  MESSAGING_ATTEMPT {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_TEMPLATE : groups
  MESSAGING_TEMPLATE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_CHANNEL : groups
  MESSAGING_CHANNEL {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_PREFERENCE : groups
  MESSAGING_PREFERENCE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
  MESSAGING_SPACE ||--o{ MESSAGING_BOUNCE : groups
  MESSAGING_BOUNCE {
    uuid id PK
    uuid space_id FK
    string name
    datetime created_at
  }
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

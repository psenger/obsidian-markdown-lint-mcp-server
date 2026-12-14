# Library membership journey

A first-time library visitor signs up, borrows a book, and renews it online.

The _visitor_ and __librarian__ share the checkout tasks.  

## First visit to first renewal

## Original in Obsidian

```mermaid
journey
  title New library member
  section Find and join
    Find the nearest branch: 5: Visitor
    Complete the membership form: 3: Visitor
    Verify identity: 4: Visitor, Librarian
    Collect membership card: 5: Visitor, Librarian
  section Borrow a book
    Search the catalogue: 4: Visitor
    Locate the shelf: 3: Visitor
    Scan the book at checkout: 5: Visitor, Librarian
  section Renew online
    Receive a due date reminder: 5: Visitor
    Find the loan in the portal: 4: Visitor
    Confirm the new due date: 5: Visitor
```

## Expected export

![Expected export](./expected.svg)

## Generated export

![Generated export](./generated.svg)

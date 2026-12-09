# Supplier Dispute Lab

A small offline Rust CLI that compares two synthetic Oracle Fusion purchase-order price revisions, receipt history, and one matched invoice line. The latest PO price is R90.00; the last receipt and invoice cover 40 units billed at R100.00, indicating R400.00 for review.

## Run

From this directory:

    cargo run --offline --locked
    cargo test --offline --locked

The CLI reads the checked-in files under fixtures/. It makes no network calls and uses only the Rust standard library. The fixture reader intentionally supports a small unquoted CSV subset.

## Case and contract

- Contract and field boundaries: docs/contract.md
- Build roadmap: docs/roadmap.md
- Fixtures: fixtures/purchase_order_revisions.csv, fixtures/receivingTransactionsHistory.csv, and fixtures/invoice_lines.csv
- Exact output: expected/output.txt

The price difference is calculated against the latest revision only, and the invoice is matched to the latest receipt by RcvTransactionId. The CLI reports evidence for review and changes no records.

## Official API references

- [Oracle Fusion Purchase Orders REST API](https://docs.oracle.com/en/cloud/saas/procurement/26d/fapra/api-purchase-orders.html)
- [Oracle Fusion Get Purchase Orders schema](https://docs.oracle.com/en/cloud/saas/procurement/26d/fapra/op-purchaseorders-get.html)
- [Oracle Fusion Receiving Transactions History](https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26d/fasrp/op-receivingtransactionshistory-get.html)
- [Oracle Fusion Invoice Lines REST endpoints](https://docs.oracle.com/en/cloud/saas/financials/26d/farfa/api-invoices-invoice-lines.html)
- [Oracle Fusion Get Invoice Lines schema](https://docs.oracle.com/en/cloud/saas/financials/26d/farfa/op-invoices-invoicesuniqid-child-invoicelines-get.html)

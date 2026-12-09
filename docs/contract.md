# Case contract

## Scope

This starter compares a single ZAR purchase-order line across two synthetic revisions with Oracle Fusion receiving history and one invoice line. It checks the invoice's receipt reference and computes a positive price difference against the latest PO revision. It produces a review summary only.

## Input and documented fields

The CSVs flatten selected documented Oracle Fusion REST properties:

- purchase_order_revisions.csv uses Revision from the purchase order header and OrderNumber, LineNumber, POLineId, Quantity, Price, and CurrencyCode from purchase-order/line data.
- receivingTransactionsHistory.csv uses TransactionId, TransactionTypeCode, TransactionDate, PONumber, POLineNumber, and Quantity.
- invoice_lines.csv uses InvoiceId, InvoiceLineId, LineNumber, PurchaseOrderNumber, PurchaseOrderLineNumber, Quantity, UnitPrice, and RcvTransactionId from Payables invoice/line data.

The current PO line price is R90.00 at revision 1. Revision 0 shows R80.00. The receiving history records 60 units followed by 40 units. The invoice line references the second receipt and bills those 40 units at R100.00. The indicated variance is 40 x (R100.00 - R90.00) = R400.00.

## Illustrative projection boundary

The revision CSV is a lab-built historical comparison, not a claim that one purchaseOrders response returns revision history. Revision is a documented PO header field; Price and Quantity are documented PO line fields. Each row pairs a synthetic snapshot of that header and line. The fixed test deliberately chooses ZAR. IDs and transactions are synthetic.

## Offline fixture shape

These are compact, flat CSV projections, not raw Oracle JSON response bodies. Column names retain documented API spelling where applicable. The standard-library reader accepts unquoted values only. Receipt matching by RcvTransactionId and mapping to the latest receipt is explicit in this one scenario. The CLI does not use live Oracle access and changes no PO, receipt, or invoice record.

## Acceptance contract

- Running cargo run --offline --locked reads the checked-in fixtures and prints expected/output.txt.
- Running cargo test --offline --locked exercises the same fixture-loading path and asserts the exact output.
- Only RECEIVE transactions for the selected PO line contribute to received quantity.
- The invoice line must reference the latest receipt and have the same quantity for this starter case.
- A positive price variance is reported for review; no automatic dispute or payment action is taken.

## Offline adapter contract

Use GET requests under `/fscmRestApi/resources/11.13.18.05` for `purchaseOrders`, `receivingTransactionsHistory` and `invoices/{invoicesUniqID}/child/invoiceLines`. Keep the file origin, scope, collection offset and row count. Read each page's `items` and continue while `hasMore` is true. Reject holes, conflicting copies of the same item and incomplete collections before evaluating the invoice.

Keep approved PO revisions with their effective dates in the cutover folder. The current PO read supplies the latest record. The historical revision timeline comes from separate exports. Resolve the receipt using `RcvTransactionId`, then tie that receipt back to the PO line and schedule. Convert the quantity and monetary value only after currency and unit-of-measure checks. Preserve the billing evidence timestamp so a later milestone can select the revision effective for that receipt or invoice under the contract.

## Official references

- Purchase order resource and line fields: https://docs.oracle.com/en/cloud/saas/procurement/26d/fapra/api-purchase-orders.html
- Purchase order response schema, including Revision, Price, and Quantity: https://docs.oracle.com/en/cloud/saas/procurement/26d/fapra/op-purchaseorders-get.html
- Receiving Transactions History resource: https://docs.oracle.com/en/cloud/saas/supply-chain-and-manufacturing/26d/fasrp/op-receivingtransactionshistory-get.html
- Payables Invoice Lines endpoints: https://docs.oracle.com/en/cloud/saas/financials/26d/farfa/api-invoices-invoice-lines.html
- Payables Invoice Lines response schema: https://docs.oracle.com/en/cloud/saas/financials/26d/farfa/op-invoices-invoicesuniqid-child-invoicelines-get.html

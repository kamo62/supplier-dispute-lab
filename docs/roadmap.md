# 12-hour build roadmap

The starter is a runnable offline reconciliation slice. These bounded items add the requested engine, integration, and review work.

1. **Matching and dispute rules — 3 hours.** Add partial receipts, returns, split invoice lines, currency rounding, tolerances, and debit/credit outcomes.
   - Acceptance: independent fixtures cover split matches, a return, an invoice below PO price, and a mismatch; each case states which evidence supports the result.
2. **Oracle API adapter — 4 hours.** Add read-only clients for purchase-order headers/lines, receivingTransactionsHistory, and invoice lines, including pagination and throttling.
   - Acceptance: saved synthetic response fixtures map to a canonical case; missing joins remain unresolved; errors and duplicate receipt links are surfaced; adapter tests run offline.
3. **Browser dispute review — 3 hours.** Present PO revision timeline, receipts, matched invoice quantities, and the amount at issue.
   - Acceptance: a reviewer can trace each of the 40 units to receipt 7002 and reproduce R400.00 without treating the illustrative history projection as an Oracle payload.
4. **Case export and regression coverage — 2 hours.** Add a deterministic evidence bundle and variation tests.
   - Acceptance: export records source IDs, values, currency, and calculation; output is byte-stable and tested offline.

Total planned build work: 12 hours. This roadmap is separate from the working CLI case.

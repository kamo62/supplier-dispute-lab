use std::collections::HashMap;
use std::fs;
use std::path::Path;

type Row = HashMap<String, String>;

fn parse_csv(input: &str) -> Result<Vec<Row>, String> {
    let mut lines = input.lines().filter(|line| !line.trim().is_empty());
    let headers: Vec<&str> = lines
        .next()
        .ok_or_else(|| "fixture has no header".to_string())?
        .split(',')
        .collect();
    if headers.iter().any(|header| header.trim().is_empty()) {
        return Err("fixture has an empty column name".to_string());
    }

    let mut rows = Vec::new();
    for (line_number, line) in lines.enumerate() {
        let values: Vec<&str> = line.split(',').collect();
        if values.len() != headers.len() {
            return Err(format!(
                "fixture row {} has {} values; expected {}",
                line_number + 2,
                values.len(),
                headers.len()
            ));
        }
        let row = headers
            .iter()
            .zip(values.iter())
            .map(|(header, value)| (header.trim().to_string(), value.trim().to_string()))
            .collect();
        rows.push(row);
    }
    if rows.is_empty() {
        return Err("fixture has no data rows".to_string());
    }
    Ok(rows)
}

fn load_fixture(name: &str) -> Result<Vec<Row>, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(name);
    let contents = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    parse_csv(&contents)
}

fn one_row<'a>(name: &str, rows: &'a [Row]) -> Result<&'a Row, String> {
    if rows.len() != 1 {
        return Err(format!("{name} must contain exactly one data row"));
    }
    Ok(&rows[0])
}

fn field<'a>(row: &'a Row, name: &str) -> Result<&'a str, String> {
    row.get(name)
        .map(String::as_str)
        .ok_or_else(|| format!("missing fixture field {name}"))
}

fn integer(row: &Row, name: &str) -> Result<i64, String> {
    field(row, name)?
        .parse::<i64>()
        .map_err(|error| format!("invalid integer in {name}: {error}"))
}

fn money_cents(row: &Row, name: &str) -> Result<i64, String> {
    let raw = field(row, name)?;
    let (whole, fraction) = raw
        .split_once('.')
        .ok_or_else(|| format!("{name} must have two decimal places"))?;
    if fraction.len() != 2 {
        return Err(format!("{name} must have two decimal places"));
    }
    let whole = whole
        .parse::<i64>()
        .map_err(|error| format!("invalid amount in {name}: {error}"))?;
    let fraction = fraction
        .parse::<i64>()
        .map_err(|error| format!("invalid cents in {name}: {error}"))?;
    whole
        .checked_mul(100)
        .and_then(|value| value.checked_add(fraction))
        .ok_or_else(|| format!("amount out of range in {name}"))
}

fn format_rand(cents: i64) -> String {
    if cents < 0 {
        let positive = cents.abs();
        format!("-R{}.{:02}", positive / 100, positive % 100)
    } else {
        format!("R{}.{:02}", cents / 100, cents % 100)
    }
}

fn run() -> Result<String, String> {
    let mut revisions = load_fixture("purchase_order_revisions.csv")?;
    revisions.sort_by_key(|row| integer(row, "Revision").unwrap_or(i64::MIN));
    if revisions.len() < 2 {
        return Err("the starter case requires at least two purchase order revisions".to_string());
    }
    let first = &revisions[0];
    let latest = revisions.last().expect("at least two revisions checked");
    let order_number = field(latest, "OrderNumber")?;
    let line_number = field(latest, "LineNumber")?;
    if revisions.iter().any(|row| {
        field(row, "OrderNumber").ok() != Some(order_number)
            || field(row, "LineNumber").ok() != Some(line_number)
            || field(row, "CurrencyCode").ok() != Some("ZAR")
    }) {
        return Err("purchase order revision rows must describe one ZAR line".to_string());
    }
    let current_price = money_cents(latest, "Price")?;
    let first_price = money_cents(first, "Price")?;
    let current_revision = integer(latest, "Revision")?;
    let first_revision = integer(first, "Revision")?;

    let receipts = load_fixture("receivingTransactionsHistory.csv")?;
    let received: Vec<&Row> = receipts
        .iter()
        .filter(|row| {
            field(row, "PONumber").ok() == Some(order_number)
                && field(row, "POLineNumber").ok() == Some(line_number)
                && field(row, "TransactionTypeCode").ok() == Some("RECEIVE")
        })
        .collect();
    if received.is_empty() {
        return Err("no matching RECEIVE transactions were found".to_string());
    }
    let total_received: i64 = received
        .iter()
        .map(|row| integer(row, "Quantity"))
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .sum();
    let last_receipt = received
        .iter()
        .max_by_key(|row| field(row, "TransactionDate").unwrap_or(""))
        .expect("received is nonempty");

    let invoice_lines = load_fixture("invoice_lines.csv")?;
    let invoice = one_row("invoice_lines.csv", &invoice_lines)?;
    if field(invoice, "PurchaseOrderNumber")? != order_number
        || field(invoice, "PurchaseOrderLineNumber")? != line_number
    {
        return Err("invoice line does not match the purchase order line".to_string());
    }
    let invoice_quantity = integer(invoice, "Quantity")?;
    let invoice_price = money_cents(invoice, "UnitPrice")?;
    let receipt_id = field(invoice, "RcvTransactionId")?;
    let matched_receipt = received
        .iter()
        .find(|row| field(row, "TransactionId").ok() == Some(receipt_id))
        .ok_or_else(|| "invoice line does not match a receiving transaction".to_string())?;
    if field(matched_receipt, "TransactionId")? != field(last_receipt, "TransactionId")? {
        return Err("starter case invoice must reference the latest receipt".to_string());
    }
    if integer(matched_receipt, "Quantity")? != invoice_quantity {
        return Err("invoice quantity must match the referenced receipt quantity".to_string());
    }
    if invoice_quantity > total_received {
        return Err("invoiced quantity exceeds received quantity".to_string());
    }
    let overcharge_per_unit = invoice_price
        .checked_sub(current_price)
        .filter(|value| *value > 0)
        .ok_or_else(|| {
            "starter case expects invoice price above the current PO price".to_string()
        })?;
    let overcharge = invoice_quantity
        .checked_mul(overcharge_per_unit)
        .ok_or_else(|| "price variance is out of range".to_string())?;

    Ok(format!(
        "PO {} line {} revisions: {} @ {} -> {} @ {}.\n\
         Receiving history: {} units received; latest receipt {} has {} units.\n\
         Invoice line {}: {} units @ {}; current PO price is {}.\n\
         Price variance for review: {} ({} units x {}).\n\
         Action: review only; no PO, receipt, or invoice record changed.\n",
        order_number,
        line_number,
        first_revision,
        format_rand(first_price),
        current_revision,
        format_rand(current_price),
        total_received,
        field(last_receipt, "TransactionId")?,
        integer(last_receipt, "Quantity")?,
        field(invoice, "InvoiceLineId")?,
        invoice_quantity,
        format_rand(invoice_price),
        format_rand(current_price),
        format_rand(overcharge),
        invoice_quantity,
        format_rand(overcharge_per_unit),
    ))
}

fn main() {
    match run() {
        Ok(output) => print!("{output}"),
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checked_in_case_matches_expected_output() {
        assert_eq!(run().unwrap(), include_str!("../expected/output.txt"));
    }
}

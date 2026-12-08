//! The rows of the debt list: one layout for every item, its priority folded, one action at its
//! end (DBT-27, DBT-40).

mod debt_run;

use debt_run::{debt, generated_repo, items, uncovered_page};

/// Where `needle` starts in `row`, which must hold it.
fn at(row: &str, needle: &str) -> usize {
    row.find(needle)
        .unwrap_or_else(|| panic!("no {needle} in {row}"))
}

// spec: DBT-40
#[tokio::test]
async fn a_row_shows_its_parts_in_one_order_its_reason_last() {
    let repo = generated_repo();
    let page = debt(repo.path(), "/debt?kind=low_confidence").await;
    let row = items(&page)[0];

    let order = [
        at(row, "class=\"badge kind\""),
        at(row, "<a href=\"/domains/billing/pay-invoice/refund\">"),
        at(row, "Feature: Pay an invoice"),
        at(row, "Domain: Billing"),
        at(row, "<details class=\"priority\">"),
        at(row, "<nav class=\"section-actions\""),
        at(row, "few cited lines"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?} in {row}");
    assert!(row.contains("<div class=\"why-line\">"), "{row}");
}

// spec: DBT-27
#[tokio::test]
async fn a_row_shows_its_priority_as_a_gauge_its_parts_folded() {
    let repo = generated_repo();
    let page = debt(repo.path(), "/debt").await;
    for row in items(&page) {
        let start = at(row, "<details class=\"priority\">");
        let priority = &row[start..start + at(&row[start..], "</details>")];
        let summary = &priority[..at(priority, "</summary>")];
        assert!(summary.contains("Priority "), "{priority}");
        assert!(
            summary.contains("<meter aria-hidden=\"true\" min=\"0\" max=\""),
            "{priority}"
        );
        assert!(!summary.contains("weight"), "{priority}");
        let parts = &priority[at(priority, "</summary>")..];
        assert!(parts.contains("weight "), "{priority}");
        assert!(parts.contains("weakness "), "{priority}");
        assert!(parts.contains("commit"), "{priority}");
        assert!(parts.contains("entry point"), "{priority}");
    }
}

// spec: DBT-40
#[tokio::test]
async fn an_item_with_a_page_and_no_form_offers_to_open_it() {
    let repo = generated_repo();
    let page = uncovered_page(repo.path(), "/debt?kind=undocumented").await;
    let rows = items(&page);
    let rule = rows
        .iter()
        .find(|row| row.contains("Paid within 30 days"))
        .unwrap_or_else(|| panic!("no rule in {page}"));
    assert!(
        rule.contains(
            "<a class=\"button secondary\" href=\"/domains/billing/pay-invoice#rule-pay-invoice-1\" aria-label=\"Open Paid within 30 days\">Open</a>"
        ),
        "{rule}"
    );
    assert!(!rule.contains("section-actions"), "{rule}");
    let gone = rows.iter().find(|row| row.contains("Gone")).unwrap();
    assert!(!gone.contains(">Open</a>"), "{gone}");

    let page = uncovered_page(repo.path(), "/debt?kind=no_behaviour").await;
    for folder in items(&page) {
        assert!(!folder.contains(">Open</a>"), "{folder}");
        assert!(!folder.contains("section-actions"), "{folder}");
    }
}

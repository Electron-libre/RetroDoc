//! The business rules of a section as compact rows, grouped by kind, their evidence folded
//! (WIT-28).

mod support;

use retrodoc_core::model::{BusinessRule, ConfidenceScore, RuleEvidence, RuleKind, SourceRef};
use support::{generated_repo, get};

fn rule(number: u32, kind: RuleKind, statement: &str) -> BusinessRule {
    BusinessRule {
        slug: format!("pay-invoice-{number}"),
        statement: statement.into(),
        kind,
        entities: vec!["Invoice".into()],
        use_cases: Vec::new(),
        evidence: vec![RuleEvidence::Code {
            source: SourceRef {
                path: "app/invoice.rb".into(),
                start_line: Some(4),
                end_line: Some(9),
            },
        }],
        confidence: Some(ConfidenceScore::new(0.9, Some("backed by code".into()))),
    }
}

fn repo() -> tempfile::TempDir {
    let dir = generated_repo();
    retrodoc_core::artifacts::save_rules(
        dir.path(),
        &[
            rule(1, RuleKind::Limit, "Paid within 30 days"),
            rule(2, RuleKind::Validation, "An amount is positive"),
            rule(3, RuleKind::Validation, "A currency is known"),
        ],
    )
    .unwrap();
    dir
}

/// Where `needle` starts in `page`, which must hold it.
fn at(page: &str, needle: &str) -> usize {
    page.find(needle)
        .unwrap_or_else(|| panic!("no {needle} in {page}"))
}

// spec: WIT-28
#[tokio::test]
async fn the_rules_of_a_feature_are_rows_grouped_by_kind_their_evidence_folded() {
    let dir = repo();
    let page = get(dir.path(), "/domains/billing/pay-invoice").await;
    let order = [
        at(
            &page,
            "<h3 class=\"rule-kind\">Validation <span class=\"counts\">2</span></h3>",
        ),
        at(&page, "An amount is positive"),
        at(&page, "A currency is known"),
        at(
            &page,
            "<h3 class=\"rule-kind\">Limit <span class=\"counts\">1</span></h3>",
        ),
        at(&page, "Paid within 30 days"),
    ];
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{order:?}");
    let row = &page[at(&page, "<li id=\"rule-pay-invoice-1\">")..];
    let summary = &row[..at(row, "</summary>")];
    assert!(summary.contains("<details class=\"rule\">"), "{row}");
    assert!(summary.contains("90%"), "{summary}");
    assert!(!summary.contains("Invoice"), "{summary}");
    let folded = &row[at(row, "</summary>")..at(row, "</details>")];
    assert!(folded.contains("Invoice"), "{folded}");
    assert!(folded.contains("app/invoice.rb"), "{folded}");
    assert!(folded.contains("backed by code"), "{folded}");
}

// spec: WIT-28
#[tokio::test]
async fn the_rules_of_a_domain_are_grouped_by_kind_their_feature_folded() {
    let dir = repo();
    let page = get(dir.path(), "/domains/billing").await;
    let groups = at(
        &page,
        "<h3 class=\"rule-kind\">Validation <span class=\"counts\">2</span></h3>",
    );
    assert!(
        groups
            < at(
                &page,
                "<h3 class=\"rule-kind\">Limit <span class=\"counts\">1</span></h3>"
            )
    );
    let row = &page[at(&page, "Paid within 30 days")..];
    let folded = &row[at(row, "</summary>")..at(row, "</details>")];
    assert!(
        folded.contains("<a href=\"/domains/billing/pay-invoice\">Pay an invoice</a>"),
        "{folded}"
    );
}

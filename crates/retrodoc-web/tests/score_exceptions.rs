//! The scores that need attention only in the lists, the three levels of a badge with their
//! legend, and the width of the prose (WIT-29, WIT-30, WEB-131).

mod support;

use support::{generated_repo, get, use_case};

/// A run whose feature `pay-invoice` holds use cases scored at `scores`, in order.
fn scored(scores: &[f32]) -> tempfile::TempDir {
    let dir = generated_repo();
    let cases: Vec<_> = scores
        .iter()
        .enumerate()
        .map(|(i, score)| {
            use_case(
                &format!("case-{i}"),
                "pay-invoice",
                &format!("Case {i}"),
                Some(*score),
            )
        })
        .collect();
    retrodoc_core::artifacts::save_use_cases(dir.path(), &cases).unwrap();
    dir
}

/// The item of the list of the content that links to `href`.
fn row<'a>(page: &'a str, href: &str) -> &'a str {
    let page = &page[page.find("<main").unwrap()..];
    let start = page
        .find(&format!("<li><a href=\"{href}\">"))
        .unwrap_or_else(|| panic!("no {href} in {page}"));
    &page[start..start + page[start..].find("</li>").unwrap()]
}

// spec: WIT-29
#[tokio::test]
async fn a_list_shows_a_score_only_under_a_hundred_percent() {
    let dir = scored(&[1.0, 0.88]);
    let page = get(dir.path(), "/domains/billing/pay-invoice").await;
    let full = row(&page, "/domains/billing/pay-invoice/case-0");
    assert!(!full.contains("class=\"badge"), "{full}");
    assert!(!full.contains("few cited lines"), "{full}");
    let under = row(&page, "/domains/billing/pay-invoice/case-1");
    assert!(under.contains("88%"), "{under}");
    assert!(under.contains("few cited lines"), "{under}");

    let item = get(dir.path(), "/domains/billing/pay-invoice/case-0").await;
    assert!(
        item.contains("100%"),
        "the page of the item keeps it: {item}"
    );
}

// spec: WIT-30
#[tokio::test]
async fn a_badge_shows_its_level_a_bound_taking_the_higher_one() {
    let dir = scored(&[0.49, 0.5, 0.79, 0.8]);
    let page = get(dir.path(), "/domains/billing/pay-invoice").await;
    for (i, level) in [(0, "low"), (1, "medium"), (2, "medium"), (3, "high")] {
        let case = row(&page, &format!("/domains/billing/pay-invoice/case-{i}"));
        assert!(case.contains(&format!("conf-{level}\"")), "{case}");
    }
    assert!(
        page.contains("Confidence: low under 50 %, medium under 80 %, high from 80 %."),
        "the legend: {page}"
    );
}

// spec: WEB-131
#[test]
fn the_prose_is_no_wider_than_seventy_five_characters() {
    let style = include_str!("../assets/style.css");
    assert!(
        style.contains(
            "main :is(p, ul, ol, dl, .narrative):not(.start-links, .actor-features, .debt, .hits) { max-width: 75ch; }"
        ),
        "the prose, not the lists laid out as grids or rows: {style}"
    );
    assert!(
        !style.contains("table { max-width"),
        "tables keep the width"
    );
}

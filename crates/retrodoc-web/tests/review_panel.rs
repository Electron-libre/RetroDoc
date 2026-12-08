//! The review of a section beside its content: the bar under the heading of its page and the
//! panel of its form after the whole content, opened by `#review` (SFM-6, SFM-19, WIT-6).

mod support;

use retrodoc_docs::reviews::{SectionKind, Status};
use support::{generated_repo, get, review};

const PAGES: [&str; 3] = [
    "/domains/billing",
    "/domains/billing/pay-invoice",
    "/domains/billing/pay-invoice/pay-by-card",
];

/// The markup between the end of the heading and the end of the bar of the review.
fn bar(page: &str) -> &str {
    let start = page.find("</h1>").expect(page) + "</h1>".len();
    let end = start + page[start..].find("</nav>").expect(page);
    page[start..end].trim_start()
}

// spec: SFM-19, SFM-H1
#[tokio::test]
async fn the_form_of_a_section_comes_after_its_whole_content() {
    let dir = generated_repo();
    for path in PAGES {
        let page = get(dir.path(), path).await;
        let panel = page
            .find("<aside class=\"review-panel\" id=\"review\"")
            .unwrap_or_else(|| panic!("no panel in {page}"));
        assert_eq!(page.matches("id=\"review\"").count(), 1, "{path}");
        let form = page.find("<form class=\"section-form\"").expect(&page);
        assert!(panel < form, "{path}");
        let main_end = page.find("</main>").expect(&page);
        assert!(form < main_end, "{path}");
        let content = page[..panel].rfind("</h2>").expect(&page);
        assert!(content < panel, "{path}");
        assert!(
            !page[page.find("</h1>").unwrap()..panel].contains("<form class=\"section-form\""),
            "{path}"
        );
    }
}

// spec: SFM-19
#[tokio::test]
async fn the_panel_holds_a_link_that_closes_it() {
    let dir = generated_repo();
    let page = get(dir.path(), "/domains/billing/pay-invoice").await;
    let panel = &page[page.find("<aside class=\"review-panel\"").unwrap()..];
    assert!(
        panel.contains("<a class=\"close\" href=\"#review-bar\">Close</a>"),
        "{panel}"
    );
    assert!(
        panel.starts_with("<aside class=\"review-panel\" id=\"review\" tabindex=\"-1\""),
        "{panel}"
    );
    let style = get(dir.path(), "/assets/style.css").await;
    assert!(style.contains(".review-panel:target"), "{style}");
}

// spec: SFM-6, WIT-6
#[tokio::test]
async fn the_bar_under_the_heading_shows_the_status_of_the_review() {
    let dir = generated_repo();
    let root = dir.path();
    review(root, SectionKind::Feature, "pay-invoice", Status::Wrong, "");

    let page = get(root, "/domains/billing/pay-invoice").await;
    let actions = bar(&page);
    assert!(
        actions.starts_with("<nav class=\"section-actions\""),
        "{actions}"
    );
    assert!(
        actions.contains("<a class=\"button\" href=\"#review\">Review</a>"),
        "{actions}"
    );
    assert!(
        actions.contains("class=\"badge review wrong\">Wrong</span>"),
        "{actions}"
    );

    let page = get(root, "/domains/billing").await;
    assert!(bar(&page).contains("Not reviewed"), "{page}");
}

// spec: WIT-19, SFM-6
#[tokio::test]
async fn the_bar_names_a_reviews_file_that_cannot_be_read() {
    let dir = generated_repo();
    let root = dir.path();
    std::fs::write(retrodoc_docs::reviews::reviews_path(root), "{ not json").unwrap();

    let page = get(root, "/domains/billing/pay-invoice").await;
    let actions = bar(&page);
    assert!(actions.contains("<span class=\"badge low\">"), "{actions}");
    assert!(actions.contains("reviews.json"), "{actions}");
}

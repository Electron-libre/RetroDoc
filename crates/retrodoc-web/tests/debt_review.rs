//! The review of the debt in place: the form of a section opened on the debt page, a save that
//! comes back to the next item, and the count of what is settled (`specs/debt-review.md`).

mod debt_run;

use std::path::Path;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use debt_run::{debt, generated_repo, items};
use retrodoc_docs::GeneratedDocs;
use retrodoc_render::DocLinks;
use retrodoc_web::Project;
use tower::ServiceExt;

/// The sections the rows of `page` open on the debt page, in the order of the list.
fn reviewed(page: &str) -> Vec<String> {
    items(page)
        .into_iter()
        .filter_map(|row| {
            let start = row.find("&#38;review=").or_else(|| row.find("?review="))?;
            let link = &row[start..];
            let link = &link[link.find("review=").unwrap() + "review=".len()..];
            Some(link[..link.find("#review").unwrap()].to_string())
        })
        .collect()
}

/// The `HX-Redirect` (with `htmx`) or the `Location` (without) of a `POST` of `form` to `path`.
async fn save(root: &Path, path: &str, form: &str, htmx: bool) -> String {
    let mut request = Request::post(path)
        .header("host", "127.0.0.1:8730")
        .header("origin", "http://127.0.0.1:8730")
        .header("content-type", "application/x-www-form-urlencoded");
    if htmx {
        request = request.header("hx-request", "true");
    }
    let response = retrodoc_web::router(
        Project::default(),
        GeneratedDocs::load(root, &[]).unwrap(),
        DocLinks::default(),
        Vec::new(),
    )
    .oneshot(request.body(Body::from(form.to_string())).unwrap())
    .await
    .unwrap();
    let expected = if htmx {
        StatusCode::OK
    } else {
        StatusCode::SEE_OTHER
    };
    assert_eq!(response.status(), expected);
    let name = if htmx { "hx-redirect" } else { "location" };
    response.headers()[name].to_str().unwrap().to_string()
}

// spec: SFM-7, DRV-1
#[tokio::test]
async fn a_row_opens_the_form_of_its_section_on_the_debt_page_keeping_the_filters() {
    let repo = generated_repo();
    let page = debt(repo.path(), "/debt?kind=stale&domain=shipping").await;
    let row = items(&page)[0];
    assert!(
        row.contains("href=\"/debt?kind=stale&#38;domain=shipping&#38;review=/domains/shipping/"),
        "{row}"
    );
    let sections = reviewed(&page);
    assert_eq!(sections.len(), 2, "{page}");

    let asked = format!("/debt?kind=stale&domain=shipping&review={}", sections[0]);
    let page = debt(repo.path(), &asked).await;
    let panel = &page[page
        .find("<aside class=\"review-panel\" id=\"review\"")
        .unwrap_or_else(|| panic!("no panel in {page}"))..];
    assert!(
        panel.contains(&format!("action=\"{}\"", sections[0])),
        "{panel}"
    );
    assert!(
        panel.contains(
            "<input type=\"hidden\" name=\"back\" value=\"/debt?kind=stale&#38;domain=shipping\">"
        ),
        "{panel}"
    );
    assert_eq!(items(&page).len(), 2, "the list kept beside it: {page}");
}

// spec: DRV-5
#[tokio::test]
async fn the_form_on_the_debt_page_names_its_section_and_closes_to_the_list() {
    let repo = generated_repo();
    let page = debt(
        repo.path(),
        "/debt?kind=stale&review=/domains/shipping/ship-order",
    )
    .await;
    let panel = &page[page
        .find("<aside class=\"review-panel\"")
        .unwrap_or_else(|| panic!("no panel in {page}"))..];
    assert!(
        panel.contains("<a class=\"close\" href=\"/debt?kind=stale\">Close</a>"),
        "{panel}"
    );
    assert!(
        panel.contains(
            "<p class=\"subject\"><a href=\"/domains/shipping/ship-order\">Ship an order</a></p>"
        ),
        "{panel}"
    );
}

// spec: DRV-1
#[tokio::test]
async fn a_review_of_no_section_of_the_run_shows_no_form() {
    let repo = generated_repo();
    for asked in [
        "/debt?review=/domains/unknown",
        "/debt?review=/rules",
        "/debt?review=https://elsewhere.example/",
    ] {
        let page = debt(repo.path(), asked).await;
        assert!(!page.contains("class=\"review-panel\""), "{asked}: {page}");
        assert!(!items(&page).is_empty(), "{asked}");
    }
}

// spec: DRV-H1, DRV-2, DRV-3
#[tokio::test]
async fn a_save_on_the_debt_page_opens_the_next_item_until_none_is_left() {
    let repo = generated_repo();
    let root = repo.path();
    // Refund (low confidence), Pay by card (not scored), Refund again (set apart, which no
    // review takes out).
    let page = debt(root, "/debt?domain=billing").await;
    assert!(page.contains("0 of 3 settled"), "{page}");
    let sections = reviewed(&page);
    let (refund, card) = (sections[0].clone(), sections[1].clone());
    assert_eq!(sections, [refund.clone(), card.clone(), refund.clone()]);

    let back = "status=validated&back=%2Fdebt%3Fdomain%3Dbilling";
    let redirect = save(root, &refund, back, true).await;
    assert_eq!(
        redirect,
        format!("/debt?domain=billing&saved=1&review={card}#review")
    );
    let page = debt(root, &format!("/debt?domain=billing&saved=1&review={card}")).await;
    let notice = "<p class=\"notice\" role=\"status\">Saved.</p>";
    let list = page.find("id=\"debt-list\"").unwrap();
    assert!(page[..list].contains(notice), "said above the list: {page}");
    assert!(
        !page[list..].contains(notice),
        "not in the next form: {page}"
    );
    assert!(page.contains("1 of 3 settled"), "{page}");
    assert_eq!(reviewed(&page), [card.clone(), refund.clone()]);

    let redirect = save(root, &card, back, true).await;
    assert_eq!(
        redirect,
        format!("/debt?domain=billing&saved=1&review={refund}#review")
    );
    let redirect = save(root, &refund, back, false).await;
    assert_eq!(redirect, "/debt?domain=billing&saved=1");
}

// spec: DRV-2
#[tokio::test]
async fn a_save_on_the_unfiltered_debt_page_comes_back_to_it() {
    let repo = generated_repo();
    let root = repo.path();
    let sections = reviewed(&debt(root, "/debt").await);
    let redirect = save(root, &sections[0], "status=to_review&back=%2Fdebt", true).await;
    assert_eq!(
        redirect,
        format!("/debt?saved=1&review={}#review", sections[1])
    );
}

// spec: DRV-3
#[tokio::test]
async fn filters_that_keep_nothing_say_nothing_of_what_is_settled() {
    let repo = generated_repo();
    let page = debt(repo.path(), "/debt?kind=contradicted").await;
    assert!(!page.contains("settled"), "{page}");
}

// spec: DRV-4
#[tokio::test]
async fn a_return_address_other_than_the_debt_page_is_ignored() {
    let repo = generated_repo();
    let root = repo.path();
    let section = reviewed(&debt(root, "/debt").await)[0].clone();
    for back in ["https%3A%2F%2Felsewhere.example%2F", "%2Fdebtx", "%2Frules"] {
        let redirect = save(
            root,
            &section,
            &format!("status=to_review&back={back}"),
            true,
        )
        .await;
        assert_eq!(redirect, format!("{section}?saved=1#review"), "{back}");
    }
}
